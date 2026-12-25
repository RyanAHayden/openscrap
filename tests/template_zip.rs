//! The template reader: a small `.sm2t` is zipped in memory and read back.

use std::io::{Cursor, Write};
use std::path::PathBuf;

use openscrap::template::*;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// The JPEG start-of-image marker, enough to stand in for a thumbnail.
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3, 0xFF, 0xD9];
const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 9, 9];

/// Builds a template shaped like the shipped "Crafty Charm": stored and
/// deflated entries, ISO-8859-1 XML with CRLF, a `©` byte (0xA9).
fn fixture() -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut add = |name: &str, bytes: &[u8], deflate: bool| {
        zip.start_file(name, if deflate { deflated } else { stored }).unwrap();
        zip.write_all(bytes).unwrap();
    };
    add("Resources/AutoPlay/Images/Charm 01.png", PNG, false);
    add("Resources/AutoPlay/Audio/song.ogg", b"OggS", false);
    add("thumbnail.dat", JPEG, true);
    add(
        "_filemap.xml",
        b"<?xml version=\"1.0\" encoding=\"iso-8859-1\"?><FileMap>\r\n\
<FileMapItem FileToInclude=\"AutoPlay\\Images\\Charm 01.png\"/>\r\n\
<FileMapItem FileToInclude=\"AutoPlay\\Audio\\song.ogg\"/>\r\n</FileMap>\r\n",
        true,
    );
    add(
        "_pagemap.xml",
        b"<?xml version=\"1.0\" encoding=\"iso-8859-1\"?><FileMap>\r\n\
<PageTemplate TemplateName=\"Charm Page 1\" Thumbnail=\"_pgImage_0.jpg\" PageName=\"Page 1\"/>\r\n\
<PageTemplate TemplateName=\"Charm Page 2\" Thumbnail=\"_pgImage_1.jpg\" PageName=\"Page 2\"/>\r\n\
</FileMap>\r\n",
        true,
    );
    add("_pgImage_0.jpg", &[JPEG, b"0"].concat(), true);
    add("_pgImage_1.jpg", &[JPEG, b"1"].concat(), true);
    add(
        "_sbm_author_info",
        b"<?xml version=\"1.0\" encoding=\"iso-8859-1\"?><AuthorInfo Copyright=\"Copyright \xA9 2009 Someone\" \
Designer=\"A Designer\" Email=\"\" Website=\"www.example.com\"/>",
        true,
    );
    add("_sbm_template.sbm", b"<DocumentData><Page Name=\"Page 1\"/></DocumentData>", true);
    zip.finish().unwrap().into_inner()
}

#[test]
fn lists_entries_in_zip_order() {
    let bytes = fixture();
    let t = Template::from_bytes(&bytes).unwrap();
    let entries = t.entries();
    assert_eq!(entries.len(), 9);
    assert_eq!(entries[0], "Resources/AutoPlay/Images/Charm 01.png");
    assert_eq!(entries[8], PAGES_ENTRY);
    assert!(t.has("THUMBNAIL.DAT"), "names match case-insensitively");
}

#[test]
fn reads_page_map() {
    let bytes = fixture();
    let mut t = Template::from_bytes(&bytes).unwrap();
    let map = t.page_map().unwrap();
    assert_eq!(
        map,
        vec![
            PageMapItem {
                template_name: "Charm Page 1".into(),
                thumbnail: "_pgImage_0.jpg".into(),
                page_name: "Page 1".into(),
            },
            PageMapItem {
                template_name: "Charm Page 2".into(),
                thumbnail: "_pgImage_1.jpg".into(),
                page_name: "Page 2".into(),
            },
        ]
    );
}

#[test]
fn reads_file_map_and_resources() {
    let bytes = fixture();
    let mut t = Template::from_bytes(&bytes).unwrap();
    let files = t.file_map().unwrap();
    assert_eq!(files, vec!["AutoPlay\\Images\\Charm 01.png", "AutoPlay\\Audio\\song.ogg"]);
    assert_eq!(t.resource(&files[0]).unwrap(), PNG);
    assert_eq!(t.resource(&files[1]).unwrap(), b"OggS");
    assert_eq!(t.resource_files(), vec!["AutoPlay/Images/Charm 01.png", "AutoPlay/Audio/song.ogg"]);
    assert_eq!(resource_entry("AutoPlay\\Images\\x.png"), "Resources/AutoPlay/Images/x.png");
}

