//! The text cut or copied objects are on the system's clipboard as, the original's: an
//! `<IR_CB_SBMAX_OBJECTS>` element that names where they are from, with each `<Object>` as the
//! project file has it (`research/ui-inventory.md`, "The clipboard's text").

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use roxmltree::Node;

use super::{
    Element, Object, ObjectBody, ProjectError, Writer, elements, opt_child, read_object, text_of,
    write_object,
};

/// The element the text is.
const ROOT: &str = "IR_CB_SBMAX_OBJECTS";
/// The element that says where a picture object's files are.
const FILES: &str = "MediaFiles";

/// Objects that were cut or copied, as the system's clipboard has them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CopiedObjects {
    /// The name of the page they are from.
    pub page_name: String,
    /// The project they are from: openscrap writes its file's whole path, or nothing when it was
    /// never saved.
    pub project_name: String,
    /// The name of the dominant one.
    pub dominant: String,
    /// The objects, bottom first.
    pub objects: Vec<Object>,
    /// Where the picture files are that the objects name, by those names.
    pub files: BTreeMap<String, String>,
}

impl CopiedObjects {
    /// Whether this text is meant to be copied objects. It may still be broken.
    pub fn is_in(text: &str) -> bool {
        let text = text.trim_start_matches('\u{feff}').trim_start();
        let start = match text.strip_prefix("<?xml") {
            Some(rest) => rest.split_once("?>").map_or("", |(_, rest)| rest.trim_start()),
            None => text,
        };
        start.strip_prefix('<').is_some_and(|start| start.starts_with(ROOT))
    }

    /// Reads the text.
    pub fn parse(text: &str) -> Result<CopiedObjects, ProjectError> {
        // Text from Windows programs can end in a zero.
        let text = text.trim_start_matches('\u{feff}').trim_end_matches('\0').trim();
        let xml = roxmltree::Document::parse(text).map_err(|e| ProjectError::Xml(e.to_string()))?;
        let root = xml.root_element();
        if root.tag_name().name() != ROOT {
            return Err(ProjectError::NotAProject { root: root.tag_name().name().to_string() });
        }
        let named = |name: &str| {
            let given = root.attribute(name).map(str::to_string);
            given.or_else(|| opt_child(root, name).map(text_of)).unwrap_or_default()
        };
        let mut copied = CopiedObjects {
            page_name: named("SourcePageName"),
            project_name: named("SourceProjectName"),
            dominant: named("DominantObjectName"),
            ..CopiedObjects::default()
        };
        for node in elements(root) {
            if node.has_tag_name("Object") {
                let mut object = read_object(node)?;
                copied.take_files(&mut object);
                copied.objects.push(object);
            } else if node.has_tag_name(FILES)
                && let Some(object) = copied.objects.last()
            {
                // The notes do not say whether it is in its object or after it.
                note_files(object, |name| attribute(node, name), &mut copied.files);
            }
        }
        Ok(copied)
    }

    /// The text. Every character is ISO-8859-1 (others are escaped).
    pub fn to_xml(&self) -> String {
        let mut w = Writer::default();
        w.open(
            ROOT,
            &[
                ("SourcePageName", self.page_name.clone()),
                ("SourceProjectName", self.project_name.clone()),
                ("DominantObjectName", self.dominant.clone()),
            ],
        );
        for object in &self.objects {
            let mut object = object.clone();
            self.add_files(&mut object);
            write_object(&mut w, &object);
        }
        w.close(ROOT);
        w.out
    }

    /// Take the elements that say where files are out of this object and those in it.
    fn take_files(&mut self, object: &mut Object) {
        let (files, extra): (Vec<Element>, _) =
            std::mem::take(&mut object.extra).into_iter().partition(|e| e.name == FILES);
        object.extra = extra;
        for element in files {
            let value = |name: &str| {
                let found = element.attributes.iter().find(|(other, _)| other == name);
                found.map(|(_, value)| value.clone()).unwrap_or_default()
            };
            note_files(object, value, &mut self.files);
        }
        if let ObjectBody::Group(group) = &mut object.body {
            group.objects.iter_mut().for_each(|member| self.take_files(member));
        }
    }

