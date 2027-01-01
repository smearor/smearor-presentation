use crate::backend_source::BackendSource;
use crate::method::PresentationMethod;
use crate::names::INTERFACE_NAME;
use crate::names::INTERFACE_XML;
use crate::names::OBJECT_PATH;
use crate::property::PresentationProperty;
use glib::prelude::*;
use gtk4::Application;
use gtk4::gio::DBusConnection;
use gtk4::gio::DBusNodeInfo;
use gtk4::gio::RegistrationId;
use gtk4::gio::prelude::ApplicationExt;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::well_known::ERROR_UNKNOWN_METHOD;
use smearor_commons_daemon::glib_forward::SignalForwarding;
use smearor_presentation::PresentationBackend;
use smearor_presentation::SmearorPresentation;
use std::rc::Rc;
use std::str::FromStr;
use tracing::error;
use tracing::info;
use tracing::warn;

/// Owns the `io.smearor.Presentation1` registration on an
/// application's D-Bus connection. The served object is a
/// [`PresentationBackend`] - a [`SmearorPresentation`] control or an
/// engine-side implementation; its
/// [`PresentationBackend::capabilities`] select which contract
/// members get declared. Dropping the service unregisters the object
/// and detaches signal forwarding.
#[derive(Debug)]
pub struct PresentationService {
    /// Connection the object was registered on; needed to unregister.
    connection: DBusConnection,
    /// Registration of the `io.smearor.Presentation1` object; `Option`
    /// so `Drop` can take it without moving out of `&mut self`.
    registration_id: Option<RegistrationId>,
    /// Debounced `PropertiesChanged` forwarding.
    forwarding: SignalForwarding<BackendSource, PresentationProperty>,
}

impl PresentationService {
    /// Registers `io.smearor.Presentation1` at [`OBJECT_PATH`] on
    /// `connection` and drives `backend` from incoming method calls.
    /// `None` when the interface XML fails to parse or the
    /// registration is refused (e.g. no session bus). The
    /// registration closures keep `backend` alive for the lifetime
    /// of the service.
    ///
    /// The interface is restricted to `backend.capabilities()`; value
    /// reads (`Get`/`GetAll`/`PropertiesChanged`) and
    /// [`PresentationBackend::watch`]-driven change forwarding run
    /// through the trait - no GObject is required on the far end. The
    /// registration closures hold `backend` for the registration's
    /// lifetime; the forwarding reads through a weak handle, so
    /// nothing else has to keep it alive.
    pub fn register_backend(connection: &DBusConnection, backend: Rc<dyn PresentationBackend>) -> Option<Self> {
        Self::register_backend_at(connection, OBJECT_PATH, backend)
    }

    /// Like [`Self::register_backend`], but the object hangs at
    /// `object_path` instead of [`OBJECT_PATH`] - the instance
    /// variant. `PropertiesChanged` and contract signals emit from
    /// `object_path`, so watchers on `/io/smearor/Presentation/<id>`
    /// only see emissions coming from exactly that path.
    pub fn register_backend_at(connection: &DBusConnection, object_path: &str, backend: Rc<dyn PresentationBackend>) -> Option<Self> {
        let interface = match DBusNodeInfo::for_xml(&backend.capabilities().interface_xml(INTERFACE_XML))
            .ok()
            .and_then(|node| node.lookup_interface(INTERFACE_NAME))
        {
            Some(interface) => interface,
            None => {
                error!("presentation service: failed to parse interface XML");
                return None;
            }
        };

        let method_backend = backend.clone();
        let get_backend = backend.clone();
        let set_backend = backend.clone();
        let registration_id = connection
            .register_object(object_path, &interface)
            .method_call(
                move |_connection, _sender, _path, _interface, method, parameters, invocation| match PresentationMethod::from_str(method) {
                    Ok(method) => method.dispatch(&*method_backend, &parameters, invocation),
                    Err(_) => invocation.return_dbus_error(ERROR_UNKNOWN_METHOD, method),
                },
            )
            .property(move |_connection, _sender, _path, _interface, property| {
                match PresentationProperty::from_str(property) {
                    Ok(property) => property.variant(&*get_backend),
                    // gio only calls this for declared properties; a
                    // default-variant fallback cannot leave the handler.
                    Err(_) => ().to_variant(),
                }
            })
            .set_property(
                move |_connection, _sender, _path, _interface, property, value| match PresentationProperty::from_str(property) {
                    Ok(property) => property.set(&*set_backend, &value),
                    Err(_) => false,
                },
            )
            .build();

        match registration_id {
            Ok(registration_id) => {
                info!(%object_path, %INTERFACE_NAME, "presentation service: D-Bus interface registered");
                let mut forwarding = SignalForwarding::new_at(connection, BackendSource::new(&backend), object_path);
                forwarding.watch_fn(|notify| backend.watch(notify), |_| true);
                Some(Self {
                    connection: connection.clone(),
                    registration_id: Some(registration_id),
                    forwarding,
                })
            }
            Err(error) => {
                warn!(%error, "presentation service: failed to register D-Bus object");
                None
            }
        }
    }

