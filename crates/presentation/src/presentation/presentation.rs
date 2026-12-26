use crate::presentation::imp::SmearorPresentationImpl;
use glib::Object;
use glib::prelude::*;
use glib::subclass::prelude::ObjectSubclassIsExt;
use gtk4::Window;
use gtk4::prelude::GtkWindowExt;
use gtk4_layer_shell::LayerShell;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::property::EXCLUSIVE_ZONE_AUTO;

glib::wrapper! {
    /// Live presentation control for a `gtk4::Window`: the desired
    /// surface `mode` (`windowed`/`fullscreen`/`layer`), `layer`
    /// level and `exclusive-zone`, plus the read-only `is-layer`
    /// and `namespace` describing the live surface.
    ///
    /// Desired state and live surface are deliberately separate -
    /// mirroring every app's display settings: a `layer` pick on a
    /// toplevel is stored and applies at the next launch, while
    /// `fullscreen`/`windowed` on toplevels and `layer`/`exclusive-zone`
    /// on layer surfaces apply immediately. `is-layer` reports what
    /// the running surface actually is.
    ///
    /// State lives in GObject properties so `notify` consumers (the
    /// `io.smearor.Presentation1` D-Bus service) observe every change.
    pub struct SmearorPresentation(ObjectSubclass<SmearorPresentationImpl>);
}

impl Default for SmearorPresentation {
    fn default() -> Self {
        Self::new()
    }
}

impl SmearorPresentation {
    /// A control without a window; `install` binds it to one.
    pub fn new() -> Self {
        Object::new()
    }

    /// Binds the control to `window`: reads the live surface state
    /// (`is-layer`, `namespace`) and derives the desired values from
    /// it - a layer surface reports its actual level and zone, a
    /// toplevel reports `fullscreen` or `windowed`. Apps wanting a
    /// persisted pick set it right after. Also keeps `mode` synced
    /// with compositor-side fullscreen toggles.
    pub fn install<W: IsA<Window>>(&self, window: &W) {
        let window = window.upcast_ref::<Window>();
        self.imp().window.replace(Some(window.downgrade()));

        let is_layer = window.is_layer_window();
        self.imp().is_layer.set(is_layer);
        self.notify("is-layer");

        if is_layer {
            self.imp()
                .namespace
                .replace(window.namespace().map(|name| name.to_string()));
            self.notify("namespace");
            self.set_display_mode(DisplayMode::Layer);
            self.set_smearor_layer(SmearorLayer::from(window.layer()));
            self.set_exclusive_zone(if window.auto_exclusive_zone_is_enabled() {
                EXCLUSIVE_ZONE_AUTO
            } else {
                window.exclusive_zone()
            });
        } else {
            self.set_display_mode(if window.is_fullscreen() {
                DisplayMode::Fullscreen
            } else {
                DisplayMode::Windowed
            });
        }

        let presentation = self.downgrade();
        let handler = window.connect_notify_local(Some("fullscreened"), move |window, _| {
            if window.is_layer_window() {
                return;
            }
            if let Some(presentation) = presentation.upgrade() {
                presentation.set_display_mode(if window.is_fullscreen() {
                    DisplayMode::Fullscreen
                } else {
                    DisplayMode::Windowed
                });
            }
        });
        self.imp().fullscreen_handler.replace(Some(handler));
    }

    /// The desired surface mode - what was last set, or the live
    /// mode derived at `install`. `is_layer()` tells whether the
    /// surface actually presents that way already.
    pub fn display_mode(&self) -> DisplayMode {
        DisplayMode::from(self.mode().as_str())
    }

    /// Stores `mode` as the desired mode; on a toplevel
    /// `Fullscreen`/`Windowed` applies immediately, a `Layer` pick is
    /// kept for the next launch. On a layer surface only the
    /// desired value changes - the surface kind is fixed.
    pub fn set_display_mode(&self, mode: DisplayMode) {
        self.set_mode(mode.wire_name().to_string());
    }

    /// The desired layer-shell level - meaningful when the surface
    /// is (or will be) a layer surface.
    pub fn smearor_layer(&self) -> SmearorLayer {
        SmearorLayer::from(self.layer().as_str())
    }

    /// Stores `layer` as the desired level and applies it when the
    /// bound window is a layer-shell surface.
    pub fn set_smearor_layer(&self, layer: SmearorLayer) {
        self.set_layer(layer.wire_name().to_string());
    }

    /// The `mode` setter's live side effect; split out for the
    /// pspec setter.
    pub(crate) fn apply_mode(&self, mode: DisplayMode) {
        let Some(window) = self.window() else {
            return;
        };
        if window.is_layer_window() {
            return;
        }
        match mode {
            DisplayMode::Fullscreen => window.fullscreen(),
            DisplayMode::Windowed => window.unfullscreen(),
            DisplayMode::Layer => {}
        }
    }

    /// The `layer` setter's live side effect.
    pub(crate) fn apply_layer(&self, layer: SmearorLayer) {
        if let Some(window) = self.window()
            && window.is_layer_window()
        {
            window.set_layer(layer.into());
        }
    }

    /// The `exclusive-zone` setter's live side effect.
    pub(crate) fn apply_exclusive_zone(&self, zone: i32) {
        if let Some(window) = self.window()
            && window.is_layer_window()
        {
            if zone == EXCLUSIVE_ZONE_AUTO {
                window.auto_exclusive_zone_enable();
            } else {
                window.set_exclusive_zone(zone);
            }
        }
    }

    /// The bound window, upgraded - `None` before `install` or once
    /// the window is gone.
    pub fn window(&self) -> Option<Window> {
        self.imp()
            .window
            .borrow()
            .as_ref()
            .and_then(|weak| weak.upgrade())
    }
}
