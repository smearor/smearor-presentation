# Quick Start

This page wires `smearor-presentation` into a GTK4 application: one control
object bound to the window, one service serving the D-Bus contract.

## Add the crates

```toml
[dependencies]
smearor-presentation       = "0.1"
smearor-presentation-dbus  = "0.1"
```

## Bind the control to a window

`SmearorPresentation` is a GObject; `install` binds it to a `gtk4::Window`,
reads the live surface state (`is-layer`, `namespace`) and derives the desired
values from it:

```rust
use smearor_presentation::SmearorPresentation;

let control = SmearorPresentation::new();
control.install(&window);
```

After `install`:

- on a **toplevel** the control reports `mode = windowed` or `fullscreen`
  (mirroring the live window state) and keeps tracking compositor-side
  fullscreen toggles;
- on a **layer-shell surface** it reports `mode = layer` and mirrors the
  surface's actual `layer`, `exclusive-zone`, `anchors`, `margins`,
  `keyboard-interactivity` and `on-all-workspaces`.

## Serve the contract

`PresentationService::register_for_application` registers
`io.smearor.Presentation1` at `/io/smearor/Presentation` on the application's
D-Bus connection - the common `GtkApplication`/`AdwApplication` case:

```rust
use smearor_presentation_dbus::PresentationService;

let service = PresentationService::register_for_application(&application, &control);
```

Keep the returned service alive - dropping it unregisters the object and
detaches signal forwarding. `None` means the application is not registered on
a bus.

## Apply spawn-time overrides

When a process manager launched the app with `IO_SMEAROR_PRESENTATION_*`
variables, `EnvironmentOverrides` applies them through the same setter path a
D-Bus `Properties.Set` takes - call it **after** `install` so the injected
configuration wins over the derived desired state:

```rust
use smearor_presentation_dbus::EnvironmentOverrides;

EnvironmentOverrides::from_env().apply(&control);
```

## Drive it from the bus

With the service running, any D-Bus client can steer the window:

```bash
# Read everything the backend declares:
busctl --user get-property io.example.App \
    /io/smearor/Presentation io.smearor.Presentation1 Mode

# Go fullscreen:
busctl --user call io.example.App \
    /io/smearor/Presentation io.smearor.Presentation1 SetMode s fullscreen
```

Changes made through Rust setters, D-Bus writes or compositor toggles all emit
the same `PropertiesChanged` signal after a 200 ms settle window.
