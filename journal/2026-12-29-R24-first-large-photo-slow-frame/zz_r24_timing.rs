//! R24's timing tool, not part of the product: adds photos as `app_same_picture_twice` does and prints
//! each slow frame. `R24_SMALL=1` adds a small photo before the large one.

use std::cell::RefCell;
use std::fs;
use std::time::{Duration, Instant};

use eframe::egui_wgpu::wgpu;
use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::App;
use openscrap::app::recent::Recent;
use openscrap::builtin_content::Content;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{Page, Size};

fn builder<State>() -> egui_kittest::HarnessBuilder<State> {
    Harness::builder().with_size(vec2(1000.0, 720.0)).with_max_steps(200).with_step_dt(1.0 / 60.0)
}

fn press(h: &mut Harness<'_>, button: &str) {
    h.query_all_by_role_and_label(Role::Button, button).last().unwrap().click();
}

fn ms(from: Instant) -> f64 {
    from.elapsed().as_secs_f64() * 1000.0
}

#[test]
fn zz_r24() {
    let base = std::env::current_dir().unwrap().join("r24-work");
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("pictures")).unwrap();
    let base = base.canonicalize().unwrap();
    for (name, width, height) in [("small.jpg", 600, 400), ("large.jpg", 6000, 4000)] {
        let photo = image::RgbImage::from_fn(width, height, |x, y| {
            let mixed = (x ^ (y << 13)).wrapping_mul(0x9e37_79b1).rotate_left(13);
            let noise = (mixed.wrapping_mul(0x85eb_ca6b) >> 26) as u8;
            image::Rgb([160 + noise, 10 + noise, 10 + noise])
        });
        let file = fs::File::create(base.join("pictures").join(name)).unwrap();
        image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(file), 92)
            .encode_image(&photo)
            .unwrap();
    }
    let small = std::env::var_os("R24_SMALL").is_some();

    let made = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        eframe::egui_wgpu::RendererOptions::PREDICTABLE,
    );
    println!("adapter: {}", made.adapter.get_info().name);
    let device = made.device.clone();
    let mut app = App::new(Editor::new(Page::new(Size::new(8.0, 8.0)), Extras::none()));
    app.save.folder = Some(base.join("scrapbooks"));
    app.recent = Recent::kept_in(base.join("config/recent"));
    app.pictures.pictures = Some(base.join("pictures"));
    app.pictures.documents = Some(base.join("pictures"));
    app.use_content(Content { builtin: None, user: None });
    let app = RefCell::new(app);
    {
        let mut h = builder().build_ui(|ui| app.borrow_mut().ui(ui));
        h.run();
        openscrap::app::save::save_as(&mut app.borrow_mut());
        h.run();
        h.get_by_role(Role::TextInput).focus();
        h.run();
        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.run();
        h.get_by_role(Role::TextInput).type_text("Mine");
        h.run();
        press(&mut h, "OK");
        h.run();
    }
    app.borrow_mut().editor.attach_gpu(&made).unwrap();
    let mut h = builder()
        .renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made))
        .build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    for shade in 1..4u8 {
        println!("empty page, background {shade}");
        app.borrow_mut().editor.page.background =
            openscrap::model::Paper::Solid(openscrap::model::Rgba {
                r: 200,
                g: 200,
                b: 60 * shade,
                a: 255,
            });
        let began = Instant::now();
        h.step();
        h.render().unwrap();
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        println!("  all {:.1}", ms(began));
        h.run();
    }
    let names: &[&str] = if small { &["small.jpg", "large.jpg"] } else { &["large.jpg"] };
    for (at, name) in names.iter().enumerate() {
        println!("--- {name}");
        h.key_press_modifiers(Modifiers::COMMAND, Key::Num1);
        h.run();
        h.get_by_role_and_label(Role::ListBoxOption, name).click();
        h.run();
        press(&mut h, "OK");
        let ready = Instant::now() + Duration::from_secs(6);
        while Instant::now() < ready {
            std::thread::sleep(Duration::from_millis(5));
            let began = Instant::now();
            h.step();
            let took = ms(began);
            if took > 100.0 {
                println!("before OK: step {took:.0} ms");
            }
        }
        press(&mut h, "OK");
        let mut after = 0;
        let mut frame = 0;
        while after < 8 {
            let began = Instant::now();
            h.step();
            let step = ms(began);
            let len = app.borrow().editor.page.len();
            let began = Instant::now();
            let mut rendered = 0.0;
            if len == at + 1 {
                after += 1;
                h.render().unwrap();
                rendered = ms(began);
            }
            let began = Instant::now();
            // Without `R24_POLL` the card's work waits for whoever needs it next, as in the test.
            if std::env::var_os("R24_POLL").is_some() {
                device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            }
            let waited = ms(began);
            println!(
                "frame {frame} on page {len}: step {step:.1} ms, render {rendered:.1}, then wait {waited:.1}"
            );
            frame += 1;
            std::thread::sleep(Duration::from_millis(2));
        }
        // The same pictures drawn again: the photo is moved a step at a time.
        for nudge in 0..4 {
            println!("nudge {nudge}");
            h.key_press(Key::ArrowRight);
            for _ in 0..3 {
                let began = Instant::now();
                h.step();
                let step = ms(began);
                h.render().unwrap();
                device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
                println!("  step {step:.1} ms, all {:.1}", ms(began));
            }
        }
    }
    let _ = fs::remove_dir_all(&base);
}
