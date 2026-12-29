//! `WindowPresentationBackend` - a ready-made
//! [`PresentationBackend`] over an `ApplicationWindow` for
//! engine-driven apps whose presentation state lives outside the
//! [`SmearorPresentation`](crate::SmearorPresentation) control.

use crate::CardWrite;
use crate::PresentationBackend;
use crate::WatchCallback;
use crate::property_name;
use glib::WeakRef;
use glib::prelude::*;
use gtk4::ApplicationWindow;
use gtk4::prelude::*;
use gtk4_layer_shell::LayerShell;
use smearor_commons_contract::PspecName;
use smearor_commons_geometry::Pixels;
use smearor_commons_layer::AnchorEdge;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::ExclusiveZone;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::LayerConfig;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::PresentationCapabilities;
use std::cell::Cell;
use std::cell::RefCell;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::rc::Rc;

/// `io.smearor.Presentation1` on an `ApplicationWindow`, with
/// launch-dependent caps: started as a layer-shell surface it
/// serves `LAYER | EXCLUSIVE_ZONE | ANCHORS | MARGINS |
/// KEYBOARD_INTERACTIVITY` - `init_layer_shell` is one-way, so
/// `Mode` cannot leave `layer` and stays filtered; started
/// windowed it serves `MODE` (windowed <-> fullscreen) instead.
/// `IsLayer`/`Namespace` report the live surface either way.
///
/// Layer-shell property writes go straight to the window and the
/// stored [`LayerConfig`] mirror. `Anchors`/`Margins`/
/// `KeyboardInteractivity` exist only there; `Layer`,
/// `ExclusiveZone` and `Mode` additionally report through the
/// [`Self::with_card_mirror`] hook so an app whose controls card
/// exposes the same picks can fold the write into its own cells
/// (and persist them). The windowed mode has no signal, so
/// [`Self::poll`] diffs `is_fullscreen` once per frame tick.
/// Echoed writes compare against the mirror and no-op, keeping the
/// report/forward loop closed.
pub struct WindowPresentationBackend {
    /// The game window (`WeakRef` - teardown falls back to the
    /// trait defaults).
    window: WeakRef<ApplicationWindow>,
    /// Whether the launch took the layer-shell path.
    is_layer: bool,
    /// The live layer-shell state - seeded from the launch
    /// `LayerConfig`, kept in sync by the setters.
    config: RefCell<LayerConfig>,
    /// Optional mirror for the card-backed writes (`Layer`,
    /// `ExclusiveZone`, `Mode`) - the app folds them into its own
    /// pick cells and persists.
    card_mirror: Option<Rc<dyn Fn(CardWrite)>>,
    /// The armed `watch` callback - `None` until the service arms it.
    watch: Rc<RefCell<Option<WatchCallback>>>,
    /// The windowed mode the last `poll` saw.
    last_mode: Cell<DisplayMode>,
}

impl Debug for WindowPresentationBackend {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WindowPresentationBackend").finish()
    }
}

impl WindowPresentationBackend {
    /// A backend bound to `window`, seeded from the launch
    /// `layer_config` and whether the layer path took.
    pub fn new(window: &ApplicationWindow, layer_config: &LayerConfig, is_layer: bool) -> Self {
        Self {
            window: window.downgrade(),
            is_layer,
            config: RefCell::new(layer_config.clone()),
            card_mirror: None,
            watch: Rc::new(RefCell::new(None)),
            last_mode: Cell::new(if is_layer { DisplayMode::Layer } else { DisplayMode::Windowed }),
        }
    }

    /// Adds the card-mirror hook: every applied `Layer`,
    /// `ExclusiveZone` or `Mode` write additionally reports to
    /// `mirror`, so the app folds it into its own pick cells and
    /// persists - a contract write lands in the settings exactly
    /// like an in-app pick.
    pub fn with_card_mirror(mut self, mirror: Rc<dyn Fn(CardWrite)>) -> Self {
        self.card_mirror = Some(mirror);
        self
    }

    /// Diffs the windowed mode once per frame tick - a fullscreen
    /// toggle by the compositor or a contract write both report.
    /// Layer mode skips the diff: its properties change only
    /// through the backend's own setters, which fire directly.
    pub fn poll(&self) {
        if self.is_layer {
            return;
        }
        self.fire_if(self.mode() != self.last_mode.replace(self.mode()), property_name::MODE);
    }

    /// Fires `name` at the armed callback when `changed`.
    fn fire_if(&self, changed: bool, name: PspecName<'static>) {
        if changed {
            self.fire(name);
        }
    }

    /// Fires `name` at the armed callback.
    fn fire(&self, name: PspecName<'static>) {
        if let Some(callback) = self.watch.borrow().as_ref() {
            callback(name);
        }
    }

    /// Reports `write` to the card mirror when one is armed.
    fn mirror(&self, write: CardWrite) {
        if let Some(mirror) = &self.card_mirror {
            mirror(write);
        }
    }
}

impl PresentationBackend for WindowPresentationBackend {
    fn mode(&self) -> DisplayMode {
        if self.is_layer {
            DisplayMode::Layer
        } else {
            match self.window.upgrade().is_some_and(|window| window.is_fullscreen()) {
                true => DisplayMode::Fullscreen,
                false => DisplayMode::Windowed,
            }
        }
    }

