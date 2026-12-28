use crate::names::INTERFACE_NAME;
use crate::names::OBJECT_PATH;
use crate::unknown_property::UnknownProperty;
use glib::Variant;
use glib::prelude::*;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::DBusPropertyName;
use smearor_commons_contract::PspecName;
use smearor_commons_daemon::glib_forward::Contract;
use smearor_commons_geometry::Pixels;
use smearor_commons_layer::AnchorEdge;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;
use smearor_presentation::PresentationBackend;
use smearor_presentation::property_name;
use smearor_presentation_model::ExclusiveZone;
use smearor_presentation_model::env;
use smearor_presentation_model::property;
use std::collections::BTreeMap;
use std::str::FromStr;

/// A property declared by `io.smearor.Presentation1` (see
/// `io.smearor.Presentation1.xml`). Reads and writes dispatch onto a
/// [`PresentationBackend`] - a `SmearorPresentation` or an
/// engine-side implementation; the backend's
/// [`PresentationCapabilities`](smearor_presentation_model::PresentationCapabilities)
/// gate which properties get declared.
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
    /// `Anchors` (as, readwrite) - the edges the layer surface docks
    /// to; the empty set leaves it free-floating.
    Anchors,
    /// `Margins` (a{si}, readwrite) - per-edge pixel offsets.
    Margins,
    /// `KeyboardInteractivity` (s, readwrite) - the layer-shell
    /// keyboard mode.
    KeyboardInteractivity,
    /// `OnAllWorkspaces` (b, readwrite) - the desired all-workspaces
    /// pick.
    OnAllWorkspaces,
    /// `SupportedProperties` (as, read) - the property names the
    /// backend declares.
    SupportedProperties,
    /// `SupportedModes` (as, read) - the `DisplayMode` wire names the
    /// backend's `Mode` accepts.
    SupportedModes,
    /// `SupportedLayers` (as, read) - the `SmearorLayer` wire names
    /// the backend's `Layer` accepts.
    SupportedLayers,
}

