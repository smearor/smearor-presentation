//! The wire vocabulary of `io.smearor.Presentation1`.
//!
//! Everything here is `std`-only so headless producers (process
//! manager, tests, tooling) can depend on the contract without
//! pulling GUI stacks. [`PresentationProperty`] is the typed
//! counterpart of the `(property-name, value)` pairs carried by
//! `Properties.GetAll`/`Set`; `env` shares the
//! `IO_SMEAROR_PRESENTATION_*` variable names between producer and
//! consumer sides.

pub mod env;
mod invalid_presentation_property;
mod presentation_capabilities;
mod presentation_config;
mod presentation_property;
mod presentation_report;
pub mod property;
mod supported_layers;
mod supported_modes;
mod supported_properties;

pub use invalid_presentation_property::InvalidPresentationProperty;
pub use presentation_capabilities::PresentationCapabilities;
pub use presentation_config::PresentationConfig;
pub use presentation_property::PresentationProperty;
pub use presentation_report::PresentationReport;
pub use supported_layers::SupportedLayers;
pub use supported_modes::SupportedModes;
pub use supported_properties::SupportedProperties;

pub use smearor_commons_layer::AnchorEdge;
pub use smearor_commons_layer::Anchors;
pub use smearor_commons_layer::DisplayMode;
pub use smearor_commons_layer::ExclusiveZone;
pub use smearor_commons_layer::KeyboardInteractivity;
pub use smearor_commons_layer::Margins;
pub use smearor_commons_layer::SmearorLayer;
