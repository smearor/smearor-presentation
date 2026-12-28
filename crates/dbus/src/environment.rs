use crate::property::PresentationProperty;
use smearor_presentation::PresentationBackend;
use std::env;
use tracing::warn;

/// Control configuration the process manager injects at spawn
/// through `IO_SMEAROR_PRESENTATION_*` environment variables.
///
/// One variable per writable `io.smearor.Presentation1` property -
/// the property's D-Bus name in `SCREAMING_SNAKE_CASE` below
/// [`ENV_PREFIX`](crate::names::ENV_PREFIX):
///
/// | Variable                                          | Format                                        |
/// |---------------------------------------------------|-----------------------------------------------|
/// | `IO_SMEAROR_PRESENTATION_MODE`                    | `windowed`/`fullscreen`/`layer`               |
/// | `IO_SMEAROR_PRESENTATION_LAYER`                   | `background`/`bottom`/`top`/`overlay`         |
/// | `IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE`          | `i32` pixels; `-1` dont-care, `-2` auto       |
/// | `IO_SMEAROR_PRESENTATION_ANCHORS`                 | `top;bottom;left`; empty = free-floating      |
/// | `IO_SMEAROR_PRESENTATION_MARGINS`                 | `top=12;left=0`                               |
/// | `IO_SMEAROR_PRESENTATION_KEYBOARD_INTERACTIVITY`  | `none`/`exclusive`/`on-demand`                |
/// | `IO_SMEAROR_PRESENTATION_ON_ALL_WORKSPACES`       | `true`/`1`/`on`, `false`/`0`/`off`            |
pub struct EnvironmentOverrides {
    /// Collected `(property, raw value)` pairs, in
    /// `PresentationProperty::ALL` order - absent variables stay
    /// absent.
    values: Vec<(PresentationProperty, String)>,
}

impl EnvironmentOverrides {
    /// Collects every `IO_SMEAROR_PRESENTATION_*` variable present
    /// in the process environment.
    pub fn from_env() -> Self {
        Self::from_lookup(|name| env::var(name).ok())
    }

    /// Collects via `lookup`; `from_env`'s testable core.
    fn from_lookup(lookup: impl Fn(&'static str) -> Option<String>) -> Self {
        let values = PresentationProperty::ALL
            .iter()
            .filter(|property| property.is_writable())
            .filter_map(|property| lookup(property.env_name()).map(|raw| (*property, raw)))
            .collect();
        Self { values }
    }

    /// Whether any `IO_SMEAROR_PRESENTATION_*` variable was set.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Applies every collected value to `backend` through the
    /// property's setter - the same path a D-Bus `Properties.Set`
    /// takes. Unparsable values are dropped with a warning.
    pub fn apply(&self, backend: &dyn PresentationBackend) {
        for (property, raw) in &self.values {
            let Some(variant) = property.parse_env(raw) else {
                warn!(property = property.dbus_name().as_str(), value = raw, "ignoring unparsable presentation env override");
                continue;
            };
            property.set(backend, &variant);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EnvironmentOverrides;
    use crate::names::ENV_PREFIX;
    use crate::property::PresentationProperty;
    use std::collections::HashMap;

    #[test]
    fn collects_only_present_variables() {
        let mut env = HashMap::new();
        env.insert("IO_SMEAROR_PRESENTATION_MODE", "layer".to_string());
        env.insert("IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE", "0".to_string());
        let overrides = EnvironmentOverrides::from_lookup(|name| env.get(name).cloned());
        assert_eq!(overrides.values.len(), 2);
        assert_eq!(overrides.values[0].0, PresentationProperty::Mode);
        assert_eq!(overrides.values[1].0, PresentationProperty::ExclusiveZone);
    }

    #[test]
    fn empty_when_nothing_is_set() {
        let overrides = EnvironmentOverrides::from_lookup(|_| None);
        assert!(overrides.is_empty());
    }

    #[test]
    fn parses_all_property_formats() {
        let samples: &[(&str, &str)] = &[
            ("IO_SMEAROR_PRESENTATION_MODE", "LAYER"),
            ("IO_SMEAROR_PRESENTATION_LAYER", "Overlay"),
            ("IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE", "-2"),
            ("IO_SMEAROR_PRESENTATION_ANCHORS", "Top;Left"),
            ("IO_SMEAROR_PRESENTATION_ANCHORS", ""),
            ("IO_SMEAROR_PRESENTATION_MARGINS", "top=12;left=0"),
            ("IO_SMEAROR_PRESENTATION_KEYBOARD_INTERACTIVITY", "On-Demand"),
            ("IO_SMEAROR_PRESENTATION_ON_ALL_WORKSPACES", "1"),
        ];
        for (env_name, raw) in samples {
            let property = PresentationProperty::ALL
                .iter()
                .find(|property| property.env_name() == *env_name)
                .unwrap_or_else(|| panic!("no property for {env_name}"));
            assert!(property.parse_env(raw).is_some(), "{env_name}={raw} failed to parse");
        }
        assert!(PresentationProperty::Mode.parse_env("tiled").is_none());
        assert!(PresentationProperty::ExclusiveZone.parse_env("far").is_none());
        assert!(PresentationProperty::Anchors.parse_env("corner").is_none());
        assert!(PresentationProperty::Margins.parse_env("top=far").is_none());
        assert!(PresentationProperty::OnAllWorkspaces.parse_env("maybe").is_none());
    }

    #[test]
    fn env_names_share_the_prefix() {
        for property in PresentationProperty::ALL.iter().filter(|property| property.is_writable()) {
            assert!(property.env_name().starts_with(ENV_PREFIX));
        }
    }
}
