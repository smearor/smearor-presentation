//! `smearor-presentation` - the control object behind
//! `io.smearor.Presentation1`.
//!
//! [`SmearorPresentation`] binds to a `gtk4::Window` and exposes the
//! surface's presentation state as GObject properties - `mode`,
//! `layer`, `exclusive-zone` plus the read-only `is-layer` and
//! `namespace` - so `smearor-presentation-dbus` can serve them on
//! the application's bus connection and `notify` consumers observe
//! every change.

mod backend;
mod card_write;
mod presentation;
mod window_presentation_backend;

pub use backend::PresentationBackend;
pub use backend::WatchCallback;
pub use card_write::CardWrite;
pub use presentation::SmearorPresentation;
pub use presentation::property_name;
pub use window_presentation_backend::WindowPresentationBackend;
