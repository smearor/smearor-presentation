# smearor-presentation

[![Version](https://img.shields.io/badge/version-0.1.0-f5b700.svg)](https://github.com/smearor/smearor-presentation)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![GTK4](https://img.shields.io/badge/GTK4-v4__20-dc0073.svg)](https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Book](https://img.shields.io/badge/book-mdBook-89fc00.svg)](https://smearor.github.io/smearor-presentation/book/)
[![Docs](https://img.shields.io/badge/docs-rustdoc-04e762.svg)](https://smearor.github.io/smearor-presentation/docs/)
[![crates.io](https://img.shields.io/badge/crates.io-publish-dc0073.svg)](https://crates.io/search?q=smearor-presentation)

Mono-workspace behind `io.smearor.Presentation1` - the D-Bus contract
that lets the Smearor desktop environment control how an application's
window presents itself: display mode (`windowed`/`fullscreen`/`layer`),
layer-shell level, exclusive zone and surface geometry, at spawn time
and at runtime.

## Crates

| Crate | Description |
|---|---|
| `smearor-presentation-model` | Wire vocabulary of `io.smearor.Presentation1`: `IO_SMEAROR_PRESENTATION_*` variable names, the typed `PresentationProperty` enum, `PresentationConfig`/`PresentationReport` and `PresentationCapabilities` - pure `std` for headless producers |
| `smearor-presentation` | `SmearorPresentation`, a GObject control bound to a `gtk4::Window` exposing the presentation state as GObject properties; implements `PresentationBackend` with full capabilities |
| `smearor-presentation-dbus` | `PresentationService` serving `io.smearor.Presentation1` at `/io/smearor/Presentation`, plus `EnvironmentOverrides` applying the spawn-time configuration |

## The contract

<p align="center">
  <img src="book/src/img/contract.svg" alt="io.smearor.Presentation1 - seven writable desired-state properties, two read-only live-state properties and three meta properties" width="85%">
</p>

- **Desired vs. live state** - writable properties carry desired picks
  that apply where the surface kind allows it and persist for the next
  launch otherwise; `IsLayer`/`Namespace` report the live surface.
- **Spawn-time configuration** - producers inject
  `IO_SMEAROR_PRESENTATION_*` variables before `exec`;
  `EnvironmentOverrides` applies them through the same setter path as
  `Properties.Set`.
- **Runtime control** - every property is reachable through `GetX`/`SetX`
  methods and `org.freedesktop.DBus.Properties`; changes emit
  `PropertiesChanged` after a 200 ms settle window.
- **Backend abstraction** - `PresentationBackend` plus
  `PresentationCapabilities` let GObject-free backends (game engines,
  panel adapters, test doubles) serve a capability-filtered contract.

<p align="center">
  <img src="book/src/img/desired-vs-live.svg" alt="Desired picks apply where the surface kind allows it - the kind itself never switches at runtime" width="80%">
</p>

## Usage

```rust
use smearor_presentation::SmearorPresentation;
use smearor_presentation_dbus::{EnvironmentOverrides, PresentationService};

let control = SmearorPresentation::new();
control.install(&window);
EnvironmentOverrides::from_env().apply(&control);
let _service = PresentationService::register_for_application(&application, &control);
```

<p align="center">
  <img src="book/src/img/env-injection.svg" alt="Process manager injects IO_SMEAROR_PRESENTATION_* env vars at exec; the app applies them via EnvironmentOverrides" width="75%">
</p>

## Design

- Mono-workspace with shared `workspace.package` metadata and a common
  release version - the `smearor-commons` conventions.
- `smearor-presentation-model` is pure `std`: headless producers
  (process manager, tests, tooling) depend on the contract without
  pulling GUI stacks.
- Optional integrations (`schemars`, `zbus`) live behind feature gates
  named after their dependency; `serde` is unconditional.
- Wire names (`property::*`, `env::*`, `property_name::*`) are shared
  constants, so interface XML, dispatch enums and environment variables
  cannot drift.
- Panic-free code: setter paths validate and warn instead of panicking;
  errors are `thiserror` types.

## License

MIT
