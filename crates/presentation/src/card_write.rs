//! `CardWrite` - a card-backed contract property write a
//! [`WindowPresentationBackend`](crate::WindowPresentationBackend)
//! mirror reports.

use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::ExclusiveZone;
use smearor_commons_layer::SmearorLayer;

/// One applied `Presentation1` write on a property an app's own
/// controls card typically also exposes. The mirror closure
/// [`WindowPresentationBackend::with_card_mirror`](crate::WindowPresentationBackend::with_card_mirror)
/// receives these so the app can fold contract writes into its own
/// pick cells and persist them - a `Properties.Set` then lands in
/// the settings exactly like an in-app pick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardWrite {
    /// `set_layer` applied.
    Layer(SmearorLayer),
    /// `set_exclusive_zone` applied.
    ExclusiveZone(ExclusiveZone),
    /// `set_mode` applied.
    Mode(DisplayMode),
}