    /// The control path of [`PresentationService::register_backend`] -
    /// the control's own `PresentationBackend` impl declares every
    /// contract property and forwards `notify` from its pspecs.
    pub fn register(connection: &DBusConnection, control: &SmearorPresentation) -> Option<Self> {
        Self::register_backend(connection, Rc::new(control.clone()))
    }

    /// Registers the service on the application's D-Bus connection,
    /// when it has one. Convenience over
    /// [`PresentationService::register`] for the common
    /// `GtkApplication`/`AdwApplication` case; `None` when the
    /// application is not registered on a bus.
    pub fn register_for_application(application: &impl IsA<Application>, control: &SmearorPresentation) -> Option<Self> {
        application
            .upcast_ref::<Application>()
            .dbus_connection()
            .and_then(|connection| Self::register(&connection, control))
    }
}

impl Drop for PresentationService {
    fn drop(&mut self) {
        self.forwarding.disconnect();
        if let Some(registration_id) = self.registration_id.take()
            && let Err(error) = self.connection.unregister_object(registration_id)
        {
            warn!(%error, "presentation service: failed to unregister D-Bus object");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PresentationProperty;
    use crate::backend_source::BackendSource;
    use crate::names::INTERFACE_NAME;
    use crate::names::INTERFACE_XML;
    use crate::names::OBJECT_PATH;
    use glib::MainContext;
    use glib::Variant;
    use glib::prelude::*;
    use gtk4::gio;
    use gtk4::gio::BusType;
    use gtk4::gio::Cancellable;
    use gtk4::gio::DBusNodeInfo;
    use gtk4::gio::bus_get_sync;
    use smearor_commons_contract::ContractCapabilities;
    use smearor_commons_contract::PspecName;
    use smearor_commons_contract::well_known::PROPERTIES_INTERFACE;
    use smearor_commons_contract::well_known::SIGNAL_PROPERTIES_CHANGED;
    use smearor_commons_daemon::glib_forward::ContractSource;
    use smearor_commons_daemon::glib_forward::SignalForwarding;
    use smearor_presentation::PresentationBackend;
    use smearor_presentation::WatchCallback;
    use smearor_presentation::property_name;
    use smearor_presentation_model::DisplayMode;
    use smearor_presentation_model::ExclusiveZone;
    use smearor_presentation_model::PresentationCapabilities;
    use smearor_presentation_model::SmearorLayer;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    use std::time::Duration;
    use std::time::Instant;

    /// A minimal `PresentationBackend`: one writable property
    /// (`ExclusiveZone`, backed by a cell), fixed read-only live
    /// state, `caps = EXCLUSIVE_ZONE` and a captured `watch` callback
    /// the test fires manually.
    struct MockBackend {
        /// Current `ExclusiveZone` value -
        /// `exclusive_zone`/`set_exclusive_zone` round-trips it.
        exclusive_zone: Cell<ExclusiveZone>,
        /// The callback `watch` was armed with, if any.
        watch_cb: RefCell<Option<WatchCallback>>,
    }

    impl std::fmt::Debug for MockBackend {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("MockBackend").field("exclusive_zone", &self.exclusive_zone).finish()
        }
    }

    impl Default for MockBackend {
        fn default() -> Self {
            Self {
                exclusive_zone: Cell::new(ExclusiveZone::DontCare),
                watch_cb: RefCell::new(None),
            }
        }
    }

    impl MockBackend {
        /// Invokes the armed `watch` callback, as a backend would on a
        /// property change.
        fn fire(&self, name: PspecName<'static>) {
            if let Some(callback) = self.watch_cb.borrow().as_ref() {
                callback(name);
            }
        }
    }

    impl PresentationBackend for MockBackend {
        fn exclusive_zone(&self) -> ExclusiveZone {
            self.exclusive_zone.get()
        }

        fn set_exclusive_zone(&self, zone: ExclusiveZone) {
            self.exclusive_zone.set(zone);
        }

        fn is_layer(&self) -> bool {
            true
        }

        fn namespace(&self) -> String {
            "mock".to_string()
        }

        fn capabilities(&self) -> PresentationCapabilities {
            PresentationCapabilities::EXCLUSIVE_ZONE
        }

        fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
            self.watch_cb.replace(Some(callback));
            None
        }
    }

