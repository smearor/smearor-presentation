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
