# SmearorPresentation

`SmearorPresentation` is a GObject control object that binds to a
`gtk4::Window` and exposes the surface's presentation state as GObject
properties — so `notify` consumers (the D-Bus service) observe every change,
and the service crate needs no GTK-specific knowledge on the far end.

<figure class="diagram">
  <img src="img/desired-vs-live.svg" alt="Desired vs live state: on a toplevel a layer pick is stored for the next launch while fullscreen applies immediately; on a layer surface Layer and ExclusiveZone apply immediately; is-layer always reports the live truth">
  <figcaption>desired picks apply where the surface kind allows it — the kind itself never switches</figcaption>
</figure>

## GObject properties

Nine pspecs, kebab-case, shared through `property_name::*` with the D-Bus
forwarding layer:

| pspec | Type | Access | Mirrors |
|---|---|---|---|
| `mode` | `String` (wire name) | readwrite | `Mode` |
| `layer` | `String` (wire name) | readwrite | `Layer` |
| `exclusive-zone` | `i32` | readwrite | `ExclusiveZone` |
| `anchors` | `String` (`top;left`) | readwrite | `Anchors` |
| `margins` | `String` (`top=12`) | readwrite | `Margins` |
| `keyboard-interactivity` | `String` (wire name) | readwrite | `KeyboardInteractivity` |
| `on-all-workspaces` | `bool` | readwrite | `OnAllWorkspaces` |
| `is-layer` | `bool` | read | `IsLayer` |
| `namespace` | `String?` | read | `Namespace` |

Enum pspecs are stored as wire-name strings — validation happens in the
setters (`FromStr`), which warn and ignore unparsable input instead of
panicking. Every setter is `explicit_notify`: it stores, applies, then calls
`notify_*` — and early-returns when the value did not change.

## install() — binding to a window

```rust
let control = SmearorPresentation::new();
control.install(&window);
```

`install` does three things:

1. **Binds weakly** — the window is held via `WeakRef`, so dropping the window
   does not keep the control alive (and vice versa).
2. **Reads the live surface** — `is-layer` and `namespace` are filled from the
   real surface; on a layer-shell surface the desired values are derived from
   what the surface already does (level, zone, anchors, margins, keyboard
   mode), on a toplevel `mode` becomes `fullscreen` or `windowed`.
3. **Arms live tracking** — a `fullscreened` notify handler keeps `mode` in
   sync with compositor-side toggles (e.g. the user pressing F11), so the
   D-Bus surface always mirrors reality on toplevels.

## Setter semantics — desired vs. applied

Each setter stores the desired pick, then applies it *where the surface kind
allows*:

| Pick | on a toplevel | on a layer surface |
|---|---|---|
| `mode = fullscreen` / `windowed` | applies immediately (`fullscreen()`/`unfullscreen()`) | stored only |
| `mode = layer` | stored for the next launch | stored only (already layer) |
| `layer`, `exclusive-zone`, `anchors`, `margins`, `keyboard-interactivity` | stored for the next launch | applies immediately |
| `on-all-workspaces` | stored — no portable apply path | stored — inherent on layer surfaces |

This mirrors every app's display settings: a `layer` pick on a toplevel is a
*request*, not a command — the process manager reads it back (via `GetAll` or
the report) and launches the surface accordingly next time.

## Typed accessors

The generated `String`/`i32` accessors are wrapped by typed helpers so Rust
consumers never touch wire strings:

```rust
control.set_display_mode(DisplayMode::Fullscreen);
control.set_smearor_layer(SmearorLayer::Overlay);
control.set_exclusive_zone(EXCLUSIVE_ZONE_AUTO.as_i32());

control.display_mode();     // DisplayMode
control.smearor_layer();    // SmearorLayer
control.is_layer();         // live surface kind
control.window();           // Option<Window>, upgraded weak ref
```

The `PresentationBackend` implementation delegates to these accessors — see
[the backend trait](backend.md).
