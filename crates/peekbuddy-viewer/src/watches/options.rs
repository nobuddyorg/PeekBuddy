//! The options of one watch (#651): with its subfolders or not, and what is
//! hidden in views for this watch only.

use std::collections::BTreeSet;

use peekbuddy_core::ipc::WatchInfo;
use peekbuddy_core::settings::edit::WatchOptions;

use super::display_path;
use crate::settings_ui::{PRESET_NOTE, PresetChoice, preset_choices};

/// The options of a watch while the user edits them.
#[derive(Debug)]
pub(super) struct OptionsForm {
    /// The watch.
    pub(super) id: String,
    path: String,
    recursive: bool,
    presets: BTreeSet<String>,
    /// The globs, one per line.
    globs: String,
    choices: Vec<PresetChoice>,
    /// What was wrong at the last Save.
    problems: Vec<String>,
}

/// What the user did with the form.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Answer {
    /// Nothing yet.
    Open,
    /// Left it.
    Cancel,
    /// Wants these.
    Save(WatchOptions),
}

impl OptionsForm {
    /// The form with the options `watch` has.
    pub(super) fn of(watch: &WatchInfo) -> Self {
        Self {
            id: watch.id.clone(),
            path: display_path(&watch.path),
            recursive: watch.options.recursive,
            presets: watch.options.presets.iter().cloned().collect(),
            globs: watch.options.exclude_globs.join("\n"),
            choices: preset_choices(),
            problems: Vec::new(),
        }
    }

    fn options(&self) -> WatchOptions {
        WatchOptions {
            recursive: self.recursive,
            exclude_globs: self
                .globs
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_owned)
                .collect(),
            presets: self.presets.iter().cloned().collect(),
        }
    }

    /// Draws the form; a problem keeps it open with what was typed.
    pub(super) fn show(&mut self, ui: &egui::Ui) -> Answer {
        let mut answer = Answer::Open;
        egui::Window::new("Options of this watch")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ui.ctx(), |ui| {
                ui.set_max_width(460.0);
                ui.label(&self.path);
                ui.checkbox(&mut self.recursive, "Include the subfolders");
                ui.add_space(6.0);
                ui.label("Rows of this watch to hide in the log (they are still recorded):");
                for choice in &self.choices {
                    let mut on = self.presets.contains(&choice.id);
                    if ui
                        .checkbox(&mut on, format!("{} - {PRESET_NOTE}", choice.title))
                        .changed()
                    {
                        if on {
                            self.presets.insert(choice.id.clone());
                        } else {
                            self.presets.remove(&choice.id);
                        }
                    }
                }
                let label = ui.label("Globs to hide, one per line");
                ui.add(
                    egui::TextEdit::multiline(&mut self.globs)
                        .id(egui::Id::unique("watch-globs"))
                        .hint_text("*.tmp")
                        .desired_rows(3)
                        .desired_width(f32::INFINITY),
                )
                .labelled_by(label.id);
                for problem in &self.problems {
                    ui.colored_label(ui.visuals().error_fg_color, problem);
                }
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        let options = self.options();
                        self.problems = options.problems();
                        if self.problems.is_empty() {
                            answer = Answer::Save(options);
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        answer = Answer::Cancel;
                    }
                });
            });
        if answer == Answer::Open && ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            return Answer::Cancel;
        }
        answer
    }
}
