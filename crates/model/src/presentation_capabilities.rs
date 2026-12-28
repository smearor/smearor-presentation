use crate::property;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::DBusPropertyName;

/// Bitflags over the seven writable `io.smearor.Presentation1`
/// properties - which of them a `PresentationBackend` honors.
///
/// `PresentationCapabilities::ALL` is the `SmearorPresentation`
/// path. The flag algebra, the `SupportedProperties` listing and the
/// introspection filter ride on [`ContractCapabilities`] - this type
/// contributes the flag constants and the member table. `IsLayer`
/// and `Namespace` are live state, not capability bits: every
/// backend serves them, so they live in `ALWAYS_DECLARED`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct PresentationCapabilities(u8);

impl PresentationCapabilities {
    /// `Mode` (s) - the desired surface mode.
    pub const MODE: Self = Self(1 << 0);
    /// `Layer` (s) - the desired layer-shell level.
    pub const LAYER: Self = Self(1 << 1);
    /// `ExclusiveZone` (i) - pixels reserved along the surface edges.
    pub const EXCLUSIVE_ZONE: Self = Self(1 << 2);
    /// `Anchors` (as) - the edges the layer surface docks to.
    pub const ANCHORS: Self = Self(1 << 3);
    /// `Margins` (a{si}) - per-edge pixel offsets.
    pub const MARGINS: Self = Self(1 << 4);
    /// `KeyboardInteractivity` (s) - the layer-shell keyboard mode.
    pub const KEYBOARD_INTERACTIVITY: Self = Self(1 << 5);
    /// `OnAllWorkspaces` (b) - the desired all-workspaces pick.
    pub const ON_ALL_WORKSPACES: Self = Self(1 << 6);

    /// Every writable contract property - the `SmearorPresentation`
    /// path.
    pub const ALL: Self = Self((1 << 7) - 1);

    /// `(flag, D-Bus name)` pairs in `io.smearor.Presentation1`
    /// declaration order - `supported_properties`' lookup table.
    const PROPERTY_FLAGS: [(Self, DBusPropertyName<'static>); 7] = [
        (Self::MODE, property::MODE),
        (Self::LAYER, property::LAYER),
        (Self::EXCLUSIVE_ZONE, property::EXCLUSIVE_ZONE),
        (Self::ANCHORS, property::ANCHORS),
        (Self::MARGINS, property::MARGINS),
        (Self::KEYBOARD_INTERACTIVITY, property::KEYBOARD_INTERACTIVITY),
        (Self::ON_ALL_WORKSPACES, property::ON_ALL_WORKSPACES),
    ];

    /// `self | other` as a `const fn` - for `const` flag compositions
    /// where the `BitOr` impl is not callable.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl ContractCapabilities for PresentationCapabilities {
    const ALL: Self = PresentationCapabilities::ALL;
    const PROPERTY_FLAGS: &'static [(Self, DBusPropertyName<'static>)] = &PresentationCapabilities::PROPERTY_FLAGS;
    const ALWAYS_DECLARED: &'static [DBusPropertyName<'static>] = &[
        property::IS_LAYER,
        property::NAMESPACE,
        property::SUPPORTED_PROPERTIES,
        property::SUPPORTED_MODES,
        property::SUPPORTED_LAYERS,
    ];

    fn from_bits(bits: u64) -> Self {
        Self(bits as u8)
    }

    fn to_bits(self) -> u64 {
        self.0 as u64
    }
}

smearor_commons_contract::impl_contract_capability_ops!(PresentationCapabilities);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_properties_of_all_lists_every_contract_name() {
        let names: Vec<_> = PresentationCapabilities::ALL.supported_properties().collect();
        assert_eq!(
            names,
            vec![
                property::MODE,
                property::LAYER,
                property::EXCLUSIVE_ZONE,
                property::ANCHORS,
                property::MARGINS,
                property::KEYBOARD_INTERACTIVITY,
                property::ON_ALL_WORKSPACES,
                property::IS_LAYER,
                property::NAMESPACE,
                property::SUPPORTED_PROPERTIES,
                property::SUPPORTED_MODES,
                property::SUPPORTED_LAYERS,
            ]
        );
    }

    /// `IsLayer`/`Namespace` are served by every backend - they are
    /// live state, not writable capability bits.
    #[test]
    fn always_declared_are_not_capability_bits() {
        assert!(PresentationCapabilities::empty().supports_property(property::IS_LAYER));
        assert!(PresentationCapabilities::empty().supports_property(property::NAMESPACE));
        assert!(!PresentationCapabilities::empty().supports_property(property::MODE));
    }

    /// Flags compose and decompose bit-wise.
    #[test]
    fn flags_compose() {
        let caps = PresentationCapabilities::MODE.union(PresentationCapabilities::EXCLUSIVE_ZONE);
        assert!(caps.supports_property(property::MODE));
        assert!(caps.supports_property(property::EXCLUSIVE_ZONE));
        assert!(!caps.supports_property(property::ANCHORS));
    }
}
