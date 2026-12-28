use crate::presentation::presentation::SmearorPresentation;
use glib::ParamSpec;
use glib::Properties;
use glib::SignalHandlerId;
use glib::Value;
use glib::WeakRef;
use glib::prelude::*;
use glib::subclass::prelude::*;
use gtk4::Window;
use smearor_commons_layer::AnchorEdge;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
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
    /// The desired anchor set's wire string - `top;bottom;left;right`
    /// anchors all four edges, the empty string leaves the surface
    /// free-floating.
    #[property(get, set = Self::set_anchors, explicit_notify)]
    pub anchors: RefCell<String>,
    /// The desired per-edge margins' wire string - `top=12;left=0`.
    #[property(get, set = Self::set_margins, explicit_notify)]
    pub margins: RefCell<String>,
    /// The desired keyboard mode's wire name - a
    /// `KeyboardInteractivity` spelling.
    #[property(get, set = Self::set_keyboard_interactivity, explicit_notify)]
    pub keyboard_interactivity: RefCell<String>,
    /// The desired all-workspaces pick.
    #[property(get, set = Self::set_on_all_workspaces, explicit_notify)]
    pub on_all_workspaces: Cell<bool>,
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
            anchors: RefCell::new(Anchors::from(AnchorEdge::ALL.to_vec()).to_string()),
            margins: RefCell::new(String::new()),
            keyboard_interactivity: RefCell::new(KeyboardInteractivity::None.wire_name().to_string()),
            on_all_workspaces: Cell::new(false),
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

    /// Stores the anchors' wire string and applies the set to the
    /// bound window when it is a layer-shell surface.
    fn set_anchors(&self, wire: String) {
        let Ok(anchors) = Anchors::from_str(&wire) else {
            warn!(%wire, "presentation: ignoring invalid anchors");
            return;
        };
        if *self.anchors.borrow() == anchors.to_string() {
            return;
        }
        self.anchors.replace(anchors.to_string());
        self.obj().apply_anchors(&anchors);
        self.obj().notify_anchors();
    }

    /// Stores the margins' wire string and applies them to the bound
    /// window when it is a layer-shell surface.
    fn set_margins(&self, wire: String) {
        let Ok(margins) = Margins::from_str(&wire) else {
            warn!(%wire, "presentation: ignoring invalid margins");
            return;
        };
        if *self.margins.borrow() == margins.to_string() {
            return;
        }
        self.margins.replace(margins.to_string());
        self.obj().apply_margins(&margins);
        self.obj().notify_margins();
    }

    /// Stores the keyboard mode's wire name and applies it to the
    /// bound window when it is a layer-shell surface.
    fn set_keyboard_interactivity(&self, name: String) {
        let Ok(mode) = KeyboardInteractivity::from_str(&name) else {
            warn!(%name, "presentation: ignoring invalid keyboard interactivity");
            return;
        };
        if *self.keyboard_interactivity.borrow() == mode.wire_name() {
            return;
        }
        self.keyboard_interactivity.replace(mode.wire_name().to_string());
        self.obj().apply_keyboard_interactivity(mode);
        self.obj().notify_keyboard_interactivity();
    }

    /// Stores the all-workspaces pick - desired state only: on layer
    /// surfaces being on all workspaces is inherent, on toplevels no
    /// portable apply path exists.
    fn set_on_all_workspaces(&self, flag: bool) {
        if self.on_all_workspaces.replace(flag) == flag {
            return;
        }
        self.obj().apply_on_all_workspaces(flag);
        self.obj().notify_on_all_workspaces();
    }
}
