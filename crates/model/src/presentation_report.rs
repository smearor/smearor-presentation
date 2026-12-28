use crate::PresentationProperty;
use serde::Deserialize;
use serde::Serialize;

/// The read-only live mirror of `io.smearor.Presentation1` - filled
/// from `GetAll`/`Report*`/`PropertiesChanged` so consumers see the
/// effective surface state without a second probe.
///
/// [`PresentationConfig`](crate::PresentationConfig) carries the
/// writable desired state; this report carries what the live surface
/// actually is. The split keeps profiles and spawn configs free of
/// runtime state they cannot own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[must_use]
pub struct PresentationReport {
    /// `IsLayer` - the live surface is a layer-shell surface.
    pub is_layer: Option<bool>,

    /// `Namespace` - the layer-shell namespace; empty on toplevel
    /// surfaces.
    pub namespace: Option<String>,
}

impl PresentationReport {
    /// Applies one read-only `io.smearor.Presentation1` property.
    /// Writable `Mode`/`Layer`/`ExclusiveZone` variants are desired
    /// state and ignored here; they belong to
    /// [`PresentationConfig::apply`](crate::PresentationConfig::apply).
    pub fn apply(&mut self, property: PresentationProperty) {
        match property {
            PresentationProperty::IsLayer(is_layer) => self.is_layer = Some(is_layer),
            PresentationProperty::Namespace(namespace) => self.namespace = Some(namespace),
            PresentationProperty::Mode(_)
            | PresentationProperty::Layer(_)
            | PresentationProperty::ExclusiveZone(_)
            | PresentationProperty::Anchors(_)
            | PresentationProperty::Margins(_)
            | PresentationProperty::KeyboardInteractivity(_)
            | PresentationProperty::OnAllWorkspaces(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_layer::DisplayMode;

    /// `apply` fills only the mirrored live fields.
    #[test]
    fn test_apply() {
        let mut report = PresentationReport::default();
        report.apply(PresentationProperty::IsLayer(true));
        assert_eq!(report.is_layer, Some(true));
        report.apply(PresentationProperty::Namespace("dock".to_string()));
        assert_eq!(report.namespace.as_deref(), Some("dock"));
        report.apply(PresentationProperty::Mode(DisplayMode::Fullscreen));
        assert_eq!(report.is_layer, Some(true));
    }
}
