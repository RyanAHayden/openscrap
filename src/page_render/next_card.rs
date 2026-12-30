//! When the room for pictures on the graphics card is full, vello must start anew: a new renderer, and
//! all pictures of the page sent again. That takes up to a quarter of a second, so it is done beside
//! the window, which draws the page from the pictures the old renderer has until the new one is ready.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use vello::kurbo::Affine;
use vello::peniko::{Color, ImageData};
use vello::{AaConfig, RenderParams, Renderer, Scene, wgpu};

use super::atlas::{Atlas, fits, pictures};
use super::gpu::{Gpu, new_renderer};
use super::pictures::picture_from_rgba;
use super::turns::Turn;

/// How many bytes of pictures the graphics card is given at once, or one picture when that is larger,
/// and the time left for the window's own drawings after each.
const PART: usize = 8 << 20;
const PAUSE: Duration = Duration::from_millis(5);
/// The widest vello's room for pictures gets, and with how many bytes of pictures it surely is more
/// than half that.
const WIDEST: u32 = 8192;
const LARGE: usize = 64 << 20;

/// What a new renderer is given.
pub(crate) struct ForNextCard {
    /// The pictures the page needs as it is seen now.
    pub(super) pictures: Vec<ImageData>,
    /// The others, in three sizes, the largest first: the first that has room beside those.
    pub(super) others: [Vec<ImageData>; 3],
    /// Whether it gets the most room at once, for the pictures of a page that is still being read.
    pub(super) wide: bool,
}

impl ForNextCard {
    /// None yet, but the most room there can be.
    pub(crate) fn only_room() -> ForNextCard {
        ForNextCard { pictures: Vec::new(), others: Default::default(), wide: true }
    }

    /// The pictures of this scene; `None` when it has none, or a new renderer has no room for them all.
    pub(crate) fn of_scene(scene: &Scene) -> Option<ForNextCard> {
        let pictures = pictures(scene);
        let can_be = !pictures.is_empty() && fits(&pictures);
        can_be.then(|| ForNextCard { pictures, others: Default::default(), wide: false })
    }

    fn that_fit(self) -> Vec<ImageData> {
        let ForNextCard { pictures, others, .. } = self;
        let mut all = others.iter().map(|others| [pictures.as_slice(), others].concat());
        all.find(|all| fits(all)).unwrap_or_else(|| pictures.clone())
    }
}

/// A renderer that has pictures already.
pub(super) struct Filled {
    pub(super) renderer: Renderer,
    pub(super) atlas: Atlas,
}

/// The renderer that is being filled for a [`Gpu`], if one is.
#[derive(Default)]
pub(crate) struct NextCard {
    /// It comes here, and the renderer it is to follow.
    coming: Option<(Receiver<Filled>, u64)>,
    /// Whether that one gets no pictures, only room: it is right for any page.
    bare: bool,
    /// Whether one failed to come: then the window starts anew itself.
    failed: bool,
}

impl NextCard {
    /// Whether it cannot be done beside the window.
    pub(crate) fn failed(&self) -> bool {
        self.failed
    }

    /// Whether one is on its way that is to follow this one.
    pub(crate) fn is_coming(&self, gpu: &Gpu) -> bool {
        self.coming.as_ref().is_some_and(|(_, after)| *after == gpu.renderers())
    }

    /// Another page is shown: one on its way with the pictures of the page before is of no use.
    pub(crate) fn another_page(&mut self) {
        if !self.bare {
            self.coming = None;
        }
    }

