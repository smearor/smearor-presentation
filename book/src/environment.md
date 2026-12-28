# Environment Overrides

The spawn-time half of the contract: producers inject
`IO_SMEAROR_PRESENTATION_*` variables before `exec`; the consumer side reads
them at startup through `EnvironmentOverrides` and applies them through the
same setter path a D-Bus `Properties.Set` takes.

## The variables

One variable per writable property — the property's D-Bus name in
`SCREAMING_SNAKE_CASE` below `IO_SMEAROR_PRESENTATION`:

| Variable | Format | Example |
|---|---|---|
| `IO_SMEAROR_PRESENTATION_MODE` | `windowed`/`fullscreen`/`layer` | `layer` |
| `IO_SMEAROR_PRESENTATION_LAYER` | `background`/`bottom`/`top`/`overlay` | `top` |
| `IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE` | `i32` pixels; `-1` dont-care, `-2` auto | `48` |
| `IO_SMEAROR_PRESENTATION_ANCHORS` | `;`-separated edges; empty = free-floating | `top;left` |
| `IO_SMEAROR_PRESENTATION_MARGINS` | `;`-separated `edge=pixels` pairs | `top=12;left=0` |
| `IO_SMEAROR_PRESENTATION_KEYBOARD_INTERACTIVITY` | `none`/`exclusive`/`on-demand` | `on-demand` |
| `IO_SMEAROR_PRESENTATION_ON_ALL_WORKSPACES` | `true`/`1`/`on`, `false`/`0`/`off` | `true` |

All spellings are case-insensitive. The read-only `IsLayer`/`Namespace`/
`Supported*` properties have no variable — they describe the live surface and
cannot be pre-seeded.

## The pipeline

```mermaid
flowchart LR
    subgraph Producer["producer side"]
        PM["process manager /<br/>launcher"]
        CFG["PresentationConfig<br/>.env_pairs()"]
        PM --> CFG
    end

    subgraph Spawn["exec"]
        ENV["IO_SMEAROR_PRESENTATION_*<br/>in child env"]
    end

    subgraph Consumer["consumer side (the app)"]
        EO["EnvironmentOverrides<br/>.from_env()"]
        APP["apply(backend)<br/>= the Properties.Set path"]
        BE["PresentationBackend"]
        EO --> APP --> BE
    end

    CFG --> ENV --> EO
```

<figure class="diagram">
  <img src="img/env-injection.svg" alt="Process manager builds PresentationConfig env pairs, injects them at exec, the app collects them with EnvironmentOverrides::from_env and applies them to the backend">
  <figcaption>one canonical name per writable property — shared literals prevent drift between repos</figcaption>
</figure>

## Consuming

```rust
use smearor_presentation_dbus::EnvironmentOverrides;

let overrides = EnvironmentOverrides::from_env();
if !overrides.is_empty() {
    overrides.apply(&control); // after control.install(&window)
}
```

- `from_env` collects every present variable in `PresentationProperty::ALL`
  order; absent variables stay absent, so the app's own defaults survive.
- `apply` parses each raw value into the setter's variant (`parse_env`) and
  drops unparsable input with a `warn!` — a mistyped `top=far` margin never
  reaches the backend.
- `Anchors`/`Margins` accept the `;`-separated wire spellings; an *empty*
  `IO_SMEAROR_PRESENTATION_ANCHORS` is meaningful — it clears the set and
  leaves the surface free-floating.

## Producing

On the producer side, `PresentationConfig::env_pairs()` renders the same
variables from a typed config — see [the model crate](model.md):

```rust
use smearor_presentation_model::{DisplayMode, PresentationConfig};

let config = PresentationConfig { mode: Some(DisplayMode::Fullscreen), ..Default::default() };
for (name, value) in config.env_pairs() {
    command.env(name, value); // before spawn
}
```
