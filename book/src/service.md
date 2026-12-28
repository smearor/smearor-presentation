# The D-Bus Service

`smearor-presentation-dbus` serves `io.smearor.Presentation1` at
`/io/smearor/Presentation` on an application's bus connection, driving a
`PresentationBackend`. `PresentationService` owns the registration; dropping
it unregisters the object and detaches signal forwarding.

## Registration

Three entry points, in increasing convenience:

```rust
// Any backend — the generic path:
let service = PresentationService::register_backend(&connection, backend);

// The control path — SmearorPresentation declares every property:
let service = PresentationService::register(&connection, &control);

// The GtkApplication/AdwApplication case — uses the app's own connection:
let service = PresentationService::register_for_application(&application, &control);
```

`register_backend` filters the interface XML through
`backend.capabilities()` before registering, so introspection only shows what
the backend honors. The registration closures hold the backend strongly for
the service's lifetime; nothing else has to keep it alive.

## Request flow

```mermaid
sequenceDiagram
    participant Client as D-Bus client
    participant Bus as Session bus
    participant Svc as PresentationService
    participant BE as PresentationBackend
    participant Win as gtk4::Window

    Client->>Bus: SetMode("fullscreen")
    Bus->>Svc: method_call "SetMode"
    Svc->>Svc: PresentationMethod::from_str
    Svc->>BE: set_mode(Fullscreen)
    BE->>Win: window.fullscreen()
    Svc-->>Client: return ()
    Note over BE,Svc: backend fires watch callback<br/>notify "mode"
    Svc->>Svc: settle window (200 ms)
    Svc->>Bus: PropertiesChanged { Mode: "fullscreen" }
    Bus-->>Client: PropertiesChanged
```

Reads (`Get`, `GetAll`, `Properties.Get`) and writes (`Set*`,
`Properties.Set`) dispatch through the `PresentationMethod` /
`PresentationProperty` enums onto the backend. Value reads run *live* through
the trait — `BackendSource` keeps a `Weak` handle, so once the service is
gone the forwarding goes silent instead of serving a stale cache.

## Error surface

| Condition | Reply |
|---|---|
| Unknown method name | `org.freedesktop.DBus.Error.UnknownMethod` |
| Wrong signature, write to read-only/undeclared property, value outside the declared domain | `org.freedesktop.DBus.Error.InvalidArgs` |
| Unknown property in a `Properties` call | gio answers on its own — only logged |

## Change forwarding

`SignalForwarding` (from `smearor-commons-daemon`) connects
`PresentationBackend::watch` to `PropertiesChanged`: every notify the backend
fires is collected, and after a **200 ms settle window** — rearmed on each
change — one `PropertiesChanged` carrying the latest values is emitted.

<figure class="diagram">
  <img src="img/debounce.svg" alt="A burst of backend notifies during a resize or apply storm collapses into one PropertiesChanged after the 200 ms settle window">
  <figcaption>subscribers see one settled valueset per burst, not every intermediate write</figcaption>
</figure>

The mapping from `PspecName` to contract property goes through
`from_pspec_name` — only names the interface declares are forwarded; foreign
pspec names are ignored.

## Object lifetime

```mermaid
graph LR
    Reg["register_object()<br/>method_call · property · set_property"]
    Svc["PresentationService"]
    Fwd["SignalForwarding<br/>(BackendSource: Weak)"]
    Drop["Drop:<br/>disconnect + unregister_object"]

    Reg --> Svc --> Fwd
    Svc --> Drop
```

The service is `!Send` like the rest of the GTK side — register and drop on
the main context thread.