    /// Have a new renderer filled with these pictures, unless one is on its way. `wake` is called when
    /// it is there.
    pub(crate) fn begin(
        &mut self,
        gpu: &Gpu,
        wanted: ForNextCard,
        wake: impl Fn() + Send + 'static,
    ) {
        if self.failed || self.is_coming(gpu) {
            return;
        }
        self.bare = wanted.pictures.is_empty() && wanted.others.iter().all(Vec::is_empty);
        let (device, queue) = (gpu.device.clone(), gpu.queue.clone());
        let (done, coming) = channel();
        let work = move || {
            // The window is told when this fails, too.
            let made = catch_unwind(AssertUnwindSafe(|| {
                let wide = wanted.wide;
                filled(&device, &queue, &wanted.that_fit(), wide)
            }));
            match made {
                Ok(Ok(filled)) => drop(done.send(filled)),
                Ok(Err(e)) => eprintln!("page render: {e}"),
                Err(_) => {}
            }
            // It finds the channel closed when there is none.
            drop(done);
            wake();
        };
        match std::thread::Builder::new().name("page pictures".into()).spawn(work) {
            Ok(_) => self.coming = Some((coming, gpu.renderers())),
            Err(e) => {
                eprintln!("page render: {e}");
                self.failed = true;
            }
        }
    }

    /// Render with the new renderer from now on, when it is there. `None` while there is no news of it,
    /// else whether it is used; the scene must be made again either way, as it waits for no other.
    pub(crate) fn take(&mut self, gpu: &mut Gpu) -> Option<bool> {
        let (coming, after) = self.coming.take()?;
        match coming.try_recv() {
            // Another one came between: that has pictures the page was drawn with since.
            Ok(filled) if after == gpu.renderers() => {
                let old = gpu.go_on_with(filled);
                // Giving back its room takes a while, too.
                std::thread::spawn(move || drop(old));
                Some(true)
            }
            Ok(_) => Some(false),
            Err(TryRecvError::Empty) => {
                self.coming = Some((coming, after));
                None
            }
            Err(TryRecvError::Disconnected) => {
                self.failed = true;
                Some(false)
            }
        }
    }
}

/// A new renderer that has these pictures: they were drawn with it once.
fn filled(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    pictures: &[ImageData],
    wide: bool,
) -> Result<Filled, String> {
    // The window's own drawings go between the parts. The large ones first leaves the least room
    // unused. Where the parts do not all find a place, one after the other, they do together.
    let mut sorted = pictures.to_vec();
    sorted.sort_by_key(|picture| std::cmp::Reverse((picture.height, picture.width)));
    let ways = [parts(&sorted, wide), parts(pictures, wide), vec![pictures.to_vec()]];
    let placed = ways.into_iter().find_map(|parts| places(&parts).map(|atlas| (parts, atlas)));
    let (parts, atlas) = placed.ok_or("no room for the page's pictures")?;
    Ok(Filled { renderer: renderer_with(device, queue, parts)?, atlas })
}

/// The places these parts find in a new renderer, one after the other; `None` when one has none.
fn places(parts: &[Vec<ImageData>]) -> Option<Atlas> {
    let mut atlas = Atlas::default();
    let mut all = Vec::new();
    for part in parts {
        // With those before, so that none of them is thrown out.
        all.extend(part.iter().cloned());
        if !atlas.draw(&all) || !atlas.holds(&all) {
            return None;
        }
    }
    Some(atlas)
}

fn bytes(picture: &ImageData) -> usize {
    picture.width as usize * picture.height as usize * 4
}

/// These pictures in parts, each small enough that the window's next frame is not late.
fn parts(pictures: &[ImageData], wide: bool) -> Vec<Vec<ImageData>> {
    let mut parts = Vec::new();
    if wide || pictures.iter().map(bytes).sum::<usize>() > LARGE {
        // One as wide as the room can be: were it to grow later, all would be sent again.
        parts.push(vec![picture_from_rgba(image::RgbaImage::new(WIDEST, 1)).data]);
    }
    let mut size = PART;
    for picture in pictures {
        if size + bytes(picture) > PART {
            parts.push(Vec::new());
            size = 0;
        }
        size += bytes(picture);
        parts.last_mut().expect("one was begun").push(picture.clone());
    }
    parts
}

