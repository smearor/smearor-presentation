use crate::property::PresentationProperty;
use smearor_presentation::SmearorPresentation;
use std::env;
use tracing::warn;

/// Control configuration the process manager injects at spawn
/// through `IO_SMEAROR_PRESENTATION_*` environment variables.
///
/// One variable per writable `io.smearor.Presentation1` property -
/// the property's D-Bus name in `SCREAMING_SNAKE_CASE` below
/// [`ENV_PREFIX`](crate::names::ENV_PREFIX):
///
/// | Variable                                  | Format                                        |
/// |-------------------------------------------|-----------------------------------------------|
/// | `IO_SMEAROR_PRESENTATION_MODE`            | `windowed`/`fullscreen`/`layer`               |
/// | `IO_SMEAROR_PRESENTATION_LAYER`           | `background`/`bottom`/`top`/`overlay`         |
/// | `IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE`  | `i32` pixels; `-1` dont-care, `-2` auto       |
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
            .filter_map(|property| {
                property
                    .env_name()
                    .and_then(|name| lookup(name).map(|raw| (*property, raw)))
            })
            .collect();
        Self { values }
    }

    /// Whether any `IO_SMEAROR_PRESENTATION_*` variable was set.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Applies every collected value to `control` through the
    /// property's setter - the same path a D-Bus `Properties.Set`
    /// takes. Unparsable values are dropped with a warning.
    pub fn apply(&self, control: &SmearorPresentation) {
        for (property, raw) in &self.values {
            let Some(variant) = property.parse_env(raw) else {
                warn!(
                    property = property.dbus_name(),
                    value = raw,
                    "ignoring unparsable presentation env override"
                );
                continue;
            };
            property.set(control, &variant);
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
        ];
        for (env_name, raw) in samples {
            let property = PresentationProperty::ALL
                .iter()
                .find(|property| property.env_name() == Some(env_name))
                .unwrap_or_else(|| panic!("no property for {env_name}"));
            assert!(
                property.parse_env(raw).is_some(),
                "{env_name}={raw} failed to parse"
            );
        }
        assert!(PresentationProperty::Mode.parse_env("tiled").is_none());
        assert!(
            PresentationProperty::ExclusiveZone
                .parse_env("far")
                .is_none()
        );
    }

    #[test]
    fn env_names_share_the_prefix() {
        for property in PresentationProperty::ALL {
            if let Some(name) = property.env_name() {
                assert!(name.starts_with(ENV_PREFIX));
            }
        }
    }
}
