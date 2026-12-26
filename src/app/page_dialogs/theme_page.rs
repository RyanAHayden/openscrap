//! A page of a theme, read from its template for Page > Add. The pictures it shows are put in a
//! folder of the app's own until the scrapbook is saved, which copies them into the scrapbook.

use std::fs::{self, DirBuilder};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::app::save;
use crate::project_model::{LoadedPage, ProjectPages};
use crate::template::{self, Template, TemplateError};

/// The folder the added pages' pictures wait in. It is gone when the app closes.
#[derive(Debug, Clone)]
pub(in crate::app) struct ThemePictures(Arc<Folder>);

#[derive(Debug)]
struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl ThemePictures {
    fn new() -> Result<ThemePictures, String> {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let since = std::time::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_nanos());
        let name = format!("{}-{}-{since}-{made}", crate::NAME, std::process::id());
        let path = std::env::temp_dir().join(name);
        let mut builder = DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        // Not one that is there already: it would be someone else's.
        builder.create(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(ThemePictures(Arc::new(Folder(path))))
    }

    /// A new folder in `kept`, for the pictures of pages imported from another scrapbook.
    pub(in crate::app) fn imported(kept: &mut Option<ThemePictures>) -> Result<PathBuf, String> {
        if kept.is_none() {
            *kept = Some(ThemePictures::new()?);
        }
        let root = kept.as_ref().map(|kept| kept.0.0.join("imported pages")).unwrap_or_default();
        let folder = (1..).map(|n: u32| root.join(n.to_string())).find(|folder| !folder.exists());
        let folder = folder.unwrap_or(root);
        fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        Ok(folder)
    }
}

/// Read this page of the template, named `name`, and put its pictures in the theme's part of
/// `kept`. Gives back the page and the folder its pictures are found in.
pub(super) fn read(
    file: &Path,
    page: usize,
    name: &str,
    kept: &mut Option<ThemePictures>,
) -> Result<(LoadedPage, PathBuf), String> {
    let why = |e: TemplateError| format!("{}: {e}", file.display());
    let mut template = Template::open(file).map_err(why)?;
    let map = template.page_map().map_err(why)?;
    let document = template.new_project(&template::windows_path(file)).map_err(why)?;
    let mut pages = ProjectPages::load(&document).pages;
    // The list of the theme's pages says which page it is by its name.
    let named = map.get(page).and_then(|one| pages.iter().position(|p| p.name() == one.page_name));
    let at = named.unwrap_or(page);
    if at >= pages.len() {
        return Err(format!("{}: the template does not have that page", file.display()));
    }
    let mut page = pages.swap_remove(at);
    page.set_name(name);
    page.forget_thumbnail();

    if kept.is_none() {
        *kept = Some(ThemePictures::new()?);
    }
    let root = kept.as_ref().map(|kept| kept.0.0.clone()).unwrap_or_default();
    // Each theme has a folder of its own: two may use one name for different pictures.
    let folder = root.join(file.file_stem().unwrap_or_default());
    for source in save::picture_files(&page.page) {
        let parts: Vec<&str> = source.split(['\\', '/']).filter(|part| !part.is_empty()).collect();
        if parts.iter().any(|part| [".", ".."].contains(part) || part.contains(':')) {
            continue;
        }
        let to = parts.iter().fold(folder.clone(), |to, part| to.join(part));
        if to.exists() {
            continue;
        }
        let bytes = match template.resource(&source) {
            Ok(bytes) => bytes,
            // A picture the theme does not have is shown as missing, as in a new scrapbook.
            Err(TemplateError::Missing(_)) => continue,
            Err(e) => return Err(why(e)),
        };
        let parent = to.parent().unwrap_or(&folder);
        let written = fs::create_dir_all(parent).and_then(|()| fs::write(&to, bytes));
        written.map_err(|e| format!("{}: {e}", to.display()))?;
    }
    Ok((page, folder))
}