/// A new renderer that was given these parts one after the other, as [`places`] has them.
fn renderer_with(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    parts: Vec<Vec<ImageData>>,
) -> Result<Renderer, String> {
    let mut renderer = new_renderer(device)?;
    let size = wgpu::Extent3d { width: 16, height: 16, depth_or_array_layers: 1 };
    let nowhere = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("page pictures"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::STORAGE_BINDING,
        view_formats: &[],
    });
    let params = RenderParams {
        base_color: Color::WHITE,
        width: size.width,
        height: size.height,
        antialiasing_method: AaConfig::Area,
    };
    let view = nowhere.create_view(&Default::default());
    let mut scene = Scene::new();
    for (at, part) in parts.iter().enumerate() {
        if at > 0 {
            std::thread::sleep(PAUSE);
        }
        for picture in part {
            scene.draw_image(picture, Affine::IDENTITY);
        }
        let _turn = Turn::wait();
        renderer
            .render_to_texture(device, queue, &scene, &view, &params)
            .map_err(|e| e.to_string())?;
    }
    Ok(renderer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(width: u32, height: u32) -> ImageData {
        picture_from_rgba(image::RgbaImage::new(width, height)).data
    }

    #[test]
    fn a_large_page_is_sent_in_parts_and_all_of_it_finds_a_place() {
        let pictures: Vec<ImageData> =
            (0..14).map(|at| picture(1400 + at * 40, 1600 - at * 20)).collect();
        let parts = parts(&pictures, false);
        assert!(parts.len() > 10);
        // One that is larger than a part goes alone.
        assert!(parts.iter().all(|p| p.len() == 1 || p.iter().map(bytes).sum::<usize>() <= PART));
        let atlas = places(&parts).expect("they all have a place");
        assert!(atlas.holds(&pictures));
        assert!(places(&[vec![picture(8000, 8000)], vec![picture(400, 400)]]).is_none());
    }

    /// The page is to be drawn again then, or it stays as it was before.
    #[test]
    fn one_that_comes_too_late_is_told_of() {
        let mut gpu = match Gpu::headless() {
            Ok(gpu) => gpu,
            Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
                return eprintln!("skipped: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            }
            Err(e) => panic!("{e}"),
        };
        for late in [false, true] {
            let mut next = NextCard::default();
            let pictures = vec![picture(20, 20)];
            let wanted = ForNextCard { pictures, others: Default::default(), wide: false };
            let (wake, woken) = channel();
            next.begin(&gpu, wanted, move || wake.send(()).unwrap());
            woken.recv_timeout(Duration::from_secs(60)).expect("the window is told");
            if late {
                gpu.start_over(super::super::gpu::new_renderer(&gpu.device).unwrap());
            }
            assert_eq!(next.take(&mut gpu), Some(!late));
            assert_eq!(next.take(&mut gpu), None);
            assert!(!next.failed());
        }
    }

    /// Turning pages quickly has one made, not one for each page.
    #[test]
    fn only_room_is_right_for_the_next_page_too() {
        let mut gpu = match Gpu::headless() {
            Ok(gpu) => gpu,
            Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
                return eprintln!("skipped: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            }
            Err(e) => panic!("{e}"),
        };
        let of_a_page = || ForNextCard {
            pictures: vec![picture(20, 20)],
            others: Default::default(),
            wide: false,
        };
        for (wanted, stays) in [(ForNextCard::only_room(), true), (of_a_page(), false)] {
            let mut next = NextCard::default();
            let (wake, woken) = channel();
            next.begin(&gpu, wanted, move || wake.send(()).unwrap());
            next.another_page();
            assert_eq!(next.is_coming(&gpu), stays);
            woken.recv_timeout(Duration::from_secs(60)).expect("the window is told");
            assert_eq!(next.take(&mut gpu), stays.then_some(true));
        }
    }

    #[test]
    fn the_other_pictures_of_the_page_come_as_large_as_there_is_room_for() {
        let others = |side| (0..4).map(|_| picture(side, side)).collect::<Vec<_>>();
        let of = |pictures| {
            let wanted =
                ForNextCard { pictures, others: [1000, 500, 100].map(others), wide: false };
            wanted.that_fit().last().unwrap().width
        };
        assert_eq!(of(vec![picture(4000, 4000)]), 1000);
        assert_eq!(of(vec![picture(8192, 7600)]), 500);
        assert_eq!(of(vec![picture(8192, 8192)]), 8192);
    }
}
