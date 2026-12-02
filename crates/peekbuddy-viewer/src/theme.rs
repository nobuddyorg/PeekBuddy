//! Light and dark (#65).
//!
//! The viewer follows the system theme (`ThemePreference::System`) unless
//! `settings.toml` says otherwise (`[general] theme`, edited in #70). egui
//! resolves "system" itself and switches live when Windows does; the title
//! bar follows through the app module.

use egui::Color32;
use peekbuddy_core::settings::Theme;

/// The egui preference for the theme in the settings.
#[must_use]
pub const fn preference(theme: Theme) -> egui::ThemePreference {
    match theme {
        Theme::System => egui::ThemePreference::System,
        Theme::Light => egui::ThemePreference::Light,
        Theme::Dark => egui::ThemePreference::Dark,
    }
}

/// Installs the visuals of both themes; egui picks the one in use.
pub fn install(ctx: &egui::Context) {
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        ctx.set_visuals_of(theme, visuals(theme));
    }
}

/// egui's visuals with every kind of text at 4.5:1 or more on its background
/// (WCAG AA, #637): hints and weak text, warnings and errors. The stock
/// colours fall to 2.8:1 in places.
#[must_use]
pub fn visuals(theme: egui::Theme) -> egui::Visuals {
    match theme {
        egui::Theme::Dark => {
            let mut visuals = egui::Visuals::dark();
            visuals.weak_text_color = Some(Color32::from_gray(150));
            visuals.error_fg_color = Color32::from_rgb(255, 92, 92);
            visuals
        }
        egui::Theme::Light => {
            let mut visuals = egui::Visuals::light();
            visuals.weak_text_color = Some(Color32::from_gray(106));
            visuals.warn_fg_color = Color32::from_rgb(161, 64, 0);
            visuals.error_fg_color = Color32::from_rgb(192, 0, 0);
            visuals
        }
    }
}

/// The text colour of a selected row, drawn on `selection.bg_fill`.
#[must_use]
pub const fn selected_text(visuals: &egui::Visuals) -> Color32 {
    visuals.selection.stroke.color
}

/// Gives a toggle that is on a second signal besides its fill (#637): a
/// frame in the strong text colour, which shows in greyscale too.
pub fn mark_on(ui: &egui::Ui, response: &egui::Response, on: bool) {
    if on {
        ui.painter().rect_stroke(
            response.rect,
            2.0,
            egui::Stroke::new(1.5, ui.visuals().strong_text_color()),
            egui::StrokeKind::Inside,
        );
    }
}

#[cfg(test)]
mod tests {
    use peekbuddy_core::settings::Theme;

    use super::{preference, selected_text, visuals};
    use crate::brand::contrast;

    /// #637: every kind of text keeps 4.5:1 on what it is drawn on.
    #[test]
    fn text_keeps_four_and_a_half_to_one_in_both_themes() {
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            let v = visuals(theme);
            let pairs = [
                ("selected row", selected_text(&v), v.selection.bg_fill),
                ("warning", v.warn_fg_color, v.panel_fill),
                ("error", v.error_fg_color, v.panel_fill),
                ("weak text", v.weak_text_color(), v.panel_fill),
                ("hint in a field", v.weak_text_color(), v.extreme_bg_color),
                ("text", v.text_color(), v.panel_fill),
            ];
            for (what, text, background) in pairs {
                let ratio = contrast(text, background);
                assert!(ratio >= 4.5, "{theme:?} {what}: {ratio:.2}");
            }
        }
    }

    #[test]
    fn each_setting_maps_to_its_own_preference() {
        assert_eq!(preference(Theme::System), egui::ThemePreference::System);
        assert_eq!(preference(Theme::Light), egui::ThemePreference::Light);
        assert_eq!(preference(Theme::Dark), egui::ThemePreference::Dark);
    }
}
