//! The `IO_SMEAROR_PRESENTATION_*` environment variable names.
//!
//! One canonical name per writable `io.smearor.Presentation1`
//! property: the producer side (process manager, launchers) writes
//! them before `exec`, the consumer side
//! (`smearor-presentation-dbus`'s `EnvironmentOverrides`) reads them
//! at startup. Sharing the literals prevents drift between the two
//! repos.

/// `Mode` (s) - `windowed`/`fullscreen`/`layer`, case-insensitive.
pub const IO_SMEAROR_PRESENTATION_MODE: &str = "IO_SMEAROR_PRESENTATION_MODE";

/// `Layer` (s) - `background`/`bottom`/`top`/`overlay`, case-insensitive.
pub const IO_SMEAROR_PRESENTATION_LAYER: &str = "IO_SMEAROR_PRESENTATION_LAYER";

/// `ExclusiveZone` (i) - pixels; `-1` = dont-care,
/// [`crate::property::EXCLUSIVE_ZONE_AUTO`] = compositor-driven auto.
pub const IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE: &str = "IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE";
