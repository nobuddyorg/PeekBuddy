//! The rule editor of the settings screen (#81).
//!
//! The numbers are text, so a wrong value can be typed and refused with the
//! key it belongs to (`rule[2].threshold`). The screen checks numbers before
//! it asks the engine; everything else (globs, the program path) is the
//! engine's validator's to refuse, with the same words as for a hand-edited
//! file. The watches are offered by their paths and the kinds as chips, so
//! neither a watch id nor a kind name has to be typed (#640).

use peekbuddy_core::event::Kind;
use peekbuddy_core::rules::{Command, Rule};

/// The kinds a rule can match, in the order of the chips: the live changes
/// of a file (`rules::is_path_kind` without the reconcile kinds, #626).
const RULE_KINDS: [Kind; 9] = [
    Kind::Created,
    Kind::Modified,
    Kind::Deleted,
    Kind::RenamedFrom,
    Kind::RenamedTo,
    Kind::AttributesChanged,
    Kind::SecurityChanged,
    Kind::StreamChanged,
    Kind::LinkChanged,
];

/// What a command asks the user to accept.
pub const COMMAND_WARNING: &str = "File names are chosen by whoever creates the files. They are \
     passed to the program as single arguments and never through a shell, but the program \
     decides what to do with them. Only start programs you trust with the names in your folders.";

/// A command, as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CommandForm {
    program: String,
    /// One argument per line, after the program.
    args: String,
    timeout: String,
    confirmed: bool,
}

impl Default for CommandForm {
    fn default() -> Self {
        Self {
            program: String::new(),
            args: String::new(),
            timeout: Command::default().timeout_s.to_string(),
            confirmed: false,
        }
    }
}

/// A rule, as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RuleForm {
    name: String,
    enabled: bool,
    /// The ids of the watches ticked; none means every watch.
    watches: Vec<String>,
    glob: String,
    /// The export names of the kinds picked; none means every kind.
    kinds: Vec<String>,
    threshold: String,
    window: String,
    cooldown: String,
    toast: bool,
    command: Option<CommandForm>,
}

fn whole(text: &str) -> Option<u32> {
    text.trim().parse().ok()
}

impl RuleForm {
    /// A new rule with the defaults of the file.
    pub(super) fn blank() -> Self {
        Self::from_rule(&Rule {
            name: String::from("New rule"),
            ..Rule::default()
        })
    }

    pub(super) fn from_rule(rule: &Rule) -> Self {
        Self {
            name: rule.name.clone(),
            enabled: rule.enabled,
            watches: rule.watches.clone(),
            glob: rule.glob.clone(),
            kinds: rule.kinds.clone(),
            threshold: rule.threshold.to_string(),
            window: rule.window_s.to_string(),
            cooldown: rule.cooldown_s.to_string(),
            toast: rule.toast,
            command: rule.command.as_ref().map(|command| CommandForm {
                program: command.argv.first().cloned().unwrap_or_default(),
                args: command.argv.get(1..).unwrap_or_default().join("\n"),
                timeout: command.timeout_s.to_string(),
                confirmed: command.confirmed,
            }),
        }
    }

    /// The rule, or the keys of the numbers that are not whole numbers.
    pub(super) fn to_rule(&self) -> Result<Rule, Vec<&'static str>> {
        let threshold = whole(&self.threshold);
        let window = whole(&self.window);
        let cooldown = whole(&self.cooldown);
        let timeout = self
            .command
            .as_ref()
            .map_or(Some(Command::default().timeout_s), |c| whole(&c.timeout));
        let mut bad = Vec::new();
        for (key, ok) in [
            ("threshold", threshold.is_some()),
            ("window_s", window.is_some()),
            ("cooldown_s", cooldown.is_some()),
            ("command.timeout_s", timeout.is_some()),
        ] {
            if !ok {
                bad.push(key);
            }
        }
        let (Some(threshold), Some(window_s), Some(cooldown_s), Some(timeout_s)) =
            (threshold, window, cooldown, timeout)
        else {
            return Err(bad);
        };
        Ok(Rule {
            name: self.name.trim().to_owned(),
            enabled: self.enabled,
            watches: self.watches.clone(),
            glob: self.glob.trim().to_owned(),
            kinds: self.kinds.clone(),
            threshold,
            window_s,
            cooldown_s,
            toast: self.toast,
            command: self.command.as_ref().map(|command| {
                let mut argv = vec![command.program.trim().to_owned()];
                argv.extend(
                    command
                        .args
                        .lines()
                        .map(str::trim_end)
                        .filter(|line| !line.is_empty())
                        .map(str::to_owned),
                );
                Command {
                    argv,
                    timeout_s,
                    confirmed: command.confirmed,
                }
            }),
        })
    }
}