    /// Say in this picture, and in those in this group, where its files are.
    fn add_files(&self, object: &mut Object) {
        if let ObjectBody::Group(group) = &mut object.body {
            group.objects.iter_mut().for_each(|member| self.add_files(member));
        }
        let Some(named) = named_files(object) else { return };
        let attributes = named.map(|(attribute, name)| {
            (attribute.to_string(), self.files.get(name).cloned().unwrap_or_default())
        });
        let (name, attributes) = (FILES.to_string(), attributes.to_vec());
        object.extra.push(Element { name, attributes, ..Element::default() });
    }
}

fn attribute(node: Node<'_, '_>, name: &str) -> String {
    node.attribute(name).unwrap_or_default().to_string()
}

/// The files a picture object names, each with the attribute that says where it is.
fn named_files(object: &Object) -> Option<[(&'static str, &str); 3]> {
    let ObjectBody::Picture(picture) = &object.body else { return None };
    let image = &picture.image;
    let eraser = image.eraser.as_ref().map_or("", |eraser| &eraser.file);
    Some([("ImageFile", &image.file), ("ShapeFile", &image.shape_file), ("EraserFile", eraser)])
}

fn note_files(
    object: &Object,
    value: impl Fn(&str) -> String,
    files: &mut BTreeMap<String, String>,
) {
    for (attribute, name) in named_files(object).into_iter().flatten() {
        let file = value(attribute);
        if !name.is_empty() && !file.is_empty() {
            files.insert(name.to_string(), file);
        }
    }
}

/// A file's path as the text has it: the way Windows programs know it, those under Wine too, where
/// drive Z: is the whole disk.
pub fn written_path(file: &Path) -> String {
    let path = file.to_string_lossy();
    // A name can have a backslash here, which Windows would take for a folder.
    if cfg!(windows) || !path.starts_with('/') || path.contains('\\') {
        return path.into_owned();
    }
    format!("Z:{}", path.replace('/', "\\"))
}

/// The files a path in the text can mean. Off Windows, one on a drive is Wine's: Z: is the whole
/// disk, and C: one of these `drive_c` folders.
pub fn read_path(path: &str, drives_c: &[PathBuf]) -> Vec<PathBuf> {
    let on_drive = path.split_once(':').filter(|(_, rest)| rest.starts_with(['\\', '/']));
    let Some((drive, rest)) = on_drive.filter(|_| !cfg!(windows)) else {
        return vec![PathBuf::from(path)];
    };
    let under = |root: &Path| {
        let parts = rest.split(['\\', '/']).filter(|part| !part.is_empty());
        parts.fold(root.to_path_buf(), |path, part| path.join(part))
    };
    match drive {
        "Z" | "z" => vec![under(Path::new("/"))],
        "C" | "c" => drives_c.iter().map(|root| under(root)).collect(),
        _ => Vec::new(),
    }
}

impl Object {
    /// Every place in the object that names a picture: what a picture shows and is cut by, and what
    /// letters are filled with. Those of a group's objects are among them; some may be empty.
    pub fn picture_names(&mut self) -> Vec<&mut String> {
        match &mut self.body {
            ObjectBody::Picture(picture) => {
                let image = &mut picture.image;
                let mut names = vec![&mut image.file, &mut image.shape_file];
                names.extend(image.eraser.as_mut().map(|eraser| &mut eraser.file));
                names
            }
            ObjectBody::Caption(text) => vec![&mut text.fill.pattern_image],
            ObjectBody::JournalText(text) => vec![&mut text.fill.pattern_image],
            ObjectBody::RibbonText(text) => vec![&mut text.fill.pattern_image],
            ObjectBody::Group(group) => {
                group.objects.iter_mut().flat_map(Object::picture_names).collect()
            }
            ObjectBody::Other { .. } => Vec::new(),
        }
    }
}
