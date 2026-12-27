//! Well-known names of the `io.smearor.Presentation1` D-Bus contract.

/// D-Bus interface every smearor-integrated application may implement.
pub const INTERFACE_NAME: &str = "io.smearor.Presentation1";

/// Object path the interface is served at, below the application's own
/// well-known bus name.
pub const OBJECT_PATH: &str = "/io/smearor/Presentation";

/// Prefix shared by all `io.smearor.Presentation1` environment
/// variables - the interface name uppercased. One variable per
/// writable property; see `io.smearor.Presentation1.xml` for the
/// property names.
pub const ENV_PREFIX: &str = "IO_SMEAROR_PRESENTATION";

/// The introspection XML of `io.smearor.Presentation1`.
pub(crate) const INTERFACE_XML: &str = include_str!("io.smearor.Presentation1.xml");

#[cfg(test)]
mod tests {
    use super::INTERFACE_NAME;
    use super::INTERFACE_XML;
    use crate::method::PresentationMethod;
    use crate::property::PresentationProperty;
    use gtk4::gio::DBusNodeInfo;
    use std::str::FromStr;

    #[test]
    fn interface_xml_parses_and_contains_presentation1() {
        let node = DBusNodeInfo::for_xml(INTERFACE_XML).expect("interface XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Presentation1 must exist");
        assert_eq!(interface.name(), INTERFACE_NAME);
        for method in ["SetMode", "GetMode", "GetIsLayer"] {
            assert!(interface.lookup_method(method).is_some(), "missing method {method}");
        }
        assert!(interface.lookup_property("ExclusiveZone").is_some());
    }

    /// Guards the XML <-> enum contract: every property must be declared
    /// together with its `Get` method; writable ones need the `Set` pair
    /// and read-only ones must not declare one. gio exposes only
    /// `lookup_*`, so the check walks the enum side.
    #[test]
    fn declared_names_match_the_dispatch_enums() {
        let node = DBusNodeInfo::for_xml(INTERFACE_XML).expect("interface XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Presentation1 must exist");
        for property in PresentationProperty::ALL {
            let name = property.dbus_name();
            assert!(interface.lookup_property(name.as_str()).is_some(), "missing property {name}");
            let getter = format!("Get{name}");
            assert!(interface.lookup_method(&getter).is_some(), "missing method {getter}");
            let setter = format!("Set{name}");
            if property.is_writable() {
                assert!(interface.lookup_method(&setter).is_some(), "missing method {setter}");
            } else {
                assert!(interface.lookup_method(&setter).is_none(), "read-only property declares {setter}");
            }
        }
        // And the other direction: the declared names the service will
        // actually see must parse.
        for method in ["SetMode", "GetMode", "SetLayer", "GetExclusiveZone", "GetIsLayer", "GetNamespace"] {
            assert!(PresentationMethod::from_str(method).is_ok(), "declared method {method} does not parse");
        }
    }
}