fn text(ui: &mut egui::Ui, number: usize, label: &str, value: &mut String, width: f32) {
    ui.horizontal(|ui| {
        let name = ui.label(format!("Rule {number}: {label}"));
        ui.add(egui::TextEdit::singleline(value).desired_width(width))
            .labelled_by(name.id);
    });
}

/// The watches of a rule as boxes by path; ids of watches that are gone stay
/// in the rule and are named, so the engine's refusal can be read.
fn watch_boxes(
    ui: &mut egui::Ui,
    number: usize,
    form: &mut RuleForm,
    watches: &[(String, String)],
) {
    ui.label(format!("Rule {number}: watches (none ticked: every watch)"));
    let mut picked = form.watches.clone();
    for (id, path) in watches {
        let mut on = picked.contains(id);
        let label = format!(
            "Rule {number}: {}",
            path.strip_prefix(r"\\?\").unwrap_or(path)
        );
        if ui.checkbox(&mut on, label).changed() {
            if on {
                picked.push(id.clone());
            } else {
                picked.retain(|have| have != id);
            }
        }
    }
    // The order of the watches, the unknown ids after them.
    let known = |id: &String| watches.iter().position(|(have, _)| have == id);
    picked.sort_by_key(|id| known(id).unwrap_or(usize::MAX));
    for id in picked.iter().filter(|id| known(id).is_none()) {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            format!("Rule {number}: watch id {id} (no such watch)"),
        );
    }
    form.watches = picked;
}

/// The kinds of a rule as chips.
fn kind_chips(ui: &mut egui::Ui, number: usize, form: &mut RuleForm) {
    ui.label(format!("Rule {number}: kinds (none picked: every kind)"));
    ui.horizontal_wrapped(|ui| {
        for kind in RULE_KINDS {
            let name = kind.name();
            let on = form.kinds.iter().any(|have| have == name);
            let chip = ui.selectable_label(on, name);
            chip.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::CheckBox,
                    true,
                    on,
                    format!("Rule {number}: kind {name}"),
                )
            });
            if chip.clicked() {
                if on {
                    form.kinds.retain(|have| have != name);
                } else {
                    form.kinds.push(name.to_owned());
                }
            }
        }
    });
    // In the order of the chips, any other name the file had after them.
    let rank = |name: &String| RULE_KINDS.iter().position(|kind| kind.name() == name);
    form.kinds
        .sort_by_key(|name| rank(name).unwrap_or(usize::MAX));
}

/// Draws one rule, its watches offered from `watches` (id, path). Returns
/// whether the user asked to remove it.
pub(super) fn show_rule(
    ui: &mut egui::Ui,
    index: usize,
    form: &mut RuleForm,
    watches: &[(String, String)],
    problems: &[&str],
) -> bool {
    let number = index + 1;
    let mut remove = false;
    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut form.enabled, format!("Rule {number}: enabled"));
            if ui.button(format!("Remove rule {number}")).clicked() {
                remove = true;
            }
        });
        text(ui, number, "name", &mut form.name, 220.0);
        watch_boxes(ui, number, form, watches);
        text(
            ui,
            number,
            "path pattern (empty: every path)",
            &mut form.glob,
            200.0,
        );
        kind_chips(ui, number, form);
        ui.horizontal(|ui| {
            text(ui, number, "matches needed", &mut form.threshold, 50.0);
            text(ui, number, "within (s)", &mut form.window, 50.0);
            text(ui, number, "quiet for (s)", &mut form.cooldown, 60.0);
        });
        ui.checkbox(&mut form.toast, format!("Rule {number}: tell me"));
        let mut runs = form.command.is_some();
        if ui
            .checkbox(&mut runs, format!("Rule {number}: start a program"))
            .changed()
        {
            form.command = runs.then(CommandForm::default);
        }
        if let Some(command) = &mut form.command {
            ui.colored_label(ui.visuals().warn_fg_color, COMMAND_WARNING);
            text(
                ui,
                number,
                "program (full path)",
                &mut command.program,
                300.0,
            );
            ui.horizontal(|ui| {
                let name = ui.label(format!(
                    "Rule {number}: arguments, one per line (%path%, %kind%, %root%, %ts%)"
                ));
                ui.add(egui::TextEdit::multiline(&mut command.args).desired_rows(2))
                    .labelled_by(name.id);
            });
            text(ui, number, "stop it after (s)", &mut command.timeout, 60.0);
            ui.checkbox(
                &mut command.confirmed,
                format!("Rule {number}: I accept the risk above"),
            );
        }
        for problem in problems {
            ui.colored_label(ui.visuals().error_fg_color, *problem);
        }
    });
    remove
}
