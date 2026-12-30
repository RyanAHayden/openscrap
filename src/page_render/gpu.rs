//! The GPU: a vello renderer on a device, rendering a scene into a texture and reading it back.

use vello::peniko::Color;
use vello::wgpu;
use vello::{AaConfig, AaSupport, RenderParams, Renderer, RendererOptions, Scene};

use super::atlas::{Atlas, pictures};
use super::follow::OnCard;
use super::next_card::Filled;
use super::steps::{Step, during};
use super::turns::Turn;

/// An error when a device with these limits is too small for vello's shaders, naming what is
/// missing. OpenGL devices are: egui asks for no storage buffers and no compute shaders there.
fn check_limits(limits: &wgpu::Limits) -> Result<(), String> {
    // What vello's shaders use. It does not check this itself: it panics.
    let needs = [
        ("storage buffers in a shader", limits.max_storage_buffers_per_shader_stage, 8),
        ("storage textures in a shader", limits.max_storage_textures_per_shader_stage, 1),
        ("compute threads in a group", limits.max_compute_invocations_per_workgroup, 256),
        ("compute threads in a row", limits.max_compute_workgroup_size_x, 256),
    ];
    match needs.into_iter().find(|(_, has, needed)| has < needed) {
        Some((what, has, needed)) => {
            Err(format!("the graphics device allows {has} {what}, and drawing needs {needed}"))
        }
        None => Ok(()),
    }
}

/// An error when drawing a page on this adapter would crash the program: Windows' own software
/// renderer (WARP, used where there is no graphics card) crashes running vello's shaders as the old
/// shader compiler (FXC) makes them. With the new one (DXC) it draws them. See
/// `research/gui-stack.md`.
pub fn check_adapter(info: &wgpu::AdapterInfo, new_compiler: bool) -> Result<(), String> {
    let warp = info.backend == wgpu::Backend::Dx12 && info.device_type == wgpu::DeviceType::Cpu;
    if warp && !new_compiler {
        return Err(format!(
            "Windows' software renderer ({}) cannot draw pages without dxcompiler.dll beside the program",
            info.name
        ));
    }
    Ok(())
}

/// Whether wgpu makes shaders with the new compiler. It does where it finds `dxcompiler.dll`, and
/// then keeps it loaded.
#[cfg(windows)]
fn has_new_compiler() -> bool {
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    // SAFETY: the name is a constant that ends in a zero, and the handle is not used.
    unsafe { GetModuleHandleW(windows_core::w!("dxcompiler.dll")) }.is_ok()
}

/// Only Windows has the choice.
#[cfg(not(windows))]
fn has_new_compiler() -> bool {
    false
}

/// A GPU device with a vello renderer on it.
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    renderer: Renderer,
    /// Which pictures the renderer still holds; `None` when that is not known.
    atlas: Option<Atlas>,
    /// How many renderers there were before this one.
    renderers: u64,
}

/// A new vello renderer, holding no pictures.
pub(crate) fn new_renderer(device: &wgpu::Device) -> Result<Renderer, String> {
    let options =
        RendererOptions { antialiasing_support: AaSupport::area_only(), ..Default::default() };
    Renderer::new(device, options).map_err(|e| e.to_string())
}

impl std::fmt::Debug for Gpu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Gpu")
    }
}

impl Gpu {
    /// A vello renderer on this device (the editor passes egui's, so both share it). An error
    /// when the device is too small for vello, as one with only OpenGL is, or would crash on it.
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Result<Gpu, String> {
        check_limits(&device.limits())?;
        check_adapter(&device.adapter_info(), has_new_compiler())?;
        let renderer = new_renderer(&device)?;
        Ok(Gpu { device, queue, renderer, atlas: Some(Atlas::default()), renderers: 0 })
    }