    #[test]
    fn minimal_backend_filters_interface_xml() {
        let xml = PresentationCapabilities::EXCLUSIVE_ZONE.interface_xml(INTERFACE_XML);
        let node = DBusNodeInfo::for_xml(&xml).expect("filtered XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Presentation1 must exist");
        assert!(interface.lookup_property("ExclusiveZone").is_some());
        assert!(interface.lookup_method("SetExclusiveZone").is_some());
        assert!(interface.lookup_method("GetExclusiveZone").is_some());
        // Always-declared, independent of the flags.
        for declared in ["IsLayer", "Namespace", "SupportedProperties", "SupportedModes", "SupportedLayers"] {
            assert!(interface.lookup_property(declared).is_some(), "{declared} is always declared");
            assert!(interface.lookup_method(&format!("Get{declared}")).is_some());
            assert!(interface.lookup_method(&format!("Set{declared}")).is_none());
        }
        for dropped in ["Mode", "Layer", "Anchors", "Margins", "KeyboardInteractivity", "OnAllWorkspaces"] {
            assert!(interface.lookup_property(dropped).is_none(), "{dropped} should be filtered");
            assert!(interface.lookup_method(&format!("Set{dropped}")).is_none());
            assert!(interface.lookup_method(&format!("Get{dropped}")).is_none());
        }
    }

    #[test]
    fn unsupported_and_readonly_property_set_is_rejected() {
        let backend = MockBackend::default();
        // `Mode` is not declared by an EXCLUSIVE_ZONE backend.
        assert!(!PresentationProperty::Mode.set(&backend, &"layer".to_variant()));
        // `IsLayer` is declared but read-only.
        assert!(!PresentationProperty::IsLayer.set(&backend, &false.to_variant()));
        // A declared, writable property round-trips.
        assert!(PresentationProperty::ExclusiveZone.set(&backend, &24.to_variant()));
        assert_eq!(backend.exclusive_zone().as_i32(), 24);
    }

    /// `interface_xml(ALL)` returns the canonical document unchanged -
    /// the fast path every full-capability backend takes.
    #[test]
    fn all_capabilities_return_the_canonical_xml() {
        let xml = PresentationCapabilities::ALL.interface_xml(INTERFACE_XML);
        assert!(matches!(xml, std::borrow::Cow::Borrowed(_)));
        assert_eq!(xml.as_ref(), INTERFACE_XML);
    }

    /// `SetExclusiveZone` runs through `ExclusiveZone::try_from` -
    /// values outside the domain (`-3`) are rejected with
    /// `InvalidArgs` instead of being stored silently.
    #[test]
    fn exclusive_zone_set_rejects_out_of_domain_values() {
        let backend = MockBackend::default();
        assert!(!PresentationProperty::ExclusiveZone.set(&backend, &(-3).to_variant()));
        assert_eq!(backend.exclusive_zone(), ExclusiveZone::DontCare);
        // The domain's negative sentinel (`-1` = DontCare) is valid.
        assert!(PresentationProperty::ExclusiveZone.set(&backend, &(-1).to_variant()));
        assert_eq!(backend.exclusive_zone(), ExclusiveZone::DontCare);
    }

    /// A toplevel-only backend: `Mode`/`Layer` declared, but the value
    /// domains exclude `layer` surfaces and the lower layer levels.
    #[derive(Debug)]
    struct WindowedBackend {
        mode: Cell<DisplayMode>,
        layer: Cell<SmearorLayer>,
    }

    impl PresentationBackend for WindowedBackend {
        fn mode(&self) -> DisplayMode {
            self.mode.get()
        }

        fn set_mode(&self, mode: DisplayMode) {
            self.mode.set(mode);
        }

        fn layer(&self) -> SmearorLayer {
            self.layer.get()
        }

        fn set_layer(&self, layer: SmearorLayer) {
            self.layer.set(layer);
        }

        fn capabilities(&self) -> PresentationCapabilities {
            PresentationCapabilities::MODE | PresentationCapabilities::LAYER
        }

        fn supported_modes(&self) -> Vec<DisplayMode> {
            vec![DisplayMode::Windowed, DisplayMode::Fullscreen]
        }

