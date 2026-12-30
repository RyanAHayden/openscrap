//! Which topic of the help each window is about, by its title in docs/help.md.

use crate::app::page_dialogs::PageDialog;
use crate::app::publish_images::{PublishDialog, PublishedAs};
use crate::app::save::Dialog;

/// The topic of the box that is open over the app.
pub(super) fn of(dialog: &Dialog) -> &'static str {
    match dialog {
        Dialog::Welcome | Dialog::Quit => "Getting started",
        Dialog::Changes | Dialog::Name(_) | Dialog::Overwrite(_) => "Saving your scrapbook",
        Dialog::Open(_) | Dialog::Opening(_) | Dialog::Delete(_) => "Opening a scrapbook",
        Dialog::New(_) | Dialog::Replace(_) | Dialog::DeleteTheme(_) => "New scrapbook",
        Dialog::Template(_) => "Templates",
        Dialog::Page(page) => of_page(page),
        Dialog::Pictures(picker) => picker.help_topic(),
        Dialog::Properties(properties) => properties.help_topic(),
        Dialog::Text(properties) => properties.help_topic(),
        Dialog::AdjustToFit(_) => "Adjust to Fit",
        Dialog::ImageEffects(_) | Dialog::Effect(_) => "Image Effects",
        Dialog::RedEye(_) => "Red Eye Removal",
        Dialog::Eraser(_) => "Eraser",
        Dialog::RemoveBackground(_) => "Remove Background",
        Dialog::Dropped(_) => "Drag and Drop Assistant",
        Dialog::Preferences(_) => "Preferences",
        Dialog::Publish(publish) => of_publish(publish),
        // What it came from; one that came from nowhere is about the app.
        Dialog::Notice(_, back) => back.as_deref().map_or("Getting started", of),
    }
}

fn of_page(page: &PageDialog) -> &'static str {
    match page {
        PageDialog::Settings(_) | PageDialog::Fit(_) => "Page Settings",
        PageDialog::Tell(.., back) => back.as_deref().map_or("Pages", of_page),
        _ => "Pages",
    }
}

fn of_publish(publish: &PublishDialog) -> &'static str {
    const IMAGES: &str = "Pictures of your pages";
    const PDF_HTML: &str = "A PDF or web pages of your scrapbook";
    match publish {
        PublishDialog::Published(PublishedAs::Images, ..) => IMAGES,
        PublishDialog::Published(..) | PublishDialog::PdfHtml(..) => PDF_HTML,
        PublishDialog::Print(_) | PublishDialog::Printed(_) => "Printing",
        _ => IMAGES,
    }
}
