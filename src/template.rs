//! Template reader: a Scrapbook MAX! 2 template (`.sm2t`) is a plain ZIP.
//!
//! Inside are the pages (`_sbm_template.sbm`, the project XML), a page map
//! (`_pagemap.xml`: page name and thumbnail per page), a file map
//! (`_filemap.xml`: each resource the pages use), the author line
//! (`_sbm_author_info`), page thumbnails (`_pgImage_N.jpg`, JPEG 136x136), the
//! template's own picture (`thumbnail.dat`) and the pictures and sounds under
//! `Resources/AutoPlay/`. The small XML files are ISO-8859-1.
//! Format notes: `research/content-formats.md`.

use std::fmt;
use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;

/// The entry that holds the template's pages, as project XML.
pub const PAGES_ENTRY: &str = "_sbm_template.sbm";
/// The entry that links each page to its thumbnail.
pub const PAGE_MAP_ENTRY: &str = "_pagemap.xml";
/// The entry that lists the resources the pages use.
pub const FILE_MAP_ENTRY: &str = "_filemap.xml";
/// The entry that credits the template's designer.
pub const AUTHOR_ENTRY: &str = "_sbm_author_info";
/// The template's picture in the New dialog (136x136; JPEG, or PNG in Blank Scrapbook).
pub const THUMBNAIL_ENTRY: &str = "thumbnail.dat";
/// The folder inside the ZIP that `File` paths in the pages resolve against.
pub const RESOURCES_FOLDER: &str = "Resources/";

/// What went wrong reading a template.
#[derive(Debug)]
pub enum TemplateError {
    Io(std::io::Error),
    /// Not a ZIP, or a broken one.
    Zip(zip::result::ZipError),
    /// An entry the reader needs is not in the ZIP.
    Missing(String),
    /// An XML entry does not parse.
    Xml {
        entry: String,
        message: String,
    },
}

impl fmt::Display for TemplateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TemplateError::Io(e) => write!(f, "cannot read the template: {e}"),
            TemplateError::Zip(e) => write!(f, "the template is not a readable ZIP: {e}"),
            TemplateError::Missing(name) => write!(f, "the template has no {name}"),
            TemplateError::Xml { entry, message } => {
                write!(f, "the template's {entry} is not readable XML: {message}")
            }
        }
    }
}

impl std::error::Error for TemplateError {}

impl From<std::io::Error> for TemplateError {
    fn from(e: std::io::Error) -> Self {
        TemplateError::Io(e)
    }
}

impl From<zip::result::ZipError> for TemplateError {
    fn from(e: zip::result::ZipError) -> Self {
        match e {
            zip::result::ZipError::Io(io) => TemplateError::Io(io),
            other => TemplateError::Zip(other),
        }
    }
}

/// One line of `_pagemap.xml`: a template page and its thumbnail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageMapItem {
    /// `TemplateName`, e.g. "Crafty Charm Page 1".
    pub template_name: String,
    /// `Thumbnail`: the entry name of the page's thumbnail, e.g. `_pgImage_0.jpg`.
    pub thumbnail: String,
    /// `PageName`, e.g. "Page 1".
    pub page_name: String,
}

/// `_sbm_author_info`: who made the template.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AuthorInfo {
    pub copyright: String,
    pub designer: String,
    pub email: String,
    pub website: String,
}

/// An open template. Generic over the reader so a template can be read from a
/// file or from bytes in memory.
pub struct Template<R: Read + Seek> {
    zip: zip::ZipArchive<R>,
}

impl Template<File> {
    /// Opens a `.sm2t` file.
    pub fn open(path: &Path) -> Result<Self, TemplateError> {
        Template::from_reader(File::open(path)?)
    }
}

impl<'a> Template<std::io::Cursor<&'a [u8]>> {
    /// Reads a template held in memory.
    pub fn from_bytes(bytes: &'a [u8]) -> Result<Self, TemplateError> {
        Template::from_reader(std::io::Cursor::new(bytes))
    }
}

