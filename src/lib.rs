//! openscrap: a Rust remake of the original scrapbooking app.

pub mod app;
pub mod builtin_content;
pub mod cutout;
pub mod editor;
pub mod effects;
pub mod features;
pub mod gallery;
mod memory;
pub mod model;
pub mod online_search;
pub mod page_render;
pub mod project;
pub mod project_model;
pub mod publish;
pub mod sbm;
pub mod system_fonts;
pub mod template;
pub mod terminal;
pub mod text_metrics;
pub mod update;

#[global_allocator]
static MEMORY: memory::InParts = memory::InParts;

/// The program's name, as shown to the user.
pub const NAME: &str = "openscrap";

/// The crate version, from Cargo.toml.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// One line that names the program and its version.
pub fn version_line() -> String {
    format!("{NAME} {VERSION}")
}
