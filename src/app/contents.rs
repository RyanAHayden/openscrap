//! What the window shows: the menu bar, the toolbars, the page editor, the status bar and what is
//! open over them.

use super::{
    App, autosave, colours, commands, context_menus, customize, drop, help, menus,
    picture_properties, rulers, save, status_bar, toolbars,
};

impl App {
    /// Draw the window's contents into this UI, and run what is picked, pressed and dragged.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.ctx().options_mut(|options| {
            // Ctrl+0 is Fit All, not egui's own zoom of the whole window.
            options.zoom_with_keyboard = false;
            // One notch of the wheel scrolls as far as in the original.
            options.input_options.line_scroll_speed = 72.0;
        });
        // The original has one look, a light one. The dark one is an extra.
        colours::use_in(ui, colours::is_dark(self));
        let back = colours::of(ui.ctx()).window;
        ui.painter().rect_filled(ui.max_rect(), egui::CornerRadius::ZERO, back);
        help::hold_keys(self, ui.ctx());
        save::watch_close(self, ui.ctx());
        drop::take(self, ui.ctx());
        let held = save::hold_keys(self, ui.ctx());
        customize::hold_keys(self, ui.ctx());
        crate::editor::keep_tab(ui.ctx());
        customize::use_shortcuts(self, ui.ctx());
        commands::run_app_shortcuts(self, ui.ctx());
        let picked = ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let menu = menus::bar(self, ui);
            menu.or(toolbars::show(self, ui))
        });
        if let Some(command) = picked.inner {
            command.run(self);
            // What is drawn already may look different now.
            ui.ctx().request_repaint();
        }
        self.editor.fit_all_at_first();
        self.editor.ruler_room = if self.rulers { rulers::WIDTH } else { 0.0 };
        let mut room = ui.available_rect_before_wrap();
        let mut foot = None;
        if self.status_bar {
            let (above, bar) = room.split_top_bottom_at_y(room.bottom() - status_bar::HEIGHT);
            room = above;
            foot = Some(bar);
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(room), |ui| {
            self.editor.ui(ui);
            if self.rulers {
                rulers::draw(&self.editor, ui);
            }
        });
        context_menus::show(self, ui.ctx());
        if let Some(why) = self.editor.take_paste_failure() {
            self.save.notice(&format!("The objects could not be pasted.\n{why}"), None);
            ui.ctx().request_repaint();
        }
        if let Some(id) = self.editor.take_double_clicked() {
            picture_properties::double_clicked(self, id);
            ui.ctx().request_repaint();
        }
        if let Some(command) = foot.and_then(|bar| status_bar::show(self, ui, bar)) {
            command.run(self);
            ui.ctx().request_repaint();
        }
        help::show(self, ui.ctx());
        customize::show(self, ui.ctx());
        save::show(self, ui.ctx(), held);
        autosave::watch(self, ui.ctx());
        customize::keep(self);
    }
}