impl<R: Read + Seek> Template<R> {
    pub fn from_reader(reader: R) -> Result<Self, TemplateError> {
        Ok(Template { zip: zip::ZipArchive::new(reader)? })
    }

    /// Every entry name, in the ZIP's order (folders left out).
    pub fn entries(&self) -> Vec<String> {
        (0..self.zip.len())
            .filter_map(|i| self.zip.name_for_index(i))
            .filter(|n| !n.ends_with('/'))
            .map(str::to_string)
            .collect()
    }

    /// Whether the template has an entry by this name (case-insensitive, as on Windows).
    pub fn has(&self, name: &str) -> bool {
        self.find(name).is_some()
    }

    /// The bytes of one entry. The name is matched exactly first, then
    /// case-insensitively, as the original ran on Windows.
    pub fn read(&mut self, name: &str) -> Result<Vec<u8>, TemplateError> {
        let index = self.find(name).ok_or_else(|| TemplateError::Missing(name.to_string()))?;
        let mut file = self.zip.by_index(index)?;
        let mut bytes = Vec::with_capacity(file.size() as usize);
        file.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    /// `_sbm_template.sbm` as text (decoded from ISO-8859-1).
    pub fn pages_xml(&mut self) -> Result<String, TemplateError> {
        Ok(latin1(&self.read(PAGES_ENTRY)?))
    }

    /// `_pagemap.xml`. The Blank Scrapbook template has none: that is an empty list.
    pub fn page_map(&mut self) -> Result<Vec<PageMapItem>, TemplateError> {
        if !self.has(PAGE_MAP_ENTRY) {
            return Ok(Vec::new());
        }
        let text = latin1(&self.read(PAGE_MAP_ENTRY)?);
        let doc = parse(PAGE_MAP_ENTRY, &text)?;
        Ok(doc
            .descendants()
            .filter(|n| n.has_tag_name("PageTemplate"))
            .map(|n| PageMapItem {
                template_name: attr(n, "TemplateName"),
                thumbnail: attr(n, "Thumbnail"),
                page_name: attr(n, "PageName"),
            })
            .collect())
    }

    /// `_filemap.xml`: each `FileToInclude`, as written (`AutoPlay\Images\x.png`,
    /// relative to `Resources/`). Missing or empty is an empty list.
    pub fn file_map(&mut self) -> Result<Vec<String>, TemplateError> {
        if !self.has(FILE_MAP_ENTRY) {
            return Ok(Vec::new());
        }
        let text = latin1(&self.read(FILE_MAP_ENTRY)?);
        let doc = parse(FILE_MAP_ENTRY, &text)?;
        Ok(doc
            .descendants()
            .filter(|n| n.has_tag_name("FileMapItem"))
            .map(|n| attr(n, "FileToInclude"))
            .filter(|f| !f.is_empty())
            .collect())
    }

    /// `_sbm_author_info`, or `None` when the template has none.
    pub fn author_info(&mut self) -> Result<Option<AuthorInfo>, TemplateError> {
        if !self.has(AUTHOR_ENTRY) {
            return Ok(None);
        }
        let text = latin1(&self.read(AUTHOR_ENTRY)?);
        let doc = parse(AUTHOR_ENTRY, &text)?;
        let Some(n) = doc.descendants().find(|n| n.has_tag_name("AuthorInfo")) else {
            return Ok(Some(AuthorInfo::default()));
        };
        Ok(Some(AuthorInfo {
            copyright: attr(n, "Copyright"),
            designer: attr(n, "Designer"),
            email: attr(n, "Email"),
            website: attr(n, "Website"),
        }))
    }

    /// The template's own picture (`thumbnail.dat`): JPEG or PNG bytes, the
    /// name does not say which ([`image_kind`] tells).
    pub fn thumbnail(&mut self) -> Result<Vec<u8>, TemplateError> {
        self.read(THUMBNAIL_ENTRY)
    }

    /// The names of the page thumbnails, in page order: from the page map when
    /// there is one, else every `_pgImage_N.jpg` sorted by N.
    pub fn page_thumbnail_names(&mut self) -> Result<Vec<String>, TemplateError> {
        let map = self.page_map()?;
        if !map.is_empty() {
            return Ok(map.into_iter().map(|p| p.thumbnail).collect());
        }
        let mut numbered: Vec<(u32, String)> = self
            .entries()
            .into_iter()
            .filter_map(|name| {
                let lower = name.to_ascii_lowercase();
                let n = lower.strip_prefix("_pgimage_")?.strip_suffix(".jpg")?.parse().ok()?;
                Some((n, name))
            })
            .collect();
        numbered.sort();
        Ok(numbered.into_iter().map(|(_, name)| name).collect())
    }

    /// One page thumbnail's JPEG bytes, by page index (0 is the first page).
    pub fn page_thumbnail(&mut self, page: usize) -> Result<Vec<u8>, TemplateError> {
        let names = self.page_thumbnail_names()?;
        let missing = || TemplateError::Missing(format!("thumbnail for page {}", page + 1));
        let name = names.get(page).filter(|n| !n.is_empty()).ok_or_else(missing)?.clone();
        self.read(&name)
    }

    /// The entries under `Resources/AutoPlay/` (pictures, sounds), as paths
    /// relative to `Resources/` with forward slashes (`AutoPlay/Images/x.png`).
    pub fn resource_files(&self) -> Vec<String> {
        self.entries()
            .into_iter()
            .filter_map(|name| {
                let rest = strip_prefix_ignore_case(&name, RESOURCES_FOLDER)?;
                strip_prefix_ignore_case(rest, "AutoPlay/")?;
                Some(rest.to_string())
            })
            .collect()
    }

    /// One resource's bytes, by the path a page or the file map writes
    /// (`AutoPlay\Images\x.png`, backslashes or slashes, relative to `Resources/`).
    pub fn resource(&mut self, path: &str) -> Result<Vec<u8>, TemplateError> {
        self.read(&resource_entry(path))
    }

    fn find(&self, name: &str) -> Option<usize> {
        self.zip.index_for_name(name).or_else(|| {
            (0..self.zip.len())
                .find(|&i| self.zip.name_for_index(i).is_some_and(|n| n.eq_ignore_ascii_case(name)))
        })
    }
}

/// What kind of picture some bytes are, from their first bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    Jpeg,
    Png,
    Unknown,
}

