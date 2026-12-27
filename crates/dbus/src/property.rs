use crate::names::INTERFACE_NAME;
use crate::names::OBJECT_PATH;
use crate::unknown_property::UnknownProperty;
use glib::Variant;
use glib::prelude::*;
use smearor_commons_contract::DBusPropertyName;
use smearor_commons_contract::PspecName;
use smearor_commons_daemon::glib_forward::Contract;
use smearor_commons_daemon::glib_forward::GlibContract;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation::SmearorPresentation;
use smearor_presentation::property_name;
use smearor_presentation_model::env;
use smearor_presentation_model::property;
use std::str::FromStr;

/// A property declared by `io.smearor.Presentation1` (see
/// `io.smearor.Presentation1.xml`). Every variant mirrors a GObject
/// property on `SmearorPresentation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PresentationProperty {
    /// `Mode` (s, readwrite) - the desired surface mode.
    Mode,
    /// `Layer` (s, readwrite) - the desired layer-shell level.
    Layer,
    /// `ExclusiveZone` (i, readwrite) - pixels reserved along the
    /// surface edges.
    ExclusiveZone,
    /// `IsLayer` (b, read) - the live surface is a layer surface.
    IsLayer,
    /// `Namespace` (s, read) - the surface's layer-shell namespace.
    Namespace,
}

impl PresentationProperty {
    /// Every declared property - the lookup table `FromStr`,
    /// `from_pspec_name` and the XML-parity test share.
    pub(crate) const ALL: &'static [Self] = &[Self::Mode, Self::Layer, Self::ExclusiveZone, Self::IsLayer, Self::Namespace];

    /// The D-Bus property name declared in the interface XML.
    pub(crate) fn dbus_name(&self) -> DBusPropertyName<'static> {
        match self {
            Self::Mode => property::MODE,
            Self::Layer => property::LAYER,
            Self::ExclusiveZone => property::EXCLUSIVE_ZONE,
            Self::IsLayer => property::IS_LAYER,
            Self::Namespace => property::NAMESPACE,
        }
    }

    /// Whether `org.freedesktop.DBus.Properties.Set` may write the
    /// property - `IsLayer`/`Namespace` describe the live surface.
    pub(crate) fn is_writable(&self) -> bool {
        match self {
            Self::Mode | Self::Layer | Self::ExclusiveZone => true,
            Self::IsLayer | Self::Namespace => false,
        }
    }

    /// The GObject property name emitted by `notify` -
    /// `smearor_presentation::property_name`, kebab-case on
    /// `SmearorPresentation`.
    fn pspec_name(&self) -> PspecName<'static> {
        match self {
            Self::Mode => property_name::MODE,
            Self::Layer => property_name::LAYER,
            Self::ExclusiveZone => property_name::EXCLUSIVE_ZONE,
            Self::IsLayer => property_name::IS_LAYER,
            Self::Namespace => property_name::NAMESPACE,
        }
    }

    /// Environment variable the process manager injects for this
    /// property at spawn; `None` for the read-only properties.
    pub(crate) fn env_name(&self) -> Option<&'static str> {
        match self {
            Self::Mode => Some(env::IO_SMEAROR_PRESENTATION_MODE),
            Self::Layer => Some(env::IO_SMEAROR_PRESENTATION_LAYER),
            Self::ExclusiveZone => Some(env::IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE),
            Self::IsLayer | Self::Namespace => None,
        }
    }

    /// Parses a `IO_SMEAROR_PRESENTATION_*` environment value into
    /// the variant `Self::set` consumes; `None` for unparsable input
    /// and for the read-only properties.
    pub(crate) fn parse_env(&self, raw: &str) -> Option<Variant> {
        Some(match self {
            Self::Mode => DisplayMode::from_str(raw).ok()?.wire_name().to_variant(),
            Self::Layer => SmearorLayer::from_str(raw).ok()?.wire_name().to_variant(),
            Self::ExclusiveZone => raw.parse::<i32>().ok()?.to_variant(),
            Self::IsLayer | Self::Namespace => return None,
        })
    }

    /// Current value as a D-Bus variant, read from `control`.
    pub(crate) fn variant(&self, control: &SmearorPresentation) -> Variant {
        match self {
            Self::Mode => control.display_mode().wire_name().to_variant(),
            Self::Layer => control.smearor_layer().wire_name().to_variant(),
            Self::ExclusiveZone => control.exclusive_zone().to_variant(),
            Self::IsLayer => control.is_layer().to_variant(),
            Self::Namespace => control.namespace().unwrap_or_default().to_variant(),
        }
    }

    /// Applies a `org.freedesktop.DBus.Properties.Set` call to
    /// `control`; `false` when the property is read-only or the
    /// variant does not match the declared type (gio reports
    /// `InvalidArgs` to the caller).
    pub(crate) fn set(&self, control: &SmearorPresentation, value: &Variant) -> bool {
        match self {
            Self::Mode => value.get::<String>().is_some_and(|v| {
                let Ok(mode) = DisplayMode::from_str(&v) else {
                    return false;
                };
                control.set_display_mode(mode);
                true
            }),
            Self::Layer => value.get::<String>().is_some_and(|v| {
                let Ok(layer) = SmearorLayer::from_str(&v) else {
                    return false;
                };
                control.set_smearor_layer(layer);
                true
            }),
            Self::ExclusiveZone => value.get::<i32>().is_some_and(|v| {
                control.set_exclusive_zone(v);
                true
            }),
            Self::IsLayer | Self::Namespace => false,
        }
    }
}

impl Contract for PresentationProperty {
    const INTERFACE_NAME: &'static str = INTERFACE_NAME;
    const OBJECT_PATH: &'static str = OBJECT_PATH;
    const ALL: &'static [Self] = Self::ALL;

    fn dbus_name(&self) -> DBusPropertyName<'static> {
        self.dbus_name()
    }

    fn pspec_name(&self) -> PspecName<'static> {
        self.pspec_name()
    }
}

impl GlibContract<SmearorPresentation> for PresentationProperty {
    fn variant(&self, source: &SmearorPresentation) -> Variant {
        self.variant(source)
    }
}

impl FromStr for PresentationProperty {
    type Err = UnknownProperty;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|property| property.dbus_name() == name)
            .ok_or_else(|| UnknownProperty(name.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::PresentationProperty;
    use smearor_commons_contract::PspecName;
    use smearor_commons_daemon::glib_forward::Contract;
    use std::str::FromStr;

    #[test]
    fn parses_declared_property_names() {
        assert_eq!(PresentationProperty::from_str("Mode"), Ok(PresentationProperty::Mode));
        assert_eq!(PresentationProperty::from_str("IsLayer"), Ok(PresentationProperty::IsLayer));
    }

    #[test]
    fn rejects_unknown_property_names() {
        assert!(PresentationProperty::from_str("exclusive-zone").is_err());
        assert!(PresentationProperty::from_str("").is_err());
    }

    #[test]
    fn maps_notify_pspec_names() {
        assert_eq!(PresentationProperty::from_pspec_name(&PspecName::new("mode")), Some(PresentationProperty::Mode));
        assert_eq!(PresentationProperty::from_pspec_name(&PspecName::new("is-layer")), Some(PresentationProperty::IsLayer));
        assert_eq!(PresentationProperty::from_pspec_name(&PspecName::new("window")), None);
    }

    #[test]
    fn read_only_properties_have_no_env_or_setter() {
        for property in [PresentationProperty::IsLayer, PresentationProperty::Namespace] {
            assert!(!property.is_writable());
            assert!(property.env_name().is_none());
        }
    }
}
