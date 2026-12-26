//! The GObject property names of `SmearorPresentation` - kebab-case,
//! shared by the pspec registration and the D-Bus forwarding layer.

/// `mode` - desired surface mode, a `DisplayMode` wire name.
pub const MODE: &str = "mode";
/// `layer` - desired layer-shell level, a `SmearorLayer` wire name.
pub const LAYER: &str = "layer";
/// `exclusive-zone` - desired exclusive zone in pixels.
pub const EXCLUSIVE_ZONE: &str = "exclusive-zone";
/// `is-layer` - whether the bound window is a layer-shell surface.
pub const IS_LAYER: &str = "is-layer";
/// `namespace` - the surface's layer-shell namespace.
pub const NAMESPACE: &str = "namespace";
