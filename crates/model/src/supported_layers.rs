use serde::Deserialize;
use serde::Serialize;
use smearor_commons_layer::SmearorLayer;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

/// The `SmearorLayer`s a backend accepts for `Layer` - the payload
/// of the `SupportedLayers` meta-property (`as` of wire names),
/// reported by `PresentationBackend::supported_layers`.
///
/// Read-only meta-information: no `IO_SMEAROR_PRESENTATION_*`
/// variable exists - the `;`-joined `Display`/`FromStr` form exists
/// for the `from_wire` string codec only. Unknown wire names are
/// dropped on decode.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SupportedLayers(Vec<SmearorLayer>);

impl SupportedLayers {
    /// The layer list as a slice.
    pub fn as_slice(&self) -> &[SmearorLayer] {
        &self.0
    }

    /// Consumes the wrapper into the layer list.
    pub fn into_vec(self) -> Vec<SmearorLayer> {
        self.0
    }
}

impl From<Vec<SmearorLayer>> for SupportedLayers {
    fn from(mut layers: Vec<SmearorLayer>) -> Self {
        layers.dedup();
        Self(layers)
    }
}

impl fmt::Display for SupportedLayers {
    /// `name;name2` - wire names, the `as` list's string form.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = self.0.iter().map(|layer| layer.wire_name()).collect::<Vec<_>>();
        formatter.write_str(&names.join(";"))
    }
}

impl FromStr for SupportedLayers {
    type Err = Infallible;

    /// Parses the `Display` form; empty segments and unknown wire
    /// names are skipped.
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(
            raw.split(';')
                .filter(|name| !name.is_empty())
                .filter_map(|name| SmearorLayer::from_str(name).ok())
                .collect::<Vec<_>>(),
        ))
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for SupportedLayers {
    type Error = zbus::Error;

    /// Decodes the `as` wire form; unknown names are dropped.
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        use smearor_commons_dbus::VariantExt;
        let names = value.strings().ok_or(zbus::Error::IncorrectType)?;
        Ok(Self::from(names.iter().filter_map(|name| SmearorLayer::from_str(name).ok()).collect::<Vec<_>>()))
    }
}

#[cfg(test)]
mod tests {
    use super::SupportedLayers;
    use smearor_commons_layer::SmearorLayer;
    use std::str::FromStr;

    #[test]
    fn display_and_from_str_round_trip() {
        let layers = SupportedLayers::from(vec![SmearorLayer::Background, SmearorLayer::Top]);
        let parsed = SupportedLayers::from_str(&layers.to_string()).unwrap();
        assert_eq!(parsed, layers);
        assert_eq!(SupportedLayers::from_str("bogus;").unwrap(), SupportedLayers::default());
    }

    /// The `as` wire form decodes through `TryFrom`, skipping names
    /// outside the `SmearorLayer` vocabulary.
    #[cfg(feature = "zbus")]
    #[test]
    fn try_from_decodes_the_as_wire_form() {
        let variant = zbus::Variant::from(vec!["top", "bogus", "overlay"]);
        let owned = zbus::OwnedVariant::try_from(variant).expect("owned variant");
        let layers = SupportedLayers::try_from(&owned).expect("as decodes");
        assert_eq!(layers.into_vec(), vec![SmearorLayer::Top, SmearorLayer::Overlay]);
    }
}