/// Sniffs JPEG (`FF D8`) or PNG (`89 50 4E 47`): the original's file names
/// (`thumbnail.dat`, `.jpi`) do not say which.
pub fn image_kind(bytes: &[u8]) -> ImageKind {
    if bytes.starts_with(&[0xFF, 0xD8]) {
        ImageKind::Jpeg
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        ImageKind::Png
    } else {
        ImageKind::Unknown
    }
}

/// The ZIP entry name for a resource path written in a page or the file map.
pub fn resource_entry(path: &str) -> String {
    let path = path.replace('\\', "/");
    let path = path.trim_start_matches('/');
    format!("{RESOURCES_FOLDER}{path}")
}

fn strip_prefix_ignore_case<'s>(s: &'s str, prefix: &str) -> Option<&'s str> {
    let head = s.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix).then(|| &s[prefix.len()..])
}

/// ISO-8859-1 bytes to text: each byte is the code point of the same number.
pub fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

fn parse<'t>(entry: &str, text: &'t str) -> Result<roxmltree::Document<'t>, TemplateError> {
    roxmltree::Document::parse(text)
        .map_err(|e| TemplateError::Xml { entry: entry.to_string(), message: e.to_string() })
}

fn attr(node: roxmltree::Node<'_, '_>, name: &str) -> String {
    node.attribute(name).unwrap_or_default().to_string()
}
