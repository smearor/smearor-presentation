//! The `io.smearor.Presentation1` D-Bus property names.
//!
//! One constant per declared property; the service, the typed
//! [`crate::PresentationProperty`] and the interface XML share these
//! literals so the wire names cannot drift.

use smearor_commons_contract::DBusPropertyName;

use smearor_commons_layer::ExclusiveZone;

/// `Mode` (s, readwrite) - the desired [`smearor_commons_layer::DisplayMode`]
/// wire name: `windowed`, `fullscreen` or `layer`.
pub const MODE: DBusPropertyName<'static> = DBusPropertyName::new("Mode");

/// `Layer` (s, readwrite) - the desired [`smearor_commons_layer::SmearorLayer`]
/// wire name: `background`, `bottom`, `top` or `overlay`.
pub const LAYER: DBusPropertyName<'static> = DBusPropertyName::new("Layer");

/// `ExclusiveZone` (i, readwrite) - pixels the layer surface reserves
/// along its edges: `0` yields to other surfaces' zones, `-1` keeps
/// the full output (dont-care), [`EXCLUSIVE_ZONE_AUTO`] asks the
/// compositor for an automatic zone, `>0` reserves that many pixels.
pub const EXCLUSIVE_ZONE: DBusPropertyName<'static> = DBusPropertyName::new("ExclusiveZone");

/// `IsLayer` (b, read) - whether the live surface actually is a
/// layer-shell surface - the desired `Mode` may ask for `layer` while
/// the surface still runs windowed (the pick applies at the next
/// launch).
pub const IS_LAYER: DBusPropertyName<'static> = DBusPropertyName::new("IsLayer");

/// `Namespace` (s, read) - the layer-shell namespace the surface was
/// created with; empty on toplevel surfaces.
pub const NAMESPACE: DBusPropertyName<'static> = DBusPropertyName::new("Namespace");

/// `ExclusiveZone` sentinel asking for the compositor's automatic
/// exclusive zone (the window-size reservation layer-shell enables
/// with `auto_exclusive_zone_enable`).
pub const EXCLUSIVE_ZONE_AUTO: ExclusiveZone = ExclusiveZone::Auto;
