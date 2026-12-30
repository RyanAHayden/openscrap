//! T79's timing tool, not part of the product: where the time of a text's double-click goes. It was
//! tests/t79_probe.rs while it ran.
use std::cell::RefCell;
use std::time::{Duration, Instant};

use egui::{Modifiers, PointerButton, Pos2, Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use openscrap::app::App;
use openscrap::editor::Editor;
use openscrap::features::Extras;
use openscrap::model::{ItemKind, Page, Placement, Size, TextItem};

fn click(h: &mut Harness<'_>, pos: Pos2) {
    let button = |pressed| egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    h.input_mut().events.extend([egui::Event::PointerMoved(pos), button(true), button(false)]);
}

fn ms(work: impl FnOnce()) -> f64 {
    let from = Instant::now();
    work();
    from.elapsed().as_secs_f64() * 1000.0
}

/// First click's frame, second click's frame, the frame after.
fn double(h: &mut Harness<'_>, at: Pos2) -> [f64; 3] {
    click(h, at);
    let first = ms(|| h.step());
    click(h, at);
    let second = ms(|| h.step());
    let after = ms(|| h.step());
    assert!(h.query_by_role_and_label(Role::Button, "Cancel").is_some());
    [first, second, after]
}

#[test]
fn probe() {
    let made = egui_kittest::wgpu::create_render_state(
        egui_kittest::wgpu::default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    println!("adapter {:?}", made.adapter.get_info().name);
    for (gpu, wait) in [(true, false), (true, true), (false, false)] {
        for _ in 0..3 {
            let mut page = Page::new(Size::new(8.0, 8.0));
            let text = ItemKind::Text(TextItem::caption("Summer"));
            page.add(text, Placement::new(1.0, 1.0, 6.0, 4.0));
            let app = RefCell::new(App::new(Editor::new(page, Extras::none())));
            let attach = ms(|| {
                if gpu {
                    app.borrow_mut().editor.attach_gpu(&made).unwrap();
                }
            });
            let mut h = Harness::builder()
                .with_size(vec2(1000.0, 720.0))
                .with_max_steps(200)
                .with_step_dt(1.0 / 60.0)
                .build_ui(|ui| app.borrow_mut().ui(ui));
            let run = ms(|| {
                h.run();
            });
            if wait {
                for _ in 0..20 {
                    std::thread::sleep(Duration::from_millis(50));
                    h.step();
                }
            }
            let at = app.borrow().editor.to_screen((4.0, 3.0));
            let one = double(&mut h, at);
            h.get_by_role_and_label(Role::Button, "Cancel").click();
            h.run();
            let two = double(&mut h, at);
            println!(
                "gpu {gpu} wait {wait}: attach {attach:.1} run {run:.1} first {one:.1?} second {two:.1?}"
            );
        }
    }
}
