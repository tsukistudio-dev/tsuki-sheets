//! Interface mirroring for a right-to-left interface language.
//!
//! egui turns its own widgets around (menus, popups, combo boxes, checkboxes, scroll bars, resize
//! grips) when `Style::right_to_left` is set, which `SheetApp::logic` does for an Arabic interface.
//! The app's own bars lay their rows out by hand, so they ask this module which way a row runs.

use egui::{Align, Layout, Ui};

/// Whether this interface is mirrored.
pub(crate) fn is_rtl(ui: &Ui) -> bool {
    ui.style().right_to_left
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
