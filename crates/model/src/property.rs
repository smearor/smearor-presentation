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

/// `Anchors` (as, readwrite) - the edges the layer surface docks to:
/// a subset of [`smearor_commons_layer::AnchorEdge::ALL`]; the empty
/// set leaves the surface free-floating.
pub const ANCHORS: DBusPropertyName<'static> = DBusPropertyName::new("Anchors");

/// `Margins` (a{si}, readwrite) - per-edge pixel offsets keyed by
/// [`smearor_commons_layer::AnchorEdge`] wire name; edges absent from
/// the map keep a `0` margin.
pub const MARGINS: DBusPropertyName<'static> = DBusPropertyName::new("Margins");

/// `KeyboardInteractivity` (s, readwrite) - the desired
/// [`smearor_commons_layer::KeyboardInteractivity`] wire name:
/// `none`, `exclusive` or `on-demand`.
pub const KEYBOARD_INTERACTIVITY: DBusPropertyName<'static> = DBusPropertyName::new("KeyboardInteractivity");

/// `OnAllWorkspaces` (b, readwrite) - the desired all-workspaces
/// pick: inherent on layer surfaces (the protocol binds surfaces to
/// outputs, not workspaces), a desired-pick mirror on toplevels.
pub const ON_ALL_WORKSPACES: DBusPropertyName<'static> = DBusPropertyName::new("OnAllWorkspaces");

/// `ExclusiveZone` sentinel asking for the compositor's automatic
/// exclusive zone (the window-size reservation layer-shell enables
/// with `auto_exclusive_zone_enable`).
pub const EXCLUSIVE_ZONE_AUTO: ExclusiveZone = ExclusiveZone::Auto;

/// `SupportedProperties` (as, read) - the property names the backend
/// declares. Read-only meta-information: no
/// `IO_SMEAROR_PRESENTATION_*` variable exists.
pub const SUPPORTED_PROPERTIES: DBusPropertyName<'static> = DBusPropertyName::new("SupportedProperties");

/// `SupportedModes` (as, read) - the [`smearor_commons_layer::DisplayMode`]
/// wire names the backend's `Mode` accepts.
pub const SUPPORTED_MODES: DBusPropertyName<'static> = DBusPropertyName::new("SupportedModes");

/// `SupportedLayers` (as, read) - the
/// [`smearor_commons_layer::SmearorLayer`] wire names the backend's
/// `Layer` accepts.
pub const SUPPORTED_LAYERS: DBusPropertyName<'static> = DBusPropertyName::new("SupportedLayers");
