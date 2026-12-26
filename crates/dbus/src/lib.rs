//! `smearor-presentation-dbus` - serves `io.smearor.Presentation1`
//! at `/io/smearor/Presentation` on an application's D-Bus
//! connection, driving a [`SmearorPresentation`] control.
//!
//! `PresentationService::register` owns the registration;
//! `EnvironmentOverrides` applies the `IO_SMEAROR_PRESENTATION_*`
//! spawn-time configuration the process manager may inject.

mod environment;
mod forward_state;
mod forwarding;
mod method;
pub mod names;
mod property;
mod service;
mod unknown_method;
mod unknown_property;

pub use environment::EnvironmentOverrides;
pub use service::PresentationService;
