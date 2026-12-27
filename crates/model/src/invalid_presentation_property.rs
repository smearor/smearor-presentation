use smearor_commons_contract::DBusPropertyName;
use thiserror::Error;

/// Why a `(property-name, value)` pair could not become a
/// [`crate::PresentationProperty`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InvalidPresentationProperty {
    /// The property name is not declared by `io.smearor.Presentation1`.
    #[error("unknown presentation property: {0}")]
    UnknownName(String),

    /// The property is declared but the value does not parse.
    #[error("invalid value '{value}' for presentation property {property}")]
    InvalidValue {
        /// The declared property name.
        property: DBusPropertyName<'static>,
        /// The offending value.
        value: String,
    },
}