#[test]
fn reads_author_info_as_latin1() {
    let bytes = fixture();
    let mut t = Template::from_bytes(&bytes).unwrap();
    let author = t.author_info().unwrap().unwrap();
    assert_eq!(author.copyright, "Copyright © 2009 Someone");
    assert_eq!(author.designer, "A Designer");
    assert_eq!(author.email, "");
    assert_eq!(author.website, "www.example.com");
}

#[test]
fn reads_thumbnails() {
    let bytes = fixture();
    let mut t = Template::from_bytes(&bytes).unwrap();
    assert_eq!(t.thumbnail().unwrap(), JPEG);
    assert_eq!(image_kind(JPEG), ImageKind::Jpeg);
    assert_eq!(image_kind(PNG), ImageKind::Png);
    assert_eq!(image_kind(b"OggS"), ImageKind::Unknown);
    assert_eq!(t.page_thumbnail_names().unwrap(), vec!["_pgImage_0.jpg", "_pgImage_1.jpg"]);
    assert_eq!(t.page_thumbnail(1).unwrap(), [JPEG, b"1"].concat());
    assert!(matches!(t.page_thumbnail(2), Err(TemplateError::Missing(_))));
    assert!(t.pages_xml().unwrap().starts_with("<DocumentData>"));
}

/// Like "Blank Scrapbook": no page map, an empty `<FileMap/>`, one `_pgImage_0.jpg`,
/// an author line with no `<?xml?>` line, and a PNG `thumbnail.dat`.
#[test]
fn blank_template_without_page_map() {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default();
    for (name, bytes) in [
        ("_filemap.xml", &b"<FileMap/>\r\n"[..]),
        ("_pgImage_0.jpg", JPEG),
        ("_sbm_author_info", b"<AuthorInfo Designer=\"Scrapbook MAX!\" Email=\"\"/>"),
        ("_sbm_template.sbm", b"<DocumentData/>"),
        ("thumbnail.dat", PNG),
    ] {
        zip.start_file(name, opts).unwrap();
        zip.write_all(bytes).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let mut t = Template::from_bytes(&bytes).unwrap();
    assert!(t.page_map().unwrap().is_empty());
    assert!(t.file_map().unwrap().is_empty());
    let author = t.author_info().unwrap().unwrap();
    assert_eq!(author.designer, "Scrapbook MAX!");
    assert_eq!(author.copyright, "", "a missing attribute reads as empty");
    assert_eq!(image_kind(&t.thumbnail().unwrap()), ImageKind::Png);
    assert_eq!(t.page_thumbnail_names().unwrap(), vec!["_pgImage_0.jpg"]);
    assert!(t.resource_files().is_empty());
}

#[test]
fn not_a_zip_is_an_error() {
    assert!(matches!(Template::from_bytes(b"not a zip"), Err(TemplateError::Zip(_))));
}

/// Reads the templates of the original install when this machine has one
/// (`OPENSCRAP_INSTALL`, or the shared `context/` dump); otherwise passes.
#[test]
fn reads_the_shipped_templates_when_present() {
    let root = std::env::var_os("OPENSCRAP_INSTALL").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("context/wine-full/drive_c/Program Files (x86)/Scrapbook MAX! 2.0")
    });
    let Ok(dir) = std::fs::read_dir(root.join("Templates")) else {
        eprintln!("no install here: skipped");
        return;
    };
    for entry in dir.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|e| !e.eq_ignore_ascii_case("sm2t")) {
            continue;
        }
        let mut t = Template::open(&path).unwrap();
        let author = t.author_info().unwrap();
        assert!(author.is_some_and(|a| !a.designer.is_empty()), "{path:?}");
        // Blank Scrapbook's thumbnail.dat is a PNG, the others' a JPEG.
        assert_ne!(image_kind(&t.thumbnail().unwrap()), ImageKind::Unknown, "{path:?}");
        let names = t.page_thumbnail_names().unwrap();
        assert!(!names.is_empty(), "{path:?}");
        for i in 0..names.len() {
            let kind = image_kind(&t.page_thumbnail(i).unwrap());
            assert_eq!(kind, ImageKind::Jpeg, "{path:?} page {i}");
        }
        for file in t.file_map().unwrap() {
            assert!(!t.resource(&file).unwrap().is_empty(), "{path:?} {file}");
        }
        assert!(t.pages_xml().unwrap().contains("<Page"), "{path:?}");
    }
}
