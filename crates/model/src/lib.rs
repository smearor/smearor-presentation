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
mod presentation_property;
pub mod property;

pub use invalid_presentation_property::InvalidPresentationProperty;
pub use presentation_property::PresentationProperty;
