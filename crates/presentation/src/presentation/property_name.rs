//! The GObject property names of `SmearorPresentation` - kebab-case,
//! shared by the pspec registration and the D-Bus forwarding layer.

use smearor_commons_contract::PspecName;

/// `mode` - desired surface mode, a `DisplayMode` wire name.
pub const MODE: PspecName<'static> = PspecName::new("mode");
/// `layer` - desired layer-shell level, a `SmearorLayer` wire name.
pub const LAYER: PspecName<'static> = PspecName::new("layer");
/// `exclusive-zone` - desired exclusive zone in pixels.
pub const EXCLUSIVE_ZONE: PspecName<'static> = PspecName::new("exclusive-zone");
/// `is-layer` - whether the bound window is a layer-shell surface.
pub const IS_LAYER: PspecName<'static> = PspecName::new("is-layer");
/// `namespace` - the surface's layer-shell namespace.
pub const NAMESPACE: PspecName<'static> = PspecName::new("namespace");
/// `anchors` - the edges the layer surface docks to, an `Anchors`
/// wire string (`top;bottom;left;right`).
pub const ANCHORS: PspecName<'static> = PspecName::new("anchors");
/// `margins` - per-edge pixel offsets, a `Margins` wire string
/// (`top=12;left=0`).
pub const MARGINS: PspecName<'static> = PspecName::new("margins");
/// `keyboard-interactivity` - the layer-shell keyboard mode, a
/// `KeyboardInteractivity` wire name.
pub const KEYBOARD_INTERACTIVITY: PspecName<'static> = PspecName::new("keyboard-interactivity");
/// `on-all-workspaces` - the desired all-workspaces pick.
pub const ON_ALL_WORKSPACES: PspecName<'static> = PspecName::new("on-all-workspaces");

/// `supported-properties` - the canonical notify name the
/// `io.smearor.Presentation1` contract maps `SupportedProperties`
/// onto. There is no real pspec (the declaration is static per
/// backend), so `watch` never sees it.
pub const SUPPORTED_PROPERTIES: PspecName<'static> = PspecName::new("supported-properties");
/// `supported-modes` - the canonical notify name for
/// `SupportedModes`. No real pspec; `watch` never sees it.
pub const SUPPORTED_MODES: PspecName<'static> = PspecName::new("supported-modes");
/// `supported-layers` - the canonical notify name for
/// `SupportedLayers`. No real pspec; `watch` never sees it.
pub const SUPPORTED_LAYERS: PspecName<'static> = PspecName::new("supported-layers");