    /// A device of its own, with no window: for export and tests. An error when this machine has
    /// no GPU adapter (nor a software one).
    pub fn headless() -> Result<Gpu, String> {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
                .map_err(|e| format!("no GPU adapter: {e}"))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("openscrap page renderer"),
            ..Default::default()
        }))
        .map_err(|e| format!("no GPU device: {e}"))?;
        Gpu::new(device, queue)
    }

    /// A texture vello can render a page into and egui can show: `Rgba8Unorm`, so egui samples
    /// the colours as written (an sRGB view would darken the page, see `research/gui-stack.md`).
    pub fn texture(&self, width: u32, height: u32) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("page"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }

    /// Which renderer this is, counted from the first: a new one holds none of the pictures.
    pub(crate) fn renderers(&self) -> u64 {
        self.renderers
    }

    /// The pictures the graphics card has; `None` when that is not known.
    pub(crate) fn on_card(&self) -> Option<OnCard> {
        let card = |atlas: &Atlas| OnCard { pictures: atlas.held().clone(), full: atlas.is_full() };
        self.atlas.as_ref().map(card)
    }

    /// Whether the graphics card has all pictures of this scene.
    #[cfg(test)]
    pub(crate) fn holds(&self, scene: &Scene) -> bool {
        self.atlas.as_ref().is_some_and(|atlas| atlas.holds(&pictures(scene)))
    }

    /// Whether so many bytes of pictures more surely have room on the graphics card, without it having
    /// to be made larger.
    pub(crate) fn has_room_for(&self, bytes: usize) -> bool {
        self.atlas.as_ref().is_some_and(|atlas| atlas.has_room_for(bytes))
    }

    /// Whether this scene can be rendered without a new renderer. When not, render it with another
    /// `Gpu` on the same device, which takes long the first time, and [`Gpu::go_on_as`] that:
    /// rendering starts a new renderer too, but others who wait for this `Gpu` then wait for that.
    pub(crate) fn has_room(&mut self, scene: &Scene) -> bool {
        let pictures = pictures(scene);
        during(Step::Fit, || self.atlas.as_mut().is_some_and(|atlas| atlas.draw(&pictures)))
    }

    /// Whether the pictures of this scene surely have room on the graphics card as it is. Asking leaves
    /// the room as it is, even when they have none.
    pub(crate) fn has_place_for(&self, scene: &Scene) -> bool {
        self.atlas.as_ref().is_some_and(|atlas| atlas.has_place_for(&pictures(scene)))
    }

    /// Render with this new renderer from now on, and the pictures it has. Gives back the old one.
    pub(super) fn go_on_with(&mut self, filled: Filled) -> Renderer {
        let old = self.start_over(filled.renderer);
        self.atlas = Some(filled.atlas);
        old
    }

    /// Render with the renderer of this other `Gpu` on the same device from now on, and the pictures
    /// it has. Gives back the old one.
    pub(crate) fn go_on_as(&mut self, other: Gpu) -> Renderer {
        let old = self.start_over(other.renderer);
        self.atlas = other.atlas;
        old
    }

    /// Render with this new renderer from now on. Gives back the old one.
    pub(crate) fn start_over(&mut self, renderer: Renderer) -> Renderer {
        self.atlas = Some(Atlas::default());
        self.renderers += 1;
        std::mem::replace(&mut self.renderer, renderer)
    }

    /// Render a scene into a texture made by [`Gpu::texture`], over white.
    pub fn render(&mut self, scene: &Scene, texture: &wgpu::Texture) -> Result<(), String> {
        self.render_over(scene, texture, Color::WHITE)
    }

    /// Render a scene into a texture made by [`Gpu::texture`], over this colour; a see-through one
    /// leaves the texture see-through where nothing is drawn. Starts a new renderer first when this
    /// one would leave pictures out for those of the scenes before.
    pub fn render_over(
        &mut self,
        scene: &Scene,
        texture: &wgpu::Texture,
        base_color: Color,
    ) -> Result<(), String> {
        let pictures = pictures(scene);
        let fits =
            during(Step::Fit, || self.atlas.as_mut().is_some_and(|atlas| atlas.draw(&pictures)));
        if !fits {
            self.atlas = None;
            self.renderer = during(Step::Card, || new_renderer(&self.device))?;
            self.renderers += 1;
            self.atlas.insert(Atlas::default()).draw(&pictures);
        }
        let view = texture.create_view(&Default::default());
        let size = texture.size();
        let params = RenderParams {
            base_color,
            width: size.width,
            height: size.height,
            antialiasing_method: AaConfig::Area,
        };
        let renderer = &mut self.renderer;
        during(Step::Card, || {
            let _turn = Turn::wait();
            renderer.render_to_texture(&self.device, &self.queue, scene, &view, &params)
        })
        .map_err(|e| e.to_string())
    }

    /// The texture's pixels, read back from the GPU.
    pub fn read_back(&self, texture: &wgpu::Texture) -> Result<image::RgbaImage, String> {
        during(Step::Card, || self.read_pixels(texture))
    }

    fn read_pixels(&self, texture: &wgpu::Texture) -> Result<image::RgbaImage, String> {
        let wgpu::Extent3d { width: w, height: h, .. } = texture.size();
        let row = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("page readback"),
            size: u64::from(row) * u64::from(h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(h),
                },
            },
            texture.size(),
        );
        let turn = Turn::wait();
        self.queue.submit([encoder.finish()]);
        drop(turn);
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| {
            if let Err(e) = r {
                eprintln!("page readback: {e}");
            }
        });
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let data = slice.get_mapped_range().map_err(|e| format!("page readback: {e}"))?;
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h as usize {
            let start = y * row as usize;
            out.extend_from_slice(&data[start..start + (w * 4) as usize]);
        }
        drop(data);
        buffer.unmap();
        image::RgbaImage::from_raw(w, h, out).ok_or_else(|| "page readback: short".to_string())
    }
}
