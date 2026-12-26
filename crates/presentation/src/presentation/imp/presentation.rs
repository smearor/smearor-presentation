use crate::presentation::presentation::SmearorPresentation;
use glib::ParamSpec;
use glib::Properties;
use glib::SignalHandlerId;
use glib::Value;
use glib::WeakRef;
use glib::prelude::*;
use glib::subclass::prelude::*;
use gtk4::Window;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::SmearorLayer;
use std::cell::Cell;
use std::cell::RefCell;
use std::str::FromStr;
use tracing::warn;

/// Implementation details of [`SmearorPresentation`].
///
/// `mode`/`layer`/`exclusive-zone` hold the *desired* values: the
/// setters additionally apply them to the bound window where the
/// surface kind allows it (fullscreen on toplevels, level and zone
/// on layer surfaces - the surface kind itself never switches at
/// runtime). `is-layer`/`namespace` describe the live surface and
/// are filled by `install`.
#[derive(Debug, Properties)]
#[properties(wrapper_type = SmearorPresentation)]
pub struct SmearorPresentationImpl {
    /// The desired mode's wire name - a `DisplayMode` spelling.
    #[property(get, set = Self::set_mode, explicit_notify)]
    pub mode: RefCell<String>,
    /// The desired layer level's wire name - a `SmearorLayer`
    /// spelling.
    #[property(get, set = Self::set_layer, explicit_notify)]
    pub layer: RefCell<String>,
    /// Desired exclusive zone in pixels: `0` yields to other
    /// surfaces' zones, `-1` keeps the full output,
    /// `EXCLUSIVE_ZONE_AUTO` asks the compositor for an automatic
    /// zone, `>0` reserves that many pixels.
    #[property(get, set = Self::set_exclusive_zone, explicit_notify)]
    pub exclusive_zone: Cell<i32>,
    /// Whether the bound window is a layer-shell surface.
    #[property(get)]
    pub is_layer: Cell<bool>,
    /// The bound window's layer-shell namespace (`None` on
    /// toplevels).
    #[property(get, nullable)]
    pub namespace: RefCell<Option<String>>,
    /// The window the control drives; weak so dropping the window
    /// does not keep the control alive (and vice versa).
    pub window: RefCell<Option<WeakRef<Window>>>,
    /// The window's `fullscreened` notify handler keeping `mode`
    /// in sync with compositor-side toggles.
    pub fullscreen_handler: RefCell<Option<SignalHandlerId>>,
}

impl Default for SmearorPresentationImpl {
    /// The unattached defaults: windowed, top layer, dont-care zone.
    fn default() -> Self {
        Self {
            mode: RefCell::new(DisplayMode::Windowed.wire_name().to_string()),
            layer: RefCell::new(SmearorLayer::Top.wire_name().to_string()),
            exclusive_zone: Cell::new(-1),
            is_layer: Cell::new(false),
            namespace: RefCell::new(None),
            window: RefCell::new(None),
            fullscreen_handler: RefCell::new(None),
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorPresentationImpl {
    const NAME: &'static str = "SmearorPresentationControl";
    type Type = SmearorPresentation;
}

impl ObjectImpl for SmearorPresentationImpl {
    /// The `#[property]` fields are the only pspecs - delegation to
    /// the derive-generated table suffices.
    fn properties() -> &'static [ParamSpec] {
        Self::derived_properties()
    }

    fn set_property(&self, id: usize, value: &Value, pspec: &ParamSpec) {
        Self::derived_set_property(self, id, value, pspec)
    }

    fn property(&self, id: usize, pspec: &ParamSpec) -> Value {
        Self::derived_property(self, id, pspec)
    }
}

impl SmearorPresentationImpl {
    /// Stores the mode's wire name and applies it to the bound
    /// window where the surface kind allows it.
    fn set_mode(&self, name: String) {
        let Ok(mode) = DisplayMode::from_str(&name) else {
            warn!(%name, "presentation: ignoring invalid mode");
            return;
        };
        if *self.mode.borrow() == mode.wire_name() {
            return;
        }
        self.mode.replace(mode.wire_name().to_string());
        self.obj().apply_mode(mode);
        self.obj().notify_mode();
    }

    /// Stores the layer's wire name and applies it to the bound
    /// window when it is a layer-shell surface.
    fn set_layer(&self, name: String) {
        let Ok(layer) = SmearorLayer::from_str(&name) else {
            warn!(%name, "presentation: ignoring invalid layer");
            return;
        };
        if *self.layer.borrow() == layer.wire_name() {
            return;
        }
        self.layer.replace(layer.wire_name().to_string());
        self.obj().apply_layer(layer);
        self.obj().notify_layer();
    }

    /// Stores the zone and applies it to the bound window when it
    /// is a layer-shell surface.
    fn set_exclusive_zone(&self, zone: i32) {
        if self.exclusive_zone.replace(zone) == zone {
            return;
        }
        self.obj().apply_exclusive_zone(zone);
        self.obj().notify_exclusive_zone();
    }
}
