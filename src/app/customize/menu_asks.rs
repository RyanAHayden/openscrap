//! What is asked about the menus: a name for one, and whether to delete one or put the menu bar
//! back. It is asked over the Customize window, and over the app for View > Reset Menu.

use super::save::{self, Sign};
use crate::app::App;
use crate::app::menus::layout::Menus;

#[derive(Debug, Clone)]
pub(in crate::app) enum MenuAsk {
    /// The name of a new menu, to be put in this list at this place.
    New(String, usize, String),
    /// Another name for the menu that has the first.
    Rename(String, String),
    Delete(String),
    Reset,
    /// Say what is wrong with the name, then ask again.
    Wrong(String, Box<MenuAsk>),
}

/// Ask this.
pub(in crate::app) fn ask(app: &mut App, ask: MenuAsk) {
    app.customize.menu_ask = Some((ask, true));
}

/// Show what is asked about the menus, if anything, and do what is answered.
pub(super) fn show(app: &mut App, ctx: &egui::Context) {
    let Some((asked, fresh)) = app.customize.menu_ask.take() else { return };
    let sure = |title: &str, text: &str| {
        save::message(ctx, title, Sign::Question, text, &["Yes", "No"], fresh)
    };
    let menus = &mut app.customize.menus;
    let next = match asked {
        MenuAsk::New(list, at, mut name) => {
            match save::line(ctx, "New Menu", "Menu name:", &mut name, fresh) {
                None => Some((MenuAsk::New(list, at, name), false)),
                Some(0) => match menus.wrong_name(&name, None) {
                    Some(why) => {
                        Some((MenuAsk::Wrong(why, Box::new(MenuAsk::New(list, at, name))), true))
                    }
                    None => {
                        menus.make(&list, at, &name);
                        None
                    }
                },
                Some(_) => None,
            }
        }
        MenuAsk::Rename(old, mut name) => {
            match save::line(ctx, "Rename Menu", "Menu name:", &mut name, fresh) {
                None => Some((MenuAsk::Rename(old, name), false)),
                Some(0) => match menus.wrong_name(&name, Some(&old)) {
                    Some(why) => {
                        Some((MenuAsk::Wrong(why, Box::new(MenuAsk::Rename(old, name))), true))
                    }
                    None => {
                        menus.rename(&old, &name);
                        None
                    }
                },
                Some(_) => None,
            }
        }
        MenuAsk::Delete(name) => {
            let text = format!("Are you sure you want to delete the menu \"{name}\"?");
            match sure("Confirm Delete", &text) {
                None => Some((MenuAsk::Delete(name), false)),
                Some(0) => {
                    menus.delete(&name);
                    None
                }
                Some(_) => None,
            }
        }
        MenuAsk::Reset => {
            let text = "Are you sure you want to put the menu bar and all menus back as they were \
                        at first? Menus of your own are deleted.";
            match sure("Reset Menu", text) {
                None => Some((MenuAsk::Reset, false)),
                Some(0) => {
                    *menus = Menus::default();
                    None
                }
                Some(_) => None,
            }
        }
        MenuAsk::Wrong(why, back) => {
            match save::message(ctx, "Menu Name", Sign::Warning, &why, &["OK"], fresh) {
                None => Some((MenuAsk::Wrong(why, back), false)),
                Some(_) => Some((*back, true)),
            }
        }
    };
    if next.as_ref().is_none_or(|(_, fresh)| *fresh) {
        ctx.request_repaint();
    }
    app.customize.menu_ask = next;
}
