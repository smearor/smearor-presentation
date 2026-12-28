# Layer-Shell Properties

Five of the seven writable properties describe a layer-shell surface. They
only *apply* when the bound window actually is one - on toplevels they persist
as desired state for the next launch.

## Layers

`Layer` picks the layer-shell level the surface sits on:

<figure class="diagram">
  <img src="img/layer-stack.svg" alt="The four layer-shell levels stacked: overlay on top, then top, bottom, and background above the wallpaper">
  <figcaption>four levels between the wallpaper and regular toplevels</figcaption>
</figure>

`overlay` sits above everything (screen keyboards, OSDs), `top` above regular
windows (panels, docks), `bottom` below them and `background` just above the
wallpaper.

## Anchors and margins

`Anchors` selects the edges the surface docks to - a subset of
`top`/`bottom`/`left`/`right`; the empty set leaves it free-floating (centered
or compositor-placed). `Margins` adds per-edge pixel offsets keyed by edge
name; edges absent from the map keep a `0` margin.

Both are **set-replace**: writing `Anchors = ["top"]` unanchors every other
edge; writing `Margins = {"top": 12}` resets the others to `0`.

<figure class="diagram">
  <img src="img/anchors-margins.svg" alt="A layer surface anchored to top, left and right with a 12px top margin stretches across the output">
  <figcaption>Anchors top;left;right + Margins top=12 - a classic panel</figcaption>
</figure>

## ExclusiveZone

`ExclusiveZone` reserves pixels along the anchored edges so other surfaces
avoid them:

<figure class="diagram">
  <img src="img/exclusive-zone.svg" alt="ExclusiveZone semantics: -1 dont-care keeps the full output, -2 auto asks the compositor, 0 yields to other zones, N reserves N pixels">
  <figcaption>four sentinels for one i32</figcaption>
</figure>

| Value | Meaning |
|---|---|
| `> 0` | Reserve that many pixels - a 48px panel pushes maximized windows down |
| `0` | Yield to other surfaces' zones - the surface floats above |
| `-1` | Dont-care: keep the full output |
| `-2` (`EXCLUSIVE_ZONE_AUTO`) | Compositor-driven automatic zone (the layer-shell `auto_exclusive_zone_enable` behavior) |

## KeyboardInteractivity

Whether and how the layer surface takes keyboard focus: `none` never takes it
(docks, wallpapers), `exclusive` grabs it like a regular window, `on-demand`
takes it on click and releases it on focus loss (launchers, panels with
search).

## OnAllWorkspaces

The desired all-workspaces pick. On layer surfaces being on all workspaces is
*inherent* - the protocol binds surfaces to outputs, not workspaces - so the
setter has no live side effect. On toplevels no portable apply path exists
either; the pick persists as desired state for the next launch.
