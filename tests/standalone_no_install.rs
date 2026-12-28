//! openscrap starts with no Scrapbook MAX! 2 anywhere: Welcome and Create New Scrapbook show no
//! missing-install line, and the built-in gallery and whatever built-in themes there are load.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use egui::{Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use openscrap::app::{App, welcome};
use openscrap::builtin_content::Content;
use openscrap::features::Extras;
use openscrap::gallery::{ContentKind, scan_galleries};

/// An empty home folder, gone when the test ends.
struct Home(PathBuf);

impl Home {
    fn new(name: &str) -> Home {
        let path = std::env::temp_dir().join(format!("openscrap-{name}-{}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Home(path)
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn says_missing(h: &Harness<'_>) -> bool {
    ["not found", "Find It", "Scrapbook MAX! 2"]
        .iter()
        .any(|text| h.query_by_label_contains(text).is_some())
}

/// Pictures to look at are left in `target/tmp/no-install-shots`, where there is a GPU.
#[test]
fn welcome_and_create_new_scrapbook_need_no_install() {
    let home = Home::new("empty-home");
    // SAFETY: the only other test of this file reads no environment variable of this process.
    unsafe {
        std::env::set_var("HOME", &home.0);
        std::env::set_var("USERPROFILE", &home.0);
        for name in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_DOCUMENTS_DIR", "WINEPREFIX"] {
            std::env::remove_var(name);
        }
    }

    let mut app = App::blank(Extras::none());
    app.load_user();
    welcome::start(&mut app);
    let made = std::panic::catch_unwind(|| {
        egui_kittest::wgpu::create_render_state(
            egui_kittest::wgpu::default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        )
    });
    let made = match made {
        Ok(made) => Some(made),
        Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_some() => {
            std::panic::resume_unwind(e)
        }
        Err(_) => None,
    };
    if let Some(made) = &made {
        app.editor.attach_gpu(made).unwrap();
    }
    let app = RefCell::new(app);
    let mut builder = Harness::builder().with_size(vec2(1000.0, 720.0)).with_max_steps(200);
    let drawn = made.is_some();
    if let Some(made) = made {
        builder = builder.renderer(egui_kittest::wgpu::WgpuTestRenderer::from_render_state(made));
    }
    let mut h = builder.build_ui(|ui| app.borrow_mut().ui(ui));
    h.run();
    let shot = |h: &mut Harness<'_>, name: &str| {
        if drawn {
            let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("no-install-shots");
            fs::create_dir_all(&dir).unwrap();
            h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
        }
    };

    assert!(h.query_by_label("Create a New Scrapbook").is_some());
    assert!(!says_missing(&h));
    shot(&mut h, "welcome");

    h.get_by_role_and_label(Role::Button, "Create a New Scrapbook").click();
    h.run();
    assert!(!says_missing(&h));
    let themes: Vec<String> = h
        .query_all_by_role(Role::ListBoxOption)
        .filter_map(|one| one.accesskit_node().label().map(|label| label.to_string()))
        .collect();
    assert_eq!(themes.first().map(String::as_str), Some("Blank Scrapbook"));
    shot(&mut h, "new-scrapbook");

    let content = Content::find();
    let builtin = content.builtin.as_ref().expect("the built-in content is found");
    for theme in openscrap::template::themes(&builtin.templates()) {
        assert!(themes.contains(&theme.name), "{} is not listed: {themes:?}", theme.name);
    }
    let gallery = scan_galleries([builtin.gallery()]);
    let found = gallery.iter().find(|category| category.kind == ContentKind::Embellishments);
    assert!(found.is_some_and(|category| category.picture_count() > 0));
}

#[test]
fn the_program_has_no_option_to_find_an_install() {
    let out = Command::new(env!("CARGO_BIN_EXE_openscrap")).arg("--find-install").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    let usage = String::from_utf8_lossy(&out.stderr);
    assert!(usage.contains("Usage:") && !usage.contains("Scrapbook MAX"), "{usage}");
}
