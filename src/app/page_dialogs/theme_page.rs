//! A page of a theme, read from its template for Page > Add. The pictures it shows are put in a
//! folder of the app's own until the scrapbook is saved, which copies them into the scrapbook.

use std::collections::HashMap;
use std::fs::{self, DirBuilder};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::app::import_pages::{numbered, picture_names};
use crate::editor::Editor;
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
        // Only Unix changes it.
        #[cfg_attr(not(unix), allow(unused_mut))]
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
///
/// The open scrapbook can have another picture under the same name: the theme's is named `name_1`
/// then, as in Page > Import.
pub(super) fn read(
    file: &Path,
    page: usize,
    name: &str,
    editor: &Editor,
    kept: &mut Option<ThemePictures>,
) -> Result<(LoadedPage, PathBuf), String> {
    let why = |e: TemplateError| format!("{}: {e}", file.display());
    let mut template = Template::open(file).map_err(why)?;
    let map = template.page_map().map_err(why)?;
    let mut document = template.new_project(&template::windows_path(file)).map_err(why)?;
    // The list of the theme's pages says which page it is by its name.
    let pages = ProjectPages::load(&document).pages;
    let named = map.get(page).and_then(|one| pages.iter().position(|p| p.name() == one.page_name));
    let at = named.unwrap_or(page);
    if at >= document.pages.len() {
        return Err(format!("{}: the template does not have that page", file.display()));
    }
    document.pages = vec![document.pages.swap_remove(at)];

    if kept.is_none() {
        *kept = Some(ThemePictures::new()?);
    }
    let root = kept.as_ref().map(|kept| kept.0.0.clone()).unwrap_or_default();
    // Each theme has a folder of its own: two may use one name for different pictures.
    let folder = root.join(file.file_stem().unwrap_or_default());
    // The name in the theme, and the one it gets here.
    let mut renamed: HashMap<String, String> = HashMap::new();
    for source in document.pages.iter_mut().flat_map(picture_names) {
        let parts: Vec<&str> = source.split(['\\', '/']).filter(|part| !part.is_empty()).collect();
        if parts.iter().any(|part| [".", ".."].contains(part) || part.contains(':')) {
            continue;
        }
        let wanted = parts.join("\\");
        if let Some(new) = renamed.get(&wanted) {
            source.clone_from(new);
            continue;
        }
        let bytes = match template.resource(source) {
            Ok(bytes) => Some(bytes),
            // One the theme does not have may be the install's. Else it is shown as missing, as in
            // a new scrapbook: it gets no other picture's name.
            Err(TemplateError::Missing(_)) => installed(editor, &root, &wanted),
            Err(e) => return Err(why(e)),
        };
        let mut new = None;
        for candidate in numbered(&wanted) {
            // Another picture of this page has it.
            if renamed.values().any(|taken| *taken == candidate) {
                continue;
            }
            let there = editor.images.resolve(&candidate);
            let free = there.is_none();
            // Added before, or one the scrapbook has too.
            let same = |there: PathBuf| bytes.is_some() && fs::read(there).ok() == bytes;
            if free || there.is_some_and(same) {
                new = Some((candidate, free));
                break;
            }
        }
        let Some((new, free)) = new else { continue };
        if let Some(bytes) = bytes.filter(|_| free) {
            let to = new.split('\\').fold(folder.clone(), |to, part| to.join(part));
            let made = to.parent().map_or(Ok(()), fs::create_dir_all);
            let written = made.and_then(|()| fs::write(&to, bytes));
            written.map_err(|e| format!("{}: {e}", to.display()))?;
        }
        source.clone_from(&new);
        renamed.insert(wanted, new);
    }
    let mut page = ProjectPages::load(&document).pages.swap_remove(0);
    page.set_name(name);
    page.forget_thumbnail();
    Ok((page, folder))
}

/// The install's picture of this name: not one of the open scrapbook, nor one in `waiting`, where
/// the pictures of added pages are.
fn installed(editor: &Editor, waiting: &Path, name: &str) -> Option<Vec<u8>> {
    let own = editor.folder();
    let mut roots =
        editor.images.roots().iter().filter(|root| {
            !root.starts_with(waiting) && !own.is_some_and(|own| root.starts_with(own))
        });
    roots.find_map(|root| {
        fs::read(name.split('\\').fold(root.clone(), |to, part| to.join(part))).ok()
    })
}
