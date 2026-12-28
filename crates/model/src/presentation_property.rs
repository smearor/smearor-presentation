use crate::ExclusiveZone;
use crate::InvalidPresentationProperty;
use crate::SupportedLayers;
use crate::SupportedModes;
use crate::SupportedProperties;
use crate::property;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_contract::DBusProperty;
use smearor_commons_contract::DBusPropertyName;
#[cfg(feature = "zbus")]
use smearor_commons_contract::DBusVariantProperty;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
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
    ExclusiveZone(ExclusiveZone),
    /// `IsLayer` (b) - read-only: the live surface is a layer surface.
    IsLayer(bool),
    /// `Namespace` (s) - read-only: the layer-shell namespace.
    Namespace(String),
    /// `Anchors` (as) - the edges the layer surface docks to; the
    /// empty set leaves the surface free-floating.
    Anchors(Anchors),
    /// `Margins` (a{si}) - per-edge pixel offsets.
    Margins(Margins),
    /// `KeyboardInteractivity` (s) - the layer-shell keyboard mode.
    KeyboardInteractivity(KeyboardInteractivity),
    /// `OnAllWorkspaces` (b) - the desired all-workspaces pick.
    OnAllWorkspaces(bool),
    /// `SupportedProperties` (as) - the property names the backend
    /// declares. Read-only meta-information.
    SupportedProperties(SupportedProperties),
    /// `SupportedModes` (as) - the `DisplayMode` wire names the
    /// backend's `Mode` accepts. Read-only meta-information.
    SupportedModes(SupportedModes),
    /// `SupportedLayers` (as) - the `SmearorLayer` wire names the
    /// backend's `Layer` accepts. Read-only meta-information.
    SupportedLayers(SupportedLayers),
}

impl DBusProperty for PresentationProperty {
    type Error = InvalidPresentationProperty;

    /// The property's D-Bus name on `io.smearor.Presentation1`.
    fn dbus_name(&self) -> DBusPropertyName<'static> {
        match self {
            Self::Mode(_) => property::MODE,
            Self::Layer(_) => property::LAYER,
            Self::ExclusiveZone(_) => property::EXCLUSIVE_ZONE,
            Self::IsLayer(_) => property::IS_LAYER,
            Self::Namespace(_) => property::NAMESPACE,
            Self::Anchors(_) => property::ANCHORS,
            Self::Margins(_) => property::MARGINS,
            Self::KeyboardInteractivity(_) => property::KEYBOARD_INTERACTIVITY,
            Self::OnAllWorkspaces(_) => property::ON_ALL_WORKSPACES,
            Self::SupportedProperties(_) => property::SUPPORTED_PROPERTIES,
            Self::SupportedModes(_) => property::SUPPORTED_MODES,
            Self::SupportedLayers(_) => property::SUPPORTED_LAYERS,
        }
    }

    /// Parses a `property`/`value` pair into the typed property - the
    /// inverse of [`Self::dbus_name`] + [`Display`]. Integers parse
    /// base-10, enum values take their wire names case-insensitively.
    fn from_wire(property_name: &DBusPropertyName<'_>, value: &str) -> Result<Self, Self::Error> {
        let invalid = |name: DBusPropertyName<'static>| InvalidPresentationProperty::InvalidValue {
            property: name,
            value: value.to_string(),
        };
        match *property_name {
            property::MODE => DisplayMode::from_str(value).map(Self::Mode).map_err(|_| invalid(property::MODE)),
            property::LAYER => SmearorLayer::from_str(value).map(Self::Layer).map_err(|_| invalid(property::LAYER)),
            property::EXCLUSIVE_ZONE => value
                .parse::<ExclusiveZone>()
                .map(Self::ExclusiveZone)
                .map_err(|_| invalid(property::EXCLUSIVE_ZONE)),
            property::IS_LAYER => parse_flag(value).map(Self::IsLayer).ok_or_else(|| invalid(property::IS_LAYER)),
            property::NAMESPACE => Ok(Self::Namespace(value.to_string())),
            property::ANCHORS => Anchors::from_str(value).map(Self::Anchors).map_err(|_| invalid(property::ANCHORS)),
            property::MARGINS => Margins::from_str(value).map(Self::Margins).map_err(|_| invalid(property::MARGINS)),
            property::KEYBOARD_INTERACTIVITY => KeyboardInteractivity::from_str(value)
                .map(Self::KeyboardInteractivity)
                .map_err(|_| invalid(property::KEYBOARD_INTERACTIVITY)),
            property::ON_ALL_WORKSPACES => parse_flag(value).map(Self::OnAllWorkspaces).ok_or_else(|| invalid(property::ON_ALL_WORKSPACES)),
            property::SUPPORTED_PROPERTIES => Ok(Self::SupportedProperties(value.parse().unwrap_or_default())),
            property::SUPPORTED_MODES => Ok(Self::SupportedModes(value.parse().unwrap_or_default())),
            property::SUPPORTED_LAYERS => Ok(Self::SupportedLayers(value.parse().unwrap_or_default())),
            _ => Err(InvalidPresentationProperty::UnknownName(property_name.as_str().to_string())),
        }
    }
}