impl PresentationProperty {
    /// Every declared property - the lookup table `FromStr`,
    /// `from_pspec_name` and the XML-parity test share.
    pub(crate) const ALL: &'static [Self] = &[
        Self::Mode,
        Self::Layer,
        Self::ExclusiveZone,
        Self::IsLayer,
        Self::Namespace,
        Self::Anchors,
        Self::Margins,
        Self::KeyboardInteractivity,
        Self::OnAllWorkspaces,
        Self::SupportedProperties,
        Self::SupportedModes,
        Self::SupportedLayers,
    ];

    /// The D-Bus property name declared in the interface XML.
    pub(crate) fn dbus_name(&self) -> DBusPropertyName<'static> {
        match self {
            Self::Mode => property::MODE,
            Self::Layer => property::LAYER,
            Self::ExclusiveZone => property::EXCLUSIVE_ZONE,
            Self::IsLayer => property::IS_LAYER,
            Self::Namespace => property::NAMESPACE,
            Self::Anchors => property::ANCHORS,
            Self::Margins => property::MARGINS,
            Self::KeyboardInteractivity => property::KEYBOARD_INTERACTIVITY,
            Self::OnAllWorkspaces => property::ON_ALL_WORKSPACES,
            Self::SupportedProperties => property::SUPPORTED_PROPERTIES,
            Self::SupportedModes => property::SUPPORTED_MODES,
            Self::SupportedLayers => property::SUPPORTED_LAYERS,
        }
    }

    /// Whether `Properties.Set`/`SetX`/`IO_SMEAROR_PRESENTATION_*`
    /// injection may write the property - `false` only for the
    /// read-only live-state and meta-information properties.
    pub(crate) fn is_writable(&self) -> bool {
        !matches!(
            self,
            Self::IsLayer | Self::Namespace | Self::SupportedProperties | Self::SupportedModes | Self::SupportedLayers
        )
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
            Self::Anchors => property_name::ANCHORS,
            Self::Margins => property_name::MARGINS,
            Self::KeyboardInteractivity => property_name::KEYBOARD_INTERACTIVITY,
            Self::OnAllWorkspaces => property_name::ON_ALL_WORKSPACES,
            Self::SupportedProperties => property_name::SUPPORTED_PROPERTIES,
            Self::SupportedModes => property_name::SUPPORTED_MODES,
            Self::SupportedLayers => property_name::SUPPORTED_LAYERS,
        }
    }

    /// Environment variable the process manager injects for this
    /// property at spawn - the shared `smearor_presentation_model::env`
    /// names. The read-only live-state properties have no variable.
    pub(crate) fn env_name(&self) -> &'static str {
        match self {
            Self::Mode => env::IO_SMEAROR_PRESENTATION_MODE,
            Self::Layer => env::IO_SMEAROR_PRESENTATION_LAYER,
            Self::ExclusiveZone => env::IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE,
            Self::Anchors => env::IO_SMEAROR_PRESENTATION_ANCHORS,
            Self::Margins => env::IO_SMEAROR_PRESENTATION_MARGINS,
            Self::KeyboardInteractivity => env::IO_SMEAROR_PRESENTATION_KEYBOARD_INTERACTIVITY,
            Self::OnAllWorkspaces => env::IO_SMEAROR_PRESENTATION_ON_ALL_WORKSPACES,
            Self::IsLayer | Self::Namespace | Self::SupportedProperties | Self::SupportedModes | Self::SupportedLayers => "",
        }
    }

    /// Parses a `IO_SMEAROR_PRESENTATION_*` environment value into
    /// the variant `Self::set` consumes; `None` for unparsable input
    /// and for the read-only properties. `Anchors` takes
    /// `top;bottom;left`, `Margins` `top=12;left=0` - an empty value
    /// clears the set/map.
    pub(crate) fn parse_env(&self, raw: &str) -> Option<Variant> {
        Some(match self {
            Self::Mode => DisplayMode::from_str(raw).ok()?.wire_name().to_variant(),
            Self::Layer => SmearorLayer::from_str(raw).ok()?.wire_name().to_variant(),
            Self::ExclusiveZone => raw.parse::<i32>().ok()?.to_variant(),
            Self::IsLayer | Self::Namespace | Self::SupportedProperties | Self::SupportedModes | Self::SupportedLayers => return None,
            Self::Anchors => anchors_wire_names(&Anchors::from_str(raw).ok()?).to_variant(),
            Self::Margins => margins_wire_map(&Margins::from_str(raw).ok()?).to_variant(),
            Self::KeyboardInteractivity => KeyboardInteractivity::from_str(raw).ok()?.wire_name().to_variant(),
            Self::OnAllWorkspaces => parse_flag(raw)?.to_variant(),
        })
    }

    /// Current value as a D-Bus variant, read live from `backend` -
    /// the shared dispatch for `Get`, `GetAll` and `PropertiesChanged`
    /// (as [`BackendSource`](crate::backend_source::BackendSource)'s
    /// `ContractSource` impl).
    pub(crate) fn variant(&self, backend: &dyn PresentationBackend) -> Variant {
        match self {
            Self::Mode => backend.mode().wire_name().to_variant(),
            Self::Layer => backend.layer().wire_name().to_variant(),
            Self::ExclusiveZone => backend.exclusive_zone().as_i32().to_variant(),
            Self::IsLayer => backend.is_layer().to_variant(),
            Self::Namespace => backend.namespace().to_variant(),
            Self::Anchors => anchors_wire_names(&backend.anchors()).to_variant(),
            Self::Margins => margins_wire_map(&backend.margins()).to_variant(),
            Self::KeyboardInteractivity => backend.keyboard_interactivity().wire_name().to_variant(),
            Self::OnAllWorkspaces => backend.on_all_workspaces().to_variant(),
            Self::SupportedProperties => backend
                .capabilities()
                .supported_properties()
                .map(|name| name.as_str().to_string())
                .collect::<Vec<_>>()
                .to_variant(),
            Self::SupportedModes => backend
                .supported_modes()
                .iter()
                .map(|mode| mode.wire_name().to_string())
                .collect::<Vec<_>>()
                .to_variant(),
            Self::SupportedLayers => backend
                .supported_layers()
                .iter()
                .map(|layer| layer.wire_name().to_string())
                .collect::<Vec<_>>()
                .to_variant(),
        }
    }

    /// Applies a `org.freedesktop.DBus.Properties.Set` call to
    /// `backend`; `false` when the property is read-only
    /// (`IsLayer`/`Namespace`, the `Supported*` meta-information), the
    /// backend does not declare it, the variant does not match the
    /// declared type, or the value lies outside the declared domain
    /// (`Mode` outside `supported_modes`, `Layer` outside
    /// `supported_layers`) - gio reports `InvalidArgs` to the caller.
    pub(crate) fn set(&self, backend: &dyn PresentationBackend, value: &Variant) -> bool {
        if !backend.capabilities().supports_property(self.dbus_name()) {
            return false;
        }
        match self {
            Self::IsLayer | Self::Namespace | Self::SupportedProperties | Self::SupportedModes | Self::SupportedLayers => false,
            Self::Mode => value.get::<String>().is_some_and(|v| {
                let Ok(mode) = DisplayMode::from_str(&v) else {
                    return false;
                };
                if !backend.supported_modes().contains(&mode) {
                    return false;
                }
                backend.set_mode(mode);
                true
            }),
            Self::Layer => value.get::<String>().is_some_and(|v| {
                let Ok(layer) = SmearorLayer::from_str(&v) else {
                    return false;
                };
                if !backend.supported_layers().contains(&layer) {
                    return false;
                }
                backend.set_layer(layer);
                true
            }),
            Self::ExclusiveZone => value.get::<i32>().is_some_and(|v| {
                let Ok(zone) = ExclusiveZone::try_from(v) else {
                    return false;
                };
                backend.set_exclusive_zone(zone);
                true
            }),
            Self::Anchors => value.get::<Vec<String>>().is_some_and(|names| {
                let Ok(anchors) = names.iter().map(|name| AnchorEdge::from_str(name)).collect::<Result<Vec<_>, _>>() else {
                    return false;
                };
                backend.set_anchors(Anchors::from(anchors));
                true
            }),
            Self::Margins => value.get::<BTreeMap<String, i32>>().is_some_and(|map| {
                let Ok(map) = map
                    .iter()
                    .map(|(edge, pixels)| AnchorEdge::from_str(edge).map(|edge| (edge, Pixels::new(*pixels))))
                    .collect::<Result<BTreeMap<_, _>, _>>()
                else {
                    return false;
                };
                backend.set_margins(Margins::from(map));
                true
            }),
            Self::KeyboardInteractivity => value.get::<String>().is_some_and(|v| {
                let Ok(mode) = KeyboardInteractivity::from_str(&v) else {
                    return false;
                };
                backend.set_keyboard_interactivity(mode);
                true
            }),
            Self::OnAllWorkspaces => value.get::<bool>().is_some_and(|v| {
                backend.set_on_all_workspaces(v);
                true
            }),
        }
    }
}

