use serde::Deserialize;
use serde::Serialize;
use smearor_commons_layer::DisplayMode;
use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

/// The `DisplayMode`s a backend accepts for `Mode` - the payload of
/// the `SupportedModes` meta-property (`as` of wire names), reported
/// by `PresentationBackend::supported_modes`.
///
/// Read-only meta-information: no `IO_SMEAROR_PRESENTATION_*`
/// variable exists - the `;`-joined `Display`/`FromStr` form exists
/// for the `from_wire` string codec only. Unknown wire names are
/// dropped on decode.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SupportedModes(Vec<DisplayMode>);

impl SupportedModes {
    /// The mode list as a slice.
    pub fn as_slice(&self) -> &[DisplayMode] {
        &self.0
    }

    /// Consumes the wrapper into the mode list.
    pub fn into_vec(self) -> Vec<DisplayMode> {
        self.0
    }
}

impl From<Vec<DisplayMode>> for SupportedModes {
    fn from(modes: Vec<DisplayMode>) -> Self {
        let mut modes = modes;
        modes.dedup();
        Self(modes)
    }
}

impl fmt::Display for SupportedModes {
    /// `name;name2` - wire names, the `as` list's string form.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = self.0.iter().map(|mode| mode.wire_name()).collect::<Vec<_>>();
        formatter.write_str(&names.join(";"))
    }
}

impl FromStr for SupportedModes {
    type Err = Infallible;

    /// Parses the `Display` form; empty segments and unknown wire
    /// names are skipped.
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(
            raw.split(';')
                .filter(|name| !name.is_empty())
                .filter_map(|name| DisplayMode::from_str(name).ok())
                .collect::<Vec<_>>(),
        ))
    }
}

#[cfg(feature = "zbus")]
impl TryFrom<&zbus::OwnedVariant> for SupportedModes {
    type Error = zbus::Error;

    /// Decodes the `as` wire form; unknown names are dropped.
    fn try_from(value: &zbus::OwnedVariant) -> Result<Self, Self::Error> {
        use smearor_commons_dbus::VariantExt;
        let names = value.strings().ok_or(zbus::Error::IncorrectType)?;
        Ok(Self::from(names.iter().filter_map(|name| DisplayMode::from_str(name).ok()).collect::<Vec<_>>()))
    }
}

#[cfg(test)]
mod tests {
    use super::SupportedModes;
    use smearor_commons_layer::DisplayMode;
    use std::str::FromStr;

    #[test]
    fn display_and_from_str_round_trip() {
        let modes = SupportedModes::from(vec![DisplayMode::Fullscreen, DisplayMode::Layer]);
        let parsed = SupportedModes::from_str(&modes.to_string()).unwrap();
        assert_eq!(parsed, modes);
        assert_eq!(SupportedModes::from_str("bogus;").unwrap(), SupportedModes::default());
    }

    /// The `as` wire form decodes through `TryFrom`, skipping names
    /// outside the `DisplayMode` vocabulary.
    #[cfg(feature = "zbus")]
    #[test]
    fn try_from_decodes_the_as_wire_form() {
        let variant = zbus::Variant::from(vec!["fullscreen", "bogus", "layer"]);
        let owned = zbus::OwnedVariant::try_from(variant).expect("owned variant");
        let modes = SupportedModes::try_from(&owned).expect("as decodes");
        assert_eq!(modes.into_vec(), vec![DisplayMode::Fullscreen, DisplayMode::Layer]);
    }
}
