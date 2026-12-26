//! The Help menu: its commands and what they do.
//!
//! Where the original's items name the original itself (its help, its About box), ours name
//! openscrap. The User's Guide keeps its name: it is the original's own book.

use egui::{Key, Modifiers};

use super::commands::{Command, Entry};
use super::icons;

pub static HELP: Command = Command::new("openscrap Help", "Open the Help file")
    .key(Modifiers::NONE, Key::F1)
    .icon(icons::help);
pub static USERS_GUIDE: Command =
    Command::new("Scrapbook MAX! User's Guide", "Open the User's Guide").icon(icons::users_guide);
pub static ORDERING: Command =
    Command::new("Ordering Information", "Find out how to order this product")
        .icon(icons::ordering);
pub static BUY_ONLINE: Command =
    Command::new("Buy Online", "Order on the Web now").icon(icons::buy_online);
pub static HOME_PAGE: Command =
    Command::new("Home Page", "Visit our web site using your system's default web browser")
        .icon(icons::home_page);
pub static COMMUNITY: Command =
    Command::new("Online Community", "Visit our web based community").icon(icons::community);
pub static CHECK_UPDATE: Command =
    Command::new("Check for Update...", "Check the Internet for a newer version of this product")
        .icon(icons::check_update);
pub static ABOUT: Command =
    Command::new("About openscrap", "Display program information, version number and copyright")
        .key(Modifiers::NONE, Key::F12)
        .icon(icons::about);

/// The Help menu.
pub static MENU: &[Entry] = &[
    Entry::Command(&HELP),
    Entry::Command(&USERS_GUIDE),
    Entry::Line,
    Entry::Command(&ORDERING),
    Entry::Command(&BUY_ONLINE),
    Entry::Line,
    Entry::Command(&HOME_PAGE),
    Entry::Command(&COMMUNITY),
    Entry::Command(&CHECK_UPDATE),
    Entry::Line,
    Entry::Command(&ABOUT),
];
