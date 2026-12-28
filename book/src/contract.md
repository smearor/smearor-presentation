# The io.smearor.Presentation1 Contract

`io.smearor.Presentation1` is the D-Bus contract every smearor-integrated
application may implement. It is served on the application's own bus
connection:

| | |
|---|---|
| **Interface** | `io.smearor.Presentation1` |
| **Object path** | `/io/smearor/Presentation` |
| **Env prefix** | `IO_SMEAROR_PRESENTATION` |

The interface XML lives in the service crate at
`crates/dbus/src/io.smearor.Presentation1.xml`; a unit test walks the
declaration and the dispatch enums in both directions, so the XML, the method
parser and the property table cannot drift apart.

## Desired state vs. live state

The contract separates *what the app should look like* from *what the surface
actually is*:

- **Writable properties** carry desired picks. They apply immediately where
  the surface kind allows it - `windowed`/`fullscreen` on toplevels, `Layer`
  and `ExclusiveZone` on layer surfaces - and otherwise persist as desired
  state for the next launch. **The surface kind itself never switches at
  runtime**: a `Mode = layer` pick on a toplevel is stored, not applied.
- **Read-only live state** (`IsLayer`, `Namespace`) reports what the running
  surface actually is - `Mode` may still ask for `layer` while the surface
  runs windowed.
- **Read-only meta-information** (`SupportedProperties`, `SupportedModes`,
  `SupportedLayers`) declares which properties and value domains the serving
  backend honors - see [capabilities](backend.md#capabilities).

All changes emit `org.freedesktop.DBus.Properties.PropertiesChanged` after a
200 ms settle window, so a burst of writes collapses into one signal.

## Properties

<figure class="diagram">
  <img src="img/contract.svg" alt="The twelve contract properties in three groups: seven writable desired-state properties, two read-only live-state properties and three read-only meta properties">
  <figcaption>seven writable picks, two live-state mirrors, three capability listings</figcaption>
</figure>

| Property | Type | Access | Env variable | Meaning |
|---|---|---|---|---|
| `Mode` | `s` | readwrite | `IO_SMEAROR_PRESENTATION_MODE` | Desired surface mode: `windowed`, `fullscreen`, `layer` |
| `Layer` | `s` | readwrite | `IO_SMEAROR_PRESENTATION_LAYER` | Desired level: `background`, `bottom`, `top`, `overlay` |
| `ExclusiveZone` | `i` | readwrite | `IO_SMEAROR_PRESENTATION_EXCLUSIVE_ZONE` | Reserved pixels; `-1` dont-care, `-2` auto |
| `Anchors` | `as` | readwrite | `IO_SMEAROR_PRESENTATION_ANCHORS` | Docked edges (`top`/`bottom`/`left`/`right`); empty = free-floating |
| `Margins` | `a{si}` | readwrite | `IO_SMEAROR_PRESENTATION_MARGINS` | Per-edge pixel offsets; absent edges keep `0` |
| `KeyboardInteractivity` | `s` | readwrite | `IO_SMEAROR_PRESENTATION_KEYBOARD_INTERACTIVITY` | `none`, `exclusive`, `on-demand` |
| `OnAllWorkspaces` | `b` | readwrite | `IO_SMEAROR_PRESENTATION_ON_ALL_WORKSPACES` | Desired all-workspaces pick |
| `IsLayer` | `b` | read | - | Live surface is a layer-shell surface |
| `Namespace` | `s` | read | - | Layer-shell namespace; empty on toplevels |
| `SupportedProperties` | `as` | read | - | Property names the backend declares |
| `SupportedModes` | `as` | read | - | `DisplayMode` wire names `Mode` accepts |
| `SupportedLayers` | `as` | read | - | `SmearorLayer` wire names `Layer` accepts |

## Methods

Every property is reachable through a `GetX`/`SetX` method pair; read-only
properties declare only the `GetX` half:

```
SetMode(s value)            GetMode() -> (s value)
SetLayer(s value)           GetLayer() -> (s value)
SetExclusiveZone(i value)   GetExclusiveZone() -> (i value)
SetAnchors(as value)        GetAnchors() -> (as value)
SetMargins(a{si} value)     GetMargins() -> (a{si} value)
SetKeyboardInteractivity(s) GetKeyboardInteractivity() -> (s)
SetOnAllWorkspaces(b value) GetOnAllWorkspaces() -> (b value)
                            GetIsLayer() -> (b value)
                            GetNamespace() -> (s value)
                            GetSupportedProperties() -> (as value)
                            GetSupportedModes() -> (as value)
                            GetSupportedLayers() -> (as value)
```

Unknown method names are answered with
`org.freedesktop.DBus.Error.UnknownMethod`; writes to read-only or undeclared
properties, parameter mismatches and values outside the declared domain are
answered with `org.freedesktop.DBus.Error.InvalidArgs`. The standard
`org.freedesktop.DBus.Properties` interface works alongside the `Get`/`Set`
pairs - `GetAll` reports every declared property.

## Wire spellings

Enum values travel as their wire names, case-insensitively on the way in:

| Type | Spellings |
|---|---|
| `DisplayMode` | `windowed`, `fullscreen`, `layer` |
| `SmearorLayer` | `background`, `bottom`, `top`, `overlay` |
| `KeyboardInteractivity` | `none`, `exclusive`, `on-demand` |
| `AnchorEdge` | `top`, `bottom`, `left`, `right` |
| booleans | `true`/`1`/`on`, `false`/`0`/`off` |
| `ExclusiveZone` | `i32` pixels; `-1` dont-care, `-2` (`EXCLUSIVE_ZONE_AUTO`) compositor-driven auto |

`Anchors` env/env-string form is `;`-separated (`top;left`); `Margins` is
`;`-separated `edge=pixels` pairs (`top=12;left=0`).
