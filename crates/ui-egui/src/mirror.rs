//! Interface mirroring for a right-to-left interface language.
//!
//! egui turns its own widgets around (menus, popups, combo boxes, checkboxes, scroll bars, resize
//! grips) when `Style::right_to_left` is set, which `SheetApp::logic` does for an Arabic interface.
//! The app's own bars lay their rows out by hand, so they ask this module which way a row runs.

use egui::{Align, Layout, Ui};

/// Whether this interface is mirrored.
///
/// The frame's language decides. `Style::right_to_left` alone was not enough: on a real Windows
/// desktop with the Arabic interface the ribbon and the title bar came out mirrored while the sheet
/// tab strip, the formula bar's name box and the status bar's ends did not, because the flag set by
/// `SheetApp::logic` does not reach every bar in the frame they draw in. A frame that sets no
/// language (a test harness drawing one bar) still follows the flag.
pub(crate) fn is_rtl(ui: &Ui) -> bool {
    match crate::i18n::current_opt(ui.ctx()) {
        Some(language) => language.is_rtl(),
        None => ui.style().right_to_left,
    }
}

/// The layout a row of controls is added in: left to right, or right to left when mirrored, so the
/// first control added sits at the right edge of the bar.
pub(crate) fn row(ui: &Ui, align: Align) -> Layout {
    if is_rtl(ui) { Layout::right_to_left(align) } else { Layout::left_to_right(align) }
}

/// The layout of what sits at the far end of a bar: the other side of [`row`], so a cluster egui
/// keeps on the right in a left-to-right interface stays on the left when mirrored.
pub(crate) fn far_end(ui: &Ui, align: Align) -> Layout {
    if is_rtl(ui) { Layout::left_to_right(align) } else { Layout::right_to_left(align) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{self, Language};

    /// Whether a bar drawn in one frame comes out mirrored.
    fn mirrored_in_frame(language: Option<Language>, style_flag: bool) -> bool {
        let ctx = egui::Context::default();
        let mut mirrored = false;
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            if let Some(language) = language {
                i18n::set_current(ctx, language);
            }
            if ctx.global_style().right_to_left != style_flag {
                ctx.all_styles_mut(|s| s.right_to_left = style_flag);
            }
            egui::CentralPanel::default().show(ctx, |ui| mirrored = is_rtl(ui));
        });
        mirrored
    }

    #[test]
    fn the_frame_language_decides_and_the_style_flag_is_only_the_fallback() {
        assert!(mirrored_in_frame(Some(Language::Ar), false), "an Arabic frame is mirrored even where the style flag has not reached");
        assert!(!mirrored_in_frame(Some(Language::En), true), "an English frame is not mirrored, whatever the flag still says");
        assert!(mirrored_in_frame(None, true), "a frame that sets no language follows the style flag");
        assert!(!mirrored_in_frame(None, false));
    }
}