    /// Windowed <-> fullscreen on a regular surface; on a layer
    /// surface `Mode` is filtered from the caps and `Layer` is not
    /// in `supported_modes`, so this only ever sees the two. An
    /// unchanged write returns early - the mirrored persist would
    /// otherwise rewrite the settings on every forwarded echo.
    fn set_mode(&self, mode: DisplayMode) {
        if self.is_layer || mode == DisplayMode::Layer || self.mode() == mode {
            return;
        }
        let Some(window) = self.window.upgrade() else { return };
        match mode {
            DisplayMode::Fullscreen => window.fullscreen(),
            DisplayMode::Windowed => window.unfullscreen(),
            DisplayMode::Layer => {}
        }
        self.mirror(CardWrite::Mode(mode));
    }

    fn layer(&self) -> SmearorLayer {
        self.config.borrow().layer.unwrap_or_default()
    }

    fn set_layer(&self, layer: SmearorLayer) {
        if let Some(window) = self.window.upgrade()
            && self.is_layer
            && self.config.borrow().layer != Some(layer)
        {
            window.set_layer(layer.into());
            self.config.borrow_mut().layer = Some(layer);
            self.mirror(CardWrite::Layer(layer));
            self.fire(property_name::LAYER);
        }
    }

    fn exclusive_zone(&self) -> ExclusiveZone {
        match self.config.borrow().exclusive_zone.map(|pixels| pixels.0) {
            // A `None` field took `auto_exclusive_zone_enable` at
            // launch - report the applied zone, not the absence.
            None => ExclusiveZone::Auto,
            Some(raw) => ExclusiveZone::try_from(raw).unwrap_or(ExclusiveZone::Auto),
        }
    }

    fn set_exclusive_zone(&self, zone: ExclusiveZone) {
        if let Some(window) = self.window.upgrade()
            && self.is_layer
            && self.exclusive_zone() != zone
        {
            match zone {
                ExclusiveZone::Auto => window.auto_exclusive_zone_enable(),
                _ => window.set_exclusive_zone(zone.as_i32()),
            }
            self.config.borrow_mut().exclusive_zone = match zone {
                ExclusiveZone::Auto => None,
                _ => Some(Pixels::new(zone.as_i32())),
            };
            self.mirror(CardWrite::ExclusiveZone(zone));
            self.fire(property_name::EXCLUSIVE_ZONE);
        }
    }

    fn anchors(&self) -> Anchors {
        // A `None` field anchored all four edges at launch.
        self.config
            .borrow()
            .anchors
            .clone()
            .unwrap_or_else(|| Anchors::from_iter(AnchorEdge::ALL.iter().copied()))
    }

    /// Set-replace: the surface anchors exactly `anchors`' edges.
    fn set_anchors(&self, anchors: Anchors) {
        if let Some(window) = self.window.upgrade()
            && self.is_layer
            && self.anchors() != anchors
        {
            for edge in AnchorEdge::ALL {
                window.set_anchor(edge.into(), anchors.contains(edge));
            }
            self.config.borrow_mut().anchors = Some(anchors);
            self.fire(property_name::ANCHORS);
        }
    }

    fn margins(&self) -> Margins {
        self.config.borrow().margins.clone().unwrap_or_default()
    }

    /// Set-replace: absent edges fall back to `0`.
    fn set_margins(&self, margins: Margins) {
        if let Some(window) = self.window.upgrade()
            && self.is_layer
            && self.margins() != margins
        {
            for edge in AnchorEdge::ALL {
                window.set_margin(edge.into(), margins.margin(edge).0);
            }
            self.config.borrow_mut().margins = Some(margins);
            self.fire(property_name::MARGINS);
        }
    }

    fn keyboard_interactivity(&self) -> KeyboardInteractivity {
        self.config.borrow().keyboard_interactivity.unwrap_or_default()
    }

    fn set_keyboard_interactivity(&self, mode: KeyboardInteractivity) {
        if let Some(window) = self.window.upgrade()
            && self.is_layer
            && self.keyboard_interactivity() != mode
        {
            window.set_keyboard_mode(mode.into());
            self.config.borrow_mut().keyboard_interactivity = Some(mode);
            self.fire(property_name::KEYBOARD_INTERACTIVITY);
        }
    }

    fn is_layer(&self) -> bool {
        self.is_layer
    }

    fn namespace(&self) -> String {
        match self.is_layer {
            true => self.config.borrow().namespace.clone().unwrap_or_default(),
            false => String::new(),
        }
    }

    /// The modes this launch can honor: `layer` is a one-way
    /// launch pick, so a layered surface only ever reports `Layer`.
    fn supported_modes(&self) -> Vec<DisplayMode> {
        match self.is_layer {
            true => vec![DisplayMode::Layer],
            false => vec![DisplayMode::Windowed, DisplayMode::Fullscreen],
        }
    }

    fn capabilities(&self) -> PresentationCapabilities {
        if self.is_layer {
            PresentationCapabilities::LAYER
                .union(PresentationCapabilities::EXCLUSIVE_ZONE)
                .union(PresentationCapabilities::ANCHORS)
                .union(PresentationCapabilities::MARGINS)
                .union(PresentationCapabilities::KEYBOARD_INTERACTIVITY)
        } else {
            PresentationCapabilities::MODE
        }
    }

    /// Layer setters fire directly, windowed mode polls - the
    /// returned closure disarms the callback.
    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let cell = self.watch.clone();
        *cell.borrow_mut() = Some(callback);
        Some(Box::new(move || *cell.borrow_mut() = None))
    }
}
