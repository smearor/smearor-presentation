# The PresentationBackend Trait

`PresentationBackend` is the semantics behind `io.smearor.Presentation1` -
which object holds the presentation state and which of the contract
properties are honored. The D-Bus service is backend-agnostic: it serves any
`Rc<dyn PresentationBackend>`, so game engines, panel adapters and test
doubles can expose the contract without a GTK control.

```mermaid
graph TD
    Service["PresentationService<br/>(io.smearor.Presentation1)"]
    Trait{{"PresentationBackend"}}
    Control["SmearorPresentation<br/>capabilities: ALL"]
    Engine["engine-side adapter<br/>capabilities: partial"]
    Mock["test double<br/>capabilities: minimal"]

    Service --> Trait
    Trait -.implements.- Control
    Trait -.implements.- Engine
    Trait -.implements.- Mock
```

## Getter/setter pairs

Getters and setters come in symmetric pairs per writable contract property.
**A default setter is a no-op and a default getter answers the property's
default value** - together they mark the property unsupported:

```rust
pub trait PresentationBackend: Debug {
    fn mode(&self) -> DisplayMode { DisplayMode::default() }
    fn set_mode(&self, _mode: DisplayMode) {}
    // … layer, exclusive_zone, anchors, margins,
    //   keyboard_interactivity, on_all_workspaces …

    // read-only live state - no setters:
    fn is_layer(&self) -> bool { false }
    fn namespace(&self) -> String { String::new() }
}
```

`set_anchors`/`set_margins` have **set-replace semantics**: the backend applies
exactly the given set/map; edges absent from it are unanchored / fall back to
a `0` margin.

## Capabilities

`capabilities()` gates the entire D-Bus surface:

```rust
fn capabilities(&self) -> PresentationCapabilities {
    PresentationCapabilities::empty()
}
```

- **Filtered introspection** - `interface_xml` rewrites the interface XML to
  declare only the honored properties (plus the always-declared live state
  and meta properties).
- **`SupportedProperties`** - the meta-property reports the declared names.
- **Caps-checked writes** - `Properties.Set`/`SetX` on an undeclared property
  is rejected with `InvalidArgs` before the setter runs.

`IsLayer`/`Namespace` are always declared - they are live state, not
capability bits.

## Value domains

`supported_modes()` / `supported_layers()` declare the *value domains* the
`Mode`/`Layer` setters accept - reported by `SupportedModes`/`SupportedLayers`
and enforced by `set`: a `Mode` outside `supported_modes` is rejected even
when `MODE` itself is declared. Defaults cover every `DisplayMode` and
`SmearorLayer` - the `SmearorPresentation` path, where any pick applies at
latest at the next launch.

## watch - GObject-free change reporting

`watch` is the change source the service needs *instead* of GObject `notify`:

```rust
fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> { None }
```

`callback` fires with the `PspecName` of every changed property; the return
value is a drop-guard disconnecting the watch, and `None` means the backend
never reports spontaneous changes. The notify rule: a backend whose
*capabilities* or *value domains* change fires `supported-properties`,
`supported-modes` or `supported-layers`; a change of live state fires the
property's own name.

`SmearorPresentation`'s implementation arms `connect_notify_local` over all
pspecs and returns a guard that disconnects on drop - declaring
`PresentationCapabilities::ALL`.

## WindowPresentationBackend - a ready-made window backend

`WindowPresentationBackend` is a `PresentationBackend` over an
`ApplicationWindow` for engine-driven apps whose presentation state lives
outside the `SmearorPresentation` control:

- **Launch-dependent caps** - a layer-shell surface serves `LAYER |
  EXCLUSIVE_ZONE | ANCHORS | MARGINS | KEYBOARD_INTERACTIVITY`
  (`init_layer_shell` is one-way, so `Mode` cannot leave `layer` and
  stays filtered); a regular window serves `MODE` (windowed <->
  fullscreen). `IsLayer`/`Namespace` report the live surface either way.
- **`LayerConfig` mirror** - layer-shell writes apply to the window and a
  stored `LayerConfig` mirror seeded from the launch config;
  `Anchors`/`Margins`/`KeyboardInteractivity` exist only there.
- **`poll()`** - the windowed mode has no signal, so the app's frame tick
  calls `poll` once per frame and the armed `watch` fires on a moved
  `is_fullscreen` - a compositor-side toggle and a contract write surface
  through the same diff. Layer setters fire `watch` directly.

```rust
let backend = Rc::new(WindowPresentationBackend::new(&window, &layer_config, is_layer));
PresentationEnvironmentOverrides::from_env().apply(&*backend);
let service = PresentationService::register_backend(connection, backend.clone());
```

### with_card_mirror - folding writes into the app's own picks

`Layer`, `ExclusiveZone` and `Mode` are the properties an app's own
controls card typically also exposes. The optional mirror receives each
applied write as a `CardWrite`, so the app can fold it into its own pick
cells and persist it - a `Properties.Set` lands in the settings exactly
like an in-app pick:

```rust
let backend = Rc::new(
    WindowPresentationBackend::new(&window, &layer_config, is_layer)
        .with_card_mirror(Rc::new(move |write| {
            match write {
                CardWrite::Layer(layer) => display.layer.set(layer),
                CardWrite::ExclusiveZone(zone) => display.exclusive.set(zone.as_i32() == 0),
                CardWrite::Mode(mode) => display.mode.set(mode),
            }
            persist();
        })),
);
```

`set_mode` early-returns on an unchanged write - without the guard the
mirrored persist would rewrite the settings on every forwarded echo.
`Anchors`/`Margins`/`KeyboardInteractivity` report no `CardWrite`: they
exist only in the `LayerConfig` mirror and were never persisted state.
