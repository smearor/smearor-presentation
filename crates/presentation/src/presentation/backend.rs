use crate::backend::PresentationBackend;
use crate::backend::WatchCallback;
use crate::presentation::presentation::SmearorPresentation;
use glib::prelude::*;
use smearor_commons_contract::PspecName;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation_model::ExclusiveZone;
use smearor_presentation_model::PresentationCapabilities;
use std::rc::Rc;
use std::str::FromStr;

/// `SmearorPresentation` serves every `io.smearor.Presentation1`
/// property: the trait delegates to the glib-generated pspec
/// accessors (`mode`/`layer`/`exclusive-zone`/`is-layer`/`namespace`
/// plus the surface-geometry pspecs), which validate, store, apply
/// and `notify` in one place, and `watch` arms `notify` for all
/// pspecs.
impl PresentationBackend for SmearorPresentation {
    fn mode(&self) -> DisplayMode {
        self.display_mode()
    }

    fn set_mode(&self, mode: DisplayMode) {
        self.set_display_mode(mode);
    }

    fn layer(&self) -> SmearorLayer {
        self.smearor_layer()
    }

    fn set_layer(&self, layer: SmearorLayer) {
        self.set_smearor_layer(layer);
    }

    fn exclusive_zone(&self) -> ExclusiveZone {
        ExclusiveZone::try_from(self.exclusive_zone()).unwrap_or(ExclusiveZone::DontCare)
    }

    fn set_exclusive_zone(&self, zone: ExclusiveZone) {
        self.set_exclusive_zone(zone.as_i32());
    }

    fn anchors(&self) -> Anchors {
        Anchors::from_str(&self.anchors()).unwrap_or_default()
    }

    fn set_anchors(&self, anchors: Anchors) {
        self.set_anchors(anchors.to_string());
    }

    fn margins(&self) -> Margins {
        Margins::from_str(&self.margins()).unwrap_or_default()
    }

    fn set_margins(&self, margins: Margins) {
        self.set_margins(margins.to_string());
    }

    fn keyboard_interactivity(&self) -> KeyboardInteractivity {
        KeyboardInteractivity::from_str(&self.keyboard_interactivity()).unwrap_or_default()
    }

    fn set_keyboard_interactivity(&self, mode: KeyboardInteractivity) {
        self.set_keyboard_interactivity(mode.wire_name().to_string());
    }

    fn on_all_workspaces(&self) -> bool {
        self.on_all_workspaces()
    }

    fn set_on_all_workspaces(&self, flag: bool) {
        self.set_on_all_workspaces(flag);
    }

    fn is_layer(&self) -> bool {
        self.is_layer()
    }

    fn namespace(&self) -> String {
        self.namespace().unwrap_or_default()
    }

    fn capabilities(&self) -> PresentationCapabilities {
        PresentationCapabilities::ALL
    }

    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let callback = Rc::new(callback);
        let handler = self.connect_notify_local(None, move |_, pspec| {
            if let Ok(name) = PspecName::try_new(pspec.name()) {
                callback(name);
            }
        });
        let control = self.downgrade();
        Some(Box::new(move || {
            if let Some(control) = control.upgrade() {
                control.disconnect(handler);
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_contract::ContractCapabilities;
    use smearor_presentation_model::property::IS_LAYER;
    use smearor_presentation_model::property::NAMESPACE;

    #[test]
    fn control_is_full_capabilities() {
        let control = SmearorPresentation::new();
        assert_eq!(control.capabilities(), PresentationCapabilities::ALL);
        assert!(control.capabilities().supports_property(IS_LAYER));
        assert!(control.capabilities().supports_property(NAMESPACE));
    }
}
