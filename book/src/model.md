# The Model Crate

`smearor-presentation-model` is the wire vocabulary of
`io.smearor.Presentation1`. Everything in it is `std`-only, so headless
producers - the process manager, tests, tooling - can depend on the contract
without pulling GTK, D-Bus or compositor stacks. `serde` is unconditional;
`schemars` and `zbus` codecs live behind feature gates named after their
dependency.

## What's inside

- **`property`** - one `DBusPropertyName` constant per declared contract
  property (`MODE`, `LAYER`, … `SUPPORTED_LAYERS`), shared by the service, the
  typed enum and the interface XML so wire names cannot drift. Also
  `EXCLUSIVE_ZONE_AUTO`, the `-2` sentinel.
- **`env`** - the `IO_SMEAROR_PRESENTATION_*` variable names, one per writable
  property; producers write them before `exec`, consumers read them at
  startup.
- **`PresentationProperty`** - the typed enum counterpart of the
  `(property-name, value)` pairs carried by `Properties.GetAll`/`Set` and
  `a{sv}` reports.
- **`PresentationConfig` / `PresentationReport`** - the desired-state seed and
  the read-only live mirror.
- **`PresentationCapabilities`** - bitflags over the seven writable
  properties; which of them a backend honors.
- **`SupportedProperties` / `SupportedModes` / `SupportedLayers`** - the
  meta-property payload wrappers.
- **Re-exports** - `DisplayMode`, `SmearorLayer`, `ExclusiveZone`,
  `AnchorEdge`, `Anchors`, `Margins`, `KeyboardInteractivity` from
  `smearor-commons-layer`, so consumers need only this crate for the
  vocabulary.

## PresentationProperty

One enum variant per contract property, carrying its typed value:

```rust
pub enum PresentationProperty {
    Mode(DisplayMode),
    Layer(SmearorLayer),
    ExclusiveZone(ExclusiveZone),
    IsLayer(bool),
    Namespace(String),
    Anchors(Anchors),
    Margins(Margins),
    KeyboardInteractivity(KeyboardInteractivity),
    OnAllWorkspaces(bool),
    SupportedProperties(SupportedProperties),
    SupportedModes(SupportedModes),
    SupportedLayers(SupportedLayers),
}
```

Three codecs connect it to the wire:

- `dbus_name()` - the D-Bus name declared in the interface XML;
- `Display` - the value's wire-string form, the same spelling the
  `IO_SMEAROR_PRESENTATION_*` consumers accept;
- `from_wire(name, value)` - the fallible inverse, returning
  `InvalidPresentationProperty::UnknownName` or `InvalidValue`.

Adding a contract property is a compile error in every `match` over the enum -
there is no stringly-typed fallback path. Behind the `zbus` feature,
`DBusVariantProperty::from_variant` decodes `GetAll`/`PropertiesChanged`
`(name, OwnedVariant)` pairs directly.

## PresentationConfig - the desired-state seed

`PresentationConfig` is the spawn-side twin of the writable properties: one
`Option` field per pick, `None` meaning "leave the variable absent so the
child keeps its own default". `env_pairs()` renders it into the
`(env name, value)` list a process manager injects at spawn; `apply()` is the
typed inverse used on the consumer side.

```rust
use smearor_presentation_model::{DisplayMode, PresentationConfig, SmearorLayer};

let config = PresentationConfig {
    mode: Some(DisplayMode::Layer),
    layer: Some(SmearorLayer::Top),
    ..Default::default()
};
// [("IO_SMEAROR_PRESENTATION_MODE", "layer"),
//  ("IO_SMEAROR_PRESENTATION_LAYER", "top")]
let pairs = config.env_pairs();
```

Serialized `camelCase` (`{"mode":"layer","layer":"top","exclusiveZone":32}`) -
with `schemars` enabled it also carries a JSON schema.

## PresentationReport - the live mirror

`PresentationReport` carries what the live surface *is*: `is_layer`,
`namespace` and the three `Supported*` listings, filled from
`GetAll`/`PropertiesChanged` so consumers see the effective surface state
without a second probe. Its `apply()` accepts the read-only variants and
ignores writable ones - the mirror image of `PresentationConfig::apply`.

```mermaid
graph LR
    subgraph Desired["desired state (writable)"]
        Config[PresentationConfig]
        P1["Mode · Layer · ExclusiveZone<br/>Anchors · Margins<br/>KeyboardInteractivity · OnAllWorkspaces"]
        Config --- P1
    end
    subgraph Live["live state (read-only)"]
        Report[PresentationReport]
        P2["IsLayer · Namespace<br/>SupportedProperties<br/>SupportedModes · SupportedLayers"]
        Report --- P2
    end
    Config -->|"env_pairs() / apply()"| Wire[PresentationProperty]
    Wire -->|"apply()"| Report
```

## PresentationCapabilities

Bitflags (`u8`) over the seven writable properties - which of them a
`PresentationBackend` honors:

```rust
PresentationCapabilities::MODE | PresentationCapabilities::EXCLUSIVE_ZONE
```

`IsLayer`, `Namespace` and the three `Supported*` properties are live state
and meta-information, not capability bits: every backend serves them, so they
live in `ALWAYS_DECLARED` and `supports_property()` answers `true` for them
even on an empty flag set. `PresentationCapabilities::ALL` is the
`SmearorPresentation` path. The flag algebra - `supports_property`,
`supported_properties`, `interface_xml` filtering - rides on
`smearor-commons-contract`'s `ContractCapabilities`.
