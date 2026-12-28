# Introduction

Welcome to the documentation for `smearor-presentation`.

`smearor-presentation` is a mono-workspace of three Rust crates that let the
Smearor desktop environment control *how an application's window presents
itself*: the display mode (`windowed`/`fullscreen`/`layer`), the layer-shell
level, the exclusive zone and the layer-surface geometry — all behind one
D-Bus contract, `io.smearor.Presentation1`.

## Why smearor-presentation?

On a smart-desk compositor, shells and launchers need a uniform way to tell an
application "run fullscreen", "dock as a top-layer panel", or "reserve an
exclusive edge zone" — before launch and at runtime. Per-app configuration
files cannot do that, and compositor rules cannot express per-window intent.
The `io.smearor.Presentation1` contract solves this with three pieces:

1. **Spawn-time configuration**: producers (the process manager, launchers)
   inject `IO_SMEAROR_PRESENTATION_*` environment variables before `exec`; the
   application applies them as its initial presentation state.
2. **Runtime control**: the same properties are served on the application's
   D-Bus connection, so shells, menus and test tooling can read and change
   them live — every change is reported via `PropertiesChanged`.
3. **Backend abstraction**: any object implementing `PresentationBackend` can
   serve the contract — a GTK4 `SmearorPresentation` control, a game engine's
   surface adapter, or a headless test double.

## The crates

- **`smearor-presentation-model`** — the wire vocabulary: the
  `IO_SMEAROR_PRESENTATION_*` variable names, the typed
  `PresentationProperty` enum, `PresentationConfig`/`PresentationReport` and
  the `PresentationCapabilities` bitflags. Pure `std` — headless producers
  depend on it without pulling GUI stacks.
- **`smearor-presentation`** — `SmearorPresentation`, a GObject control that
  binds to a `gtk4::Window`, exposes the presentation state as GObject
  properties and implements `PresentationBackend` with full capabilities.
- **`smearor-presentation-dbus`** — `PresentationService`, which serves
  `io.smearor.Presentation1` at `/io/smearor/Presentation` on an
  application's bus connection, plus `EnvironmentOverrides`, which applies
  the spawn-time `IO_SMEAROR_PRESENTATION_*` configuration.

## Dependency map

```mermaid
graph LR
    model[smearor-presentation-model]
    presentation[smearor-presentation]
    dbus[smearor-presentation-dbus]
    contract[smearor-commons-contract]
    layer[smearor-commons-layer]
    daemon[smearor-commons-daemon]

    dbus --> presentation
    dbus --> daemon
    presentation --> model
    dbus --> model
    model --> contract
    model --> layer
    presentation --> layer
    presentation -.->|gtk4-layer-shell| gtk4ls[gtk4-layer-shell]
    model -.->|optional zbus feature| zbus[zbus]
```

## Getting started

Head over to the [Quick Start](quickstart.md) page to wire the control into a
GTK4 application in a few lines. The [contract chapter](contract.md) documents
every property and method the D-Bus interface declares.