/// The `as` wire form of an [`Anchors`] set - the edges' wire names
/// in declaration order.
fn anchors_wire_names(anchors: &Anchors) -> Vec<String> {
    anchors.as_slice().iter().map(|edge| edge.wire_name().to_string()).collect()
}

/// The `a{si}` wire form of a [`Margins`] map - edge wire name to
/// pixels.
fn margins_wire_map(margins: &Margins) -> BTreeMap<String, i32> {
    margins.as_map().iter().map(|(edge, pixels)| (edge.wire_name().to_string(), pixels.0)).collect()
}

/// The boolean spellings `io.smearor.*` env values accept:
/// `true`/`1`/`on`, `false`/`0`/`off`, case-insensitive.
fn parse_flag(raw: &str) -> Option<bool> {
    match raw.to_ascii_lowercase().as_str() {
        "true" | "1" | "on" => Some(true),
        "false" | "0" | "off" => Some(false),
        _ => None,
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
        assert_eq!(PresentationProperty::from_str("Anchors"), Ok(PresentationProperty::Anchors));
        assert_eq!(PresentationProperty::from_str("OnAllWorkspaces"), Ok(PresentationProperty::OnAllWorkspaces));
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
        assert_eq!(PresentationProperty::from_pspec_name(&PspecName::new("anchors")), Some(PresentationProperty::Anchors));
        assert_eq!(
            PresentationProperty::from_pspec_name(&PspecName::new("keyboard-interactivity")),
            Some(PresentationProperty::KeyboardInteractivity)
        );
        assert_eq!(PresentationProperty::from_pspec_name(&PspecName::new("window")), None);
    }

    #[test]
    fn read_only_properties_have_no_env_or_setter() {
        for property in [PresentationProperty::IsLayer, PresentationProperty::Namespace] {
            assert!(!property.is_writable());
            assert!(property.env_name().is_empty());
            assert!(property.parse_env("x").is_none());
        }
    }
}