impl PresentationProperty {
    /// Whether the property accepts writes - `IsLayer` and `Namespace`
    /// describe the live surface and are read-only.
    pub fn is_writable(&self) -> bool {
        match self {
            Self::Mode(_)
            | Self::Layer(_)
            | Self::ExclusiveZone(_)
            | Self::Anchors(_)
            | Self::Margins(_)
            | Self::KeyboardInteractivity(_)
            | Self::OnAllWorkspaces(_) => true,
            Self::IsLayer(_) | Self::Namespace(_) | Self::SupportedProperties(_) | Self::SupportedModes(_) | Self::SupportedLayers(_) => false,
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
            Self::Anchors(anchors) => anchors.fmt(f),
            Self::Margins(margins) => margins.fmt(f),
            Self::KeyboardInteractivity(mode) => mode.fmt(f),
            Self::OnAllWorkspaces(on_all_workspaces) => on_all_workspaces.fmt(f),
            Self::SupportedProperties(names) => names.fmt(f),
            Self::SupportedModes(modes) => modes.fmt(f),
            Self::SupportedLayers(layers) => layers.fmt(f),
        }
    }
}

#[cfg(feature = "zbus")]
impl DBusVariantProperty for PresentationProperty {
    /// Decodes a `GetAll`/`PropertiesChanged` `(name, value)` pair
    /// into the typed variant - the `OwnedVariant` counterpart of
    /// [`Self::from_wire`]; unknown names and undecodable values yield
    /// `None`.
    fn from_variant(name: &DBusPropertyName<'_>, value: &zbus::OwnedVariant) -> Option<Self> {
        use smearor_commons_dbus::VariantExt;
        Some(match *name {
            property::MODE => Self::Mode(value.parsed()?),
            property::LAYER => Self::Layer(value.parsed()?),
            property::EXCLUSIVE_ZONE => Self::ExclusiveZone(ExclusiveZone::try_from(value).ok()?),
            property::IS_LAYER => Self::IsLayer(value.flag()?),
            property::NAMESPACE => Self::Namespace(value.text()?),
            property::ANCHORS => Self::Anchors(Anchors::try_from(value).ok()?),
            property::MARGINS => Self::Margins(Margins::try_from(value).ok()?),
            property::KEYBOARD_INTERACTIVITY => Self::KeyboardInteractivity(value.parsed()?),
            property::ON_ALL_WORKSPACES => Self::OnAllWorkspaces(value.flag()?),
            property::SUPPORTED_PROPERTIES => Self::SupportedProperties(SupportedProperties::try_from(value).ok()?),
            property::SUPPORTED_MODES => Self::SupportedModes(SupportedModes::try_from(value).ok()?),
            property::SUPPORTED_LAYERS => Self::SupportedLayers(SupportedLayers::try_from(value).ok()?),
            _ => return None,
        })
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
            PresentationProperty::ExclusiveZone(ExclusiveZone::DontCare),
            PresentationProperty::IsLayer(true),
            PresentationProperty::Namespace("photo-book".to_string()),
        ] {
            let parsed = PresentationProperty::from_wire(&property.dbus_name(), &property.to_string()).expect("parses");
            assert_eq!(parsed, property);
        }
    }

    /// Unknown names and malformed values are rejected distinctly.
    #[test]
    fn test_from_wire_rejects() {
        assert_eq!(
            PresentationProperty::from_wire(&DBusPropertyName::new("NoSuchProperty"), "x"),
            Err(InvalidPresentationProperty::UnknownName("NoSuchProperty".to_string()))
        );
        assert_eq!(
            PresentationProperty::from_wire(&property::MODE, "tiled"),
            Err(InvalidPresentationProperty::InvalidValue {
                property: property::MODE,
                value: "tiled".to_string()
            })
        );
        assert_eq!(
            PresentationProperty::from_wire(&property::EXCLUSIVE_ZONE, "far"),
            Err(InvalidPresentationProperty::InvalidValue {
                property: property::EXCLUSIVE_ZONE,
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