        fn supported_layers(&self) -> Vec<SmearorLayer> {
            vec![SmearorLayer::Top, SmearorLayer::Overlay]
        }
    }

    /// `set` gates the value against the declared domain, not just
    /// the type: `layer` mode and `bottom` layer parse fine but lie
    /// outside `supported_modes`/`supported_layers` -> `InvalidArgs`.
    #[test]
    fn set_rejects_values_outside_the_declared_domains() {
        let backend = WindowedBackend {
            mode: Cell::new(DisplayMode::Windowed),
            layer: Cell::new(SmearorLayer::Top),
        };
        assert!(!PresentationProperty::Mode.set(&backend, &"layer".to_variant()));
        assert!(!PresentationProperty::Layer.set(&backend, &"bottom".to_variant()));
        assert_eq!(backend.mode(), DisplayMode::Windowed);
        assert_eq!(backend.layer(), SmearorLayer::Top);
        // In-domain values apply.
        assert!(PresentationProperty::Mode.set(&backend, &"fullscreen".to_variant()));
        assert!(PresentationProperty::Layer.set(&backend, &"overlay".to_variant()));
        assert_eq!(backend.mode(), DisplayMode::Fullscreen);
        assert_eq!(backend.layer(), SmearorLayer::Overlay);
    }

    /// `GetAll`/`Get` on the `Supported*` meta-properties answers the
    /// declared names and the backend's domain lists - the `as` triple
    /// consumers' gating reads.
    #[test]
    fn supported_reports_read_back_the_declared_vocabulary() {
        let backend = WindowedBackend {
            mode: Cell::new(DisplayMode::Windowed),
            layer: Cell::new(SmearorLayer::Top),
        };
        assert_eq!(
            PresentationProperty::SupportedProperties.variant(&backend).get::<Vec<String>>(),
            Some(vec![
                "Mode".to_string(),
                "Layer".to_string(),
                "IsLayer".to_string(),
                "Namespace".to_string(),
                "SupportedProperties".to_string(),
                "SupportedModes".to_string(),
                "SupportedLayers".to_string(),
            ])
        );
        assert_eq!(
            PresentationProperty::SupportedModes.variant(&backend).get::<Vec<String>>(),
            Some(vec!["windowed".to_string(), "fullscreen".to_string()])
        );
        assert_eq!(
            PresentationProperty::SupportedLayers.variant(&backend).get::<Vec<String>>(),
            Some(vec!["top".to_string(), "overlay".to_string()])
        );
        // All three stay read-only.
        for property in [
            PresentationProperty::SupportedProperties,
            PresentationProperty::SupportedModes,
            PresentationProperty::SupportedLayers,
        ] {
            assert!(!property.set(&backend, &vec!["windowed".to_string()].to_variant()));
        }
    }

    /// `watch`-driven `PropertiesChanged` on a real session bus; skipped
    /// when no bus is reachable (CI, sandboxes).
    #[test]
    fn backend_watch_emits_properties_changed() {
        let Ok(connection) = bus_get_sync(BusType::Session, None::<&Cancellable>) else {
            return;
        };
        let mock = Rc::new(MockBackend::default());
        let backend: Rc<dyn PresentationBackend> = mock.clone();
        mock.set_exclusive_zone(ExclusiveZone::try_from(24).expect("24 is a valid exclusive zone"));

        let mut forwarding = SignalForwarding::new(&connection, BackendSource::new(&backend));
        forwarding.watch_fn(|notify| backend.watch(notify), |_| true);

        let seen = Rc::new(Cell::new(false));
        let check = seen.clone();
        let _subscription = connection.subscribe_to_signal(
            None::<&str>,
            Some(PROPERTIES_INTERFACE),
            Some(SIGNAL_PROPERTIES_CHANGED),
            Some(OBJECT_PATH),
            None,
            gio::DBusSignalFlags::NONE,
            move |signal| {
                let Some((_interface, changed, _invalidated)) = signal.parameters.get::<(String, HashMap<String, Variant>, Vec<String>)>() else {
                    return;
                };
                check.set(changed.contains_key("ExclusiveZone"));
            },
        );

        mock.fire(property_name::EXCLUSIVE_ZONE);

        // The 200 ms settle window plus the bus round-trip: poll the
        // default main context until the signal lands.
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline && !seen.get() {
            MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(seen.get(), "PropertiesChanged with ExclusiveZone was not emitted");
        assert_eq!(
            BackendSource::new(&backend)
                .variant_of(&PresentationProperty::ExclusiveZone)
                .and_then(|v| v.get::<i32>()),
            Some(24)
        );
    }
}
