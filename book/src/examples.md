# Examples

## A minimal custom backend

Any `Debug` type can serve the contract. This engine-side adapter declares
only `ExclusiveZone` and reports changes through `watch`:

```rust
use smearor_commons_contract::PspecName;
use smearor_presentation::{PresentationBackend, WatchCallback};
use smearor_presentation_model::{ExclusiveZone, PresentationCapabilities};
use std::cell::{Cell, RefCell};

#[derive(Debug, Default)]
struct EngineSurface {
    exclusive_zone: Cell<ExclusiveZone>,
    watch: RefCell<Option<WatchCallback>>,
}

impl PresentationBackend for EngineSurface {
    fn exclusive_zone(&self) -> ExclusiveZone {
        self.exclusive_zone.get()
    }

    fn set_exclusive_zone(&self, zone: ExclusiveZone) {
        self.exclusive_zone.set(zone);
        if let Some(notify) = self.watch.borrow().as_ref() {
            notify(PspecName::new("exclusive-zone"));
        }
    }

    fn is_layer(&self) -> bool {
        true
    }

    fn namespace(&self) -> String {
        "game".to_string()
    }

    fn capabilities(&self) -> PresentationCapabilities {
        PresentationCapabilities::EXCLUSIVE_ZONE
    }

    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        self.watch.replace(Some(callback));
        None
    }
}
```

Served with `PresentationService::register_backend(&connection, Rc::new(EngineSurface::default()))`,
its introspection declares `ExclusiveZone` plus the always-present
`IsLayer`, `Namespace` and `Supported*` properties — nothing else.

## A toplevel-only backend with restricted domains

Capabilities gate *which* properties exist; `supported_modes` /
`supported_layers` gate *which values* they accept. A window manager adapter
that cannot create layer surfaces excludes `layer` from `Mode`'s domain:

```rust
impl PresentationBackend for WindowedBackend {
    fn capabilities(&self) -> PresentationCapabilities {
        PresentationCapabilities::MODE | PresentationCapabilities::LAYER
    }

    fn supported_modes(&self) -> Vec<DisplayMode> {
        vec![DisplayMode::Windowed, DisplayMode::Fullscreen] // no `layer`
    }

    fn supported_layers(&self) -> Vec<SmearorLayer> {
        vec![SmearorLayer::Top, SmearorLayer::Overlay]
    }
    // …
}
```

`SetMode("layer")` then fails with `InvalidArgs` — the value parses fine but
lies outside the declared domain.

## Launching a configured app

Producer side (process manager):

```rust
use smearor_presentation_model::{DisplayMode, PresentationConfig, SmearorLayer};
use std::process::Command;

let config = PresentationConfig {
    mode: Some(DisplayMode::Layer),
    layer: Some(SmearorLayer::Top),
    on_all_workspaces: Some(true),
    ..Default::default()
};

let mut command = Command::new("my-app");
for (name, value) in config.env_pairs() {
    command.env(name, value);
}
command.spawn()?;
```

Consumer side (the app):

```rust
let control = SmearorPresentation::new();
control.install(&window);
EnvironmentOverrides::from_env().apply(&control);
let _service = PresentationService::register_for_application(&application, &control);
```

## busctl cheat sheet

```bash
# Everything the backend declares, one shot:
busctl --user call io.example.App /io/smearor/Presentation \
    org.freedesktop.DBus.Properties GetAll s io.smearor.Presentation1

# Read single values:
busctl --user call io.example.App /io/smearor/Presentation \
    io.smearor.Presentation1 GetIsLayer
busctl --user call io.example.App /io/smearor/Presentation \
    io.smearor.Presentation1 GetSupportedModes

# Write:
busctl --user call io.example.App /io/smearor/Presentation \
    io.smearor.Presentation1 SetExclusiveZone i 48
busctl --user call io.example.App /io/smearor/Presentation \
    io.smearor.Presentation1 SetAnchors as 3 top left right

# Watch the live mirror:
busctl --user monitor io.example.App
```

## Hand-launching with overrides

```bash
IO_SMEAROR_PRESENTATION_MODE=layer \
IO_SMEAROR_PRESENTATION_LAYER=top \
IO_SMEAROR_PRESENTATION_ANCHORS='top;left;right' \
IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE=48 \
    my-app
```
