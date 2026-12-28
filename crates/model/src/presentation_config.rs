use crate::ExclusiveZone;
use crate::PresentationProperty;
use crate::env;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_layer::Anchors;
use smearor_commons_layer::DisplayMode;
use smearor_commons_layer::KeyboardInteractivity;
use smearor_commons_layer::Margins;
use smearor_commons_layer::SmearorLayer;

/// Spawn-time surface presentation injected through
/// `IO_SMEAROR_PRESENTATION_*` environment variables - the
/// desired-state seed for the `io.smearor.Presentation1` contract
/// (smearor-presentation).
///
/// The writable contract properties - `mode`/`layer`/`exclusive_zone`
/// plus the layer-shell surface geometry `anchors`/`margins`/
/// `keyboard_interactivity`/`on_all_workspaces` - become env pairs;
/// the read-only `IsLayer`/`Namespace` live state belongs to
/// [`PresentationReport`] instead. `None` leaves the matching
/// variable absent, so the child keeps its own default.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[must_use]
pub struct PresentationConfig {
    /// `Mode` - `windowed`, `fullscreen` or `layer`.
    pub mode: Option<DisplayMode>,

    /// `Layer` - the layer-shell level; only meaningful when `mode`
    /// (or the live surface kind) is `layer`.
    pub layer: Option<SmearorLayer>,

    /// `ExclusiveZone` - pixels reserved along the surface edges;
    /// [`crate::property::EXCLUSIVE_ZONE_AUTO`] asks for the automatic
    /// zone.
    pub exclusive_zone: Option<ExclusiveZone>,

    /// `Anchors` - the edges the layer surface docks to; the empty
    /// set leaves it free-floating.
    pub anchors: Option<Anchors>,

    /// `Margins` - per-edge pixel offsets; absent edges keep `0`.
    pub margins: Option<Margins>,

    /// `KeyboardInteractivity` - whether and how the layer surface
    /// takes keyboard focus.
    pub keyboard_interactivity: Option<KeyboardInteractivity>,

    /// `OnAllWorkspaces` - the desired all-workspaces pick; inherent
    /// on layer surfaces, desired-only on toplevels.
    pub on_all_workspaces: Option<bool>,
}

impl PresentationConfig {
    /// The `(env name, value)` pairs to inject at spawn - one pair per
    /// writable property.
    pub fn env_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(mode) = self.mode {
            pairs.push((env::IO_SMEAROR_PRESENTATION_MODE, mode.to_string()));
        }
        if let Some(layer) = self.layer {
            pairs.push((env::IO_SMEAROR_PRESENTATION_LAYER, layer.wire_name().to_string()));
        }
        if let Some(zone) = self.exclusive_zone {
            pairs.push((env::IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE, zone.to_string()));
        }
        if let Some(anchors) = &self.anchors {
            pairs.push((env::IO_SMEAROR_PRESENTATION_ANCHORS, anchors.to_string()));
        }
        if let Some(margins) = &self.margins {
            pairs.push((env::IO_SMEAROR_PRESENTATION_MARGINS, margins.to_string()));
        }
        if let Some(mode) = self.keyboard_interactivity {
            pairs.push((env::IO_SMEAROR_PRESENTATION_KEYBOARD_INTERACTIVITY, mode.to_string()));
        }
        if let Some(on_all_workspaces) = self.on_all_workspaces {
            pairs.push((env::IO_SMEAROR_PRESENTATION_ON_ALL_WORKSPACES, on_all_workspaces.to_string()));
        }
        pairs
    }

    /// Applies one writable `io.smearor.Presentation1` property - the
    /// typed inverse of [`Self::env_pairs`]. Read-only `IsLayer`/
    /// `Namespace` variants are live state and ignored here; they
    /// belong to [`PresentationReport::apply`].
    pub fn apply(&mut self, property: PresentationProperty) {
        match property {
            PresentationProperty::Mode(mode) => self.mode = Some(mode),
            PresentationProperty::Layer(layer) => self.layer = Some(layer),
            PresentationProperty::ExclusiveZone(zone) => self.exclusive_zone = Some(zone),
            PresentationProperty::Anchors(anchors) => self.anchors = Some(anchors),
            PresentationProperty::Margins(margins) => self.margins = Some(margins),
            PresentationProperty::KeyboardInteractivity(mode) => self.keyboard_interactivity = Some(mode),
            PresentationProperty::OnAllWorkspaces(on_all_workspaces) => self.on_all_workspaces = Some(on_all_workspaces),
            PresentationProperty::IsLayer(_)
            | PresentationProperty::Namespace(_)
            | PresentationProperty::SupportedProperties(_)
            | PresentationProperty::SupportedModes(_)
            | PresentationProperty::SupportedLayers(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::property::MODE;
    use smearor_commons_contract::DBusProperty;
    use smearor_commons_geometry::Pixels;

    #[test]
    fn test_env_pairs_empty() {
        assert!(PresentationConfig::default().env_pairs().is_empty());
    }

    #[test]
    fn test_env_pairs_writable_only() {
        let config = PresentationConfig {
            mode: Some(DisplayMode::Layer),
            layer: Some(SmearorLayer::Top),
            exclusive_zone: Some(ExclusiveZone::Pixels(Pixels::new(24))),
            ..Default::default()
        };
        assert_eq!(
            config.env_pairs(),
            vec![
                ("IO_SMEAROR_PRESENTATION_MODE", "layer".to_string()),
                ("IO_SMEAROR_PRESENTATION_LAYER", "top".to_string()),
                ("IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE", "24".to_string()),
            ]
        );
    }

    /// `apply` round-trips with the contract's wire codec: writable
    /// properties land on the desired fields, read-only ones are
    /// ignored.
    #[test]
    fn test_apply() {
        let mut config = PresentationConfig::default();
        config.apply(PresentationProperty::from_wire(&MODE, "fullscreen").expect("parses"));
        assert_eq!(config.mode, Some(DisplayMode::Fullscreen));
        config.apply(PresentationProperty::ExclusiveZone(ExclusiveZone::Auto));
        assert_eq!(config.exclusive_zone, Some(ExclusiveZone::Auto));
        config.apply(PresentationProperty::IsLayer(true));
        assert_eq!(config.mode, Some(DisplayMode::Fullscreen));
    }

    #[test]
    fn test_serde_field_names() {
        let config: PresentationConfig = serde_json::from_str(r#"{"mode":"layer","layer":"top","exclusiveZone":32}"#).unwrap_or_default();
        assert_eq!(config.mode, Some(DisplayMode::Layer));
        assert_eq!(config.layer, Some(SmearorLayer::Top));
        assert_eq!(config.exclusive_zone, Some(ExclusiveZone::Pixels(Pixels::new(32))));
    }
}
