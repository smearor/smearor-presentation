use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::PspecName;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::ExclusiveZone;
use smearor_presentation_model::PresentationCapabilities;
use std::fmt::Debug;

/// Semantics behind `io.smearor.Presentation1` - which object holds
/// the presentation state and which of the contract properties are
/// honored.
///
/// [`Self::capabilities`] gates the D-Bus surface; [`Self::watch`] is
/// the change source the service needs instead of GObject `notify`, so
/// GObject-free backends (game engines, panel adapters) can serve the
/// contract directly.
///
/// Getters and setters come in symmetric pairs per contract property.
/// A default setter is a no-op and a default getter answers the
/// property's default value - together they mark the property
/// unsupported. `is_layer`/`namespace` back the read-only live-state
/// properties, so they have no setters. `supported_modes`/
/// `supported_layers` declare the value domains the `SupportedModes`/
/// `SupportedLayers` introspection properties report (wired up in P6).
pub trait PresentationBackend: Debug {
    /// `Mode` - the desired surface mode.
    fn mode(&self) -> DisplayMode {
        DisplayMode::default()
    }

    /// Writes `Mode` - no-op when unsupported.
    fn set_mode(&self, _mode: DisplayMode) {}

    /// `Layer` - the desired layer-shell level.
    fn layer(&self) -> SmearorLayer {
        SmearorLayer::default()
    }

    /// Writes `Layer` - no-op when unsupported.
    fn set_layer(&self, _layer: SmearorLayer) {}

    /// `ExclusiveZone` - pixels reserved along the surface edges.
    fn exclusive_zone(&self) -> ExclusiveZone {
        ExclusiveZone::DontCare
    }

    /// Writes `ExclusiveZone` - no-op when unsupported.
    fn set_exclusive_zone(&self, _zone: ExclusiveZone) {}

    /// `Anchors` - the edges the layer surface docks to; the empty
    /// set means free-floating.
    fn anchors(&self) -> Anchors {
        Anchors::default()
    }

    /// Writes `Anchors` - set-replace semantics: the backend
    /// anchors exactly the given edges. No-op when unsupported.
    fn set_anchors(&self, _anchors: Anchors) {}

    /// `Margins` - per-edge pixel offsets; absent edges keep `0`.
    fn margins(&self) -> Margins {
        Margins::default()
    }

    /// Writes `Margins` - set-replace semantics: the backend applies
    /// exactly the given map, absent edges fall back to `0`. No-op
    /// when unsupported.
    fn set_margins(&self, _margins: Margins) {}

    /// `KeyboardInteractivity` - whether and how the layer surface
    /// takes keyboard focus.
    fn keyboard_interactivity(&self) -> KeyboardInteractivity {
        KeyboardInteractivity::default()
    }

    /// Writes `KeyboardInteractivity` - no-op when unsupported.
    fn set_keyboard_interactivity(&self, _mode: KeyboardInteractivity) {}

    /// `OnAllWorkspaces` - the desired all-workspaces pick. Inherent
    /// on layer surfaces; on toplevels no portable apply path exists
    /// and the pick persists for the record.
    fn on_all_workspaces(&self) -> bool {
        false
    }

    /// Writes `OnAllWorkspaces` - no-op when unsupported.
    fn set_on_all_workspaces(&self, _flag: bool) {}

    /// `IsLayer` - whether the live surface actually is a layer-shell
    /// surface; read-only.
    fn is_layer(&self) -> bool {
        false
    }

    /// `Namespace` - the live surface's layer-shell namespace; `""`
    /// on toplevels; read-only.
    fn namespace(&self) -> String {
        String::new()
    }

    /// `SupportedModes` - the `Mode` values this backend honors; the
    /// introspection property reports them, `set_mode` gates on them.
    /// Defaults to every `DisplayMode` - the `SmearorPresentation`
    /// path where any pick applies (at latest at the next launch).
    fn supported_modes(&self) -> Vec<DisplayMode> {
        vec![DisplayMode::Windowed, DisplayMode::Fullscreen, DisplayMode::Layer]
    }

    /// `SupportedLayers` - the `Layer` values this backend honors;
    /// the `SupportedLayers` property's value domain. Defaults to
    /// every `SmearorLayer`.
    fn supported_layers(&self) -> Vec<SmearorLayer> {
        vec![SmearorLayer::Background, SmearorLayer::Bottom, SmearorLayer::Top, SmearorLayer::Overlay]
    }

    /// The contract properties this backend honors; gates the D-Bus
    /// surface (filtered `interface_xml`, `SupportedProperties`,
    /// caps-checked `Set`). `IsLayer`/`Namespace` are always
    /// declared and not part of the flags.
    fn capabilities(&self) -> PresentationCapabilities {
        PresentationCapabilities::empty()
    }

    /// Change source replacing GObject `notify`: `callback` fires with
    /// the typed `PspecName` of every changed property. The return value
    /// is a drop-guard disconnecting the watch; `None` means the backend
    /// never reports spontaneous changes.
    ///
    /// Notify rule: a backend whose *capabilities* or *value domains*
    /// change fires `supported-properties`, `supported-modes` or
    /// `supported-layers` (the meta-properties' canonical pspec names).
    /// A change of the live state fires the property's own name as
    /// usual - the meta-properties never shadow regular notifies.
    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let _ = callback;
        None
    }

    /// Periodic-diff hook for signal-free sources: a host with a
    /// frame/tick loop calls `poll` once per tick; the backend
    /// re-reads its source, diffs against the last seen value and
    /// fires the armed `watch` callback on a moved property. The
    /// default does nothing - sources with a real change signal (and
    /// control-path backends that fire directly) do not need it.
    fn poll(&self) {}
}

/// The change-report callback [`PresentationBackend::watch`] receives:
/// fired with the `PspecName` of every property the backend changed.
pub type WatchCallback = Box<dyn Fn(PspecName<'static>)>;
