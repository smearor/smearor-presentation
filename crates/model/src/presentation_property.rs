use crate::InvalidPresentationProperty;
use crate::property;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::SmearorLayer;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// One `io.smearor.Presentation1` property together with its value -
/// the typed counterpart of the `(property-name, value)` pairs
/// carried by `Properties.GetAll`/`Set` and `a{sv}` reports.
///
/// [`PresentationProperty::dbus_name`] maps to the interface's D-Bus
/// name, [`Display`] renders the value's wire-string form (the same
/// spelling `IO_SMEAROR_PRESENTATION_*` consumers accept);
/// [`PresentationProperty::from_wire`] is the fallible inverse.
/// Adding a contract property is a compile error in every `match`
/// over this enum - there is no stringly-typed fallback path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum PresentationProperty {
    /// `Mode` (s) - the desired surface mode.
    Mode(DisplayMode),
    /// `Layer` (s) - the desired layer-shell level.
    Layer(SmearorLayer),
    /// `ExclusiveZone` (i) - pixels reserved along the surface edges;
    /// [`property::EXCLUSIVE_ZONE_AUTO`] asks for the automatic zone.
    ExclusiveZone(i32),
    /// `IsLayer` (b) - read-only: the live surface is a layer surface.
    IsLayer(bool),
    /// `Namespace` (s) - read-only: the layer-shell namespace.
    Namespace(String),
}

impl PresentationProperty {
    /// The property's D-Bus name on `io.smearor.Presentation1`.
    pub fn dbus_name(&self) -> &'static str {
        match self {
            Self::Mode(_) => property::MODE,
            Self::Layer(_) => property::LAYER,
            Self::ExclusiveZone(_) => property::EXCLUSIVE_ZONE,
            Self::IsLayer(_) => property::IS_LAYER,
            Self::Namespace(_) => property::NAMESPACE,
        }
    }

    /// Whether the property accepts writes - `IsLayer` and `Namespace`
    /// describe the live surface and are read-only.
    pub fn is_writable(&self) -> bool {
        match self {
            Self::Mode(_) | Self::Layer(_) | Self::ExclusiveZone(_) => true,
            Self::IsLayer(_) | Self::Namespace(_) => false,
        }
    }

    /// Parses a `property`/`value` pair into the typed property - the
    /// inverse of [`Self::dbus_name`] + [`Display`]. Integers parse
    /// base-10, enum values take their wire names case-insensitively.
    pub fn from_wire(
        property_name: &str,
        value: &str,
    ) -> Result<Self, InvalidPresentationProperty> {
        let invalid = |name: &'static str| InvalidPresentationProperty::InvalidValue {
            property: name,
            value: value.to_string(),
        };
        match property_name {
            property::MODE => DisplayMode::from_str(value)
                .map(Self::Mode)
                .map_err(|_| invalid(property::MODE)),
            property::LAYER => SmearorLayer::from_str(value)
                .map(Self::Layer)
                .map_err(|_| invalid(property::LAYER)),
            property::EXCLUSIVE_ZONE => value
                .parse::<i32>()
                .map(Self::ExclusiveZone)
                .map_err(|_| invalid(property::EXCLUSIVE_ZONE)),
            property::IS_LAYER => parse_flag(value)
                .map(Self::IsLayer)
                .ok_or_else(|| invalid(property::IS_LAYER)),
            property::NAMESPACE => Ok(Self::Namespace(value.to_string())),
            _ => Err(InvalidPresentationProperty::UnknownName(
                property_name.to_string(),
            )),
        }
    }
}

impl Display for PresentationProperty {
    /// The value's wire-string form - the same spelling
    /// `IO_SMEAROR_PRESENTATION_*` consumers accept.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Mode(mode) => mode.fmt(f),
            Self::Layer(layer) => layer.wire_name().fmt(f),
            Self::ExclusiveZone(zone) => zone.fmt(f),
            Self::IsLayer(is_layer) => is_layer.fmt(f),
            Self::Namespace(namespace) => namespace.fmt(f),
        }
    }
}

/// The boolean spellings `io.smearor.*` consumers accept:
/// `true`/`false`, `1`/`0`, `on`/`off`, case-insensitive.
fn parse_flag(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "on" => Some(true),
        "false" | "0" | "off" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `dbus_name`/`Display` round-trip through `from_wire`.
    #[test]
    fn test_from_wire_round_trip() {
        for property in [
            PresentationProperty::Mode(DisplayMode::Layer),
            PresentationProperty::Layer(SmearorLayer::Overlay),
            PresentationProperty::ExclusiveZone(-1),
            PresentationProperty::IsLayer(true),
            PresentationProperty::Namespace("photo-book".to_string()),
        ] {
            let parsed =
                PresentationProperty::from_wire(property.dbus_name(), &property.to_string())
                    .expect("parses");
            assert_eq!(parsed, property);
        }
    }

    /// Unknown names and malformed values are rejected distinctly.
    #[test]
    fn test_from_wire_rejects() {
        assert_eq!(
            PresentationProperty::from_wire("NoSuchProperty", "x"),
            Err(InvalidPresentationProperty::UnknownName(
                "NoSuchProperty".to_string()
            ))
        );
        assert_eq!(
            PresentationProperty::from_wire("Mode", "tiled"),
            Err(InvalidPresentationProperty::InvalidValue {
                property: "Mode",
                value: "tiled".to_string()
            })
        );
        assert_eq!(
            PresentationProperty::from_wire("ExclusiveZone", "far"),
            Err(InvalidPresentationProperty::InvalidValue {
                property: "ExclusiveZone",
                value: "far".to_string()
            })
        );
    }

    /// Only the read-only properties refuse writes.
    #[test]
    fn writability() {
        assert!(PresentationProperty::Mode(DisplayMode::Windowed).is_writable());
        assert!(!PresentationProperty::IsLayer(false).is_writable());
        assert!(!PresentationProperty::Namespace("x".to_string()).is_writable());
    }
}
