//! All pages as web pages in a folder: one for each, with its picture and links to the others.
//! What is decided here is in `research/publishing-pdf-html.md`.

use std::fmt::Write;
use std::path::PathBuf;

use super::images::{page_jpeg, write_file};
use super::{Progress, PublishError};
use crate::model::Page;
use crate::page_render::{Gpu, Images};

const STYLE: &str = "\
body { margin: 0; padding: 16px; background: #f2f2f2; color: #222; font-family: sans-serif; \
text-align: center; }
h1 { margin: 0 0 12px; font-size: 24px; }
img { max-width: 100%; height: auto; box-shadow: 0 2px 8px rgba(0, 0, 0, 0.3); }
nav { margin: 12px 0; line-height: 2; }
nav a, nav b { margin: 0 6px; }
a { color: #0b57a4; }";

/// A page to publish.
#[derive(Debug, Clone)]
pub struct HtmlPage {
    pub name: String,
    pub page: Page,
    /// Its picture's size in pixels.
    pub size: (u32, u32),
}

/// Web pages to make.
#[derive(Debug, Clone)]
pub struct HtmlJob {
    /// The scrapbook's name.
    pub title: String,
    pub pages: Vec<HtmlPage>,
    /// Of the pictures, 1 to 100.
    pub quality: u8,
    pub folder: PathBuf,
}

/// The file of page number `index`. A browser opens the first one for the folder.
fn page_file(index: usize) -> String {
    if index == 0 { "index.html".to_string() } else { format!("page-{}.html", index + 1) }
}

/// The picture of page number `index`, as the web pages name it.
fn picture_file(index: usize) -> String {
    format!("images/page-{}.jpg", index + 1)
}

/// Text as HTML has it, in a quoted value too.
fn escaped(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

impl HtmlJob {
    /// The files it makes.
    pub fn files(&self) -> Vec<PathBuf> {
        let names = (0..self.pages.len()).flat_map(|at| [picture_file(at), page_file(at)]);
        names.map(|name| self.folder.join(name)).collect()
    }

    /// Make the files, with the pictures from `images`. None is written before all are ready.
    pub fn run(
        &self,
        gpu: &mut Gpu,
        images: &Images,
        progress: &Progress,
    ) -> Result<(), PublishError> {
        let mut pictures = Vec::new();
        for (at, one) in self.pages.iter().enumerate() {
            let part = progress.part(at, self.pages.len());
            pictures.push(page_jpeg(gpu, &one.page, images, one.size, self.quality, part)?);
        }
        for (at, picture) in pictures.iter().enumerate() {
            write_file(&self.folder.join(picture_file(at)), picture)?;
        }
        // After the pictures they show.
        for at in 0..self.pages.len() {
            write_file(&self.folder.join(page_file(at)), self.html(at).as_bytes())?;
        }
        Ok(())
    }

    /// The web page of page number `index`.
    fn html(&self, index: usize) -> String {
        let one = &self.pages[index];
        let (title, name) = (escaped(&self.title), escaped(&one.name));
        let (picture, (width, height)) = (picture_file(index), one.size);
        let links = self.links(index);
        format!(
            "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n\
             <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
             <title>{title} - {name}</title>\n<style>\n{STYLE}\n</style>\n</head>\n<body>\n\
             <h1>{title}</h1>\n{links}\
             <img src=\"{picture}\" width=\"{width}\" height=\"{height}\" alt=\"{name}\">\n\
             </body>\n</html>\n"
        )
    }

    /// The links to the other pages; nothing when there are none.
    fn links(&self, index: usize) -> String {
        let count = self.pages.len();
        if count < 2 {
            return String::new();
        }
        let mut out = "<nav>\n".to_string();
        let mut link = |to: usize, text: &str| {
            let _ = writeln!(out, "<a href=\"{}\">{text}</a>", page_file(to));
        };
        if index > 0 {
            link(index - 1, "Previous");
        }
        if index + 1 < count {
            link(index + 1, "Next");
        }
        out.push_str("<br>\n");
        for (at, one) in self.pages.iter().enumerate() {
            let name = escaped(&one.name);
            let _ = if at == index {
                writeln!(out, "<b>{name}</b>")
            } else {
                writeln!(out, "<a href=\"{}\">{name}</a>", page_file(at))
            };
        }
        out.push_str("</nav>\n");
        out
    }
}
