# 2five — 2.5D collision/physics engine for Bevy

## Overview

2five is a standalone 2.5D collision/physics engine for Bevy. The world is a
top-down XZ plane with height on Y; entities and geometry interact only when
their vertical intervals overlap. Do not use Rapier, Parry, Avian, or any other
external physics/collision engine — implement the collision math in this
workspace.

## Structure

- `crates/` — engine workspace crates, one responsibility per crate. This is
  the engine, not a game: do not add game rules, input, levels or scenarios
  here.
  - Core math/height/collision crates must not depend on Bevy so they can be
    unit-tested standalone.
  - The Bevy integration crate wires components, resources, messages, and
    systems into `FixedUpdate`.
  - `crates/logging` — `debug!`, `info!`, `warn!`, `error!` macros; `debug!`
    must compile to a no-op in release.
- `testbench/` — separate manual/headless verification binary that consumes
  the engine. It is not part of the engine API and is not the game; keep all
  testbench input, scenarios, visuals and smoke assertions here.
- `Justfile` — short developer commands (`check`, `test`, `fmt`, `clippy`,
  `run`, `smoke`).
- `flake.nix` + `.envrc` — reproducible dev environment.
- `Cargo.toml` — workspace definitions, exact dependency versions, dev/release
  profiles (`dev`: `opt-level = 0`, `debug = 0`; `release`: `opt-level = 3`,
  `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`).

## Project rules

- Keep files small (~300 lines max). Split large modules by responsibility.
- `mod.rs` and `lib.rs` are for module declarations and re-exports only.
- One module, one responsibility. Major mechanics get their own crate.
- All code comments, doc comments, identifiers, log messages, and docs must be
  written in English.
- Use Bevy as the only ECS/runtime. The engine is Bevy-native; do not add Godot,
  GDExtension, or another ECS.
- Scale: 1 world unit = 1 meter. World coordinates are XZ; Y is height/up.
- Physics and gameplay run in `FixedUpdate` with a deterministic fixed step.
  Never depend on frame delta for simulation; clamp `dt` defensively.
- Model the 2.5D world as uniform vertical layer bands plus vertical intervals:
  - heights layers are uniform bands configured at physics setup through
    `PhysicsSettings.layer_height` and `layer_count`; the top layer extends
    upward;
  - every entity, solid prism, query, and broad-phase bucket belongs to a
    `LayerId` / layer bitmask; a collider's membership is derived from its
    vertical interval overlapping layer bands (explicit `with_layers` is an
    override for special multi-layer cases only);
  - **collisions between different layers must never be computed**: filter by
    layer membership/mask before any broad-phase pair, narrow-phase XZ test,
    overlap query, separation, push, impulse, or explosion response; different
    layers produce zero interactions even when XZ footprints overlap;
  - world geometry: solid prisms = XZ footprint (rect/OBB) + vertical interval
    `[min_y, max_y]` + layer membership; walkable height surfaces = flat/ramp
    `HeightArea`s with priority, `SurfaceMaterial { friction, viscosity }` and
    `SurfaceRole` (`Collision` or `VisualOnly`); visual-only elevations affect
    only model height, never colliders, layers, support or friction;
  - entities: XZ circle radius + vertical interval `[foot_y, foot_y + height]`
    + current height layer/mask;
  - within the same layer, also require vertical interval overlap;
  - the engine owns support, gravity and surface forces as separate systems:
    `Gravity` is a marker component, gravity is vacuum physics (mass ignored);
    friction is Coulomb-style mass-independent deceleration and viscosity is
    drag divided by mass, applied directly to grounded velocity; game input is
    game-owned and only writes velocity;
  - `SurfaceState { collision_y, visual_y, layer, layers, grounded, material }`
    is written by the support system every fixed tick; other systems place
    models by reading it, the engine does not own transforms/models;
  - step-up/step-down thresholds (meters) handle small walking changes; larger
    drops are airborne and fall under gravity without instant snapping;
  - explicit `TransitionLayer` commands remain for teleports/portals; normal
    stair/height transitions follow derived band membership automatically; no
    physics interaction across layers during a transition.
- No 3D physics engines and no raycasts along Y. Implement swept circle vs
  OBB/rect, circle vs circle, overlap/cast queries, and sliding in-house.
- All state changes go through ECS components/resources/messages. Commands
  (spawn, teleport, impulses, explosions) are queued and applied by systems in
  deterministic order.
- Use explicit system ordering via `Sets`/`.chain()`; avoid hidden ordering.
- Log every relevant action through the logging crate with `debug!` (and
  `info!`/`warn!`/`error!` where appropriate) so behavior can be reconstructed
  in tests.
- Determinism: iterate entities in stable order (sort by id) when applying
  collision resolution, separation, impulses, or explosions.
- Use exact dependency versions (no `^`/`~` ranges) for reproducible builds.
- Write unit tests for every new mechanic: height queries, layer bands,
  visual-only elevations, surface materials, friction/viscosity, gravity,
  swept collision, sliding, layer filtering, overlap separation,
  impulses/explosions, and deterministic tick behavior.
- Never put game/input/scenario logic into engine crates; use `testbench/` for
  verification scenarios and keep it clearly separate from the engine.
- Do not mutate unrelated files. Commit only your own changes after finishing a
  task; do not push.

## Done when

1. `just check` passes.
2. `just test` passes (and release tests when applicable).
3. If startup, testbench, or Bevy integration changed, `just smoke` / `just run`
   passes headlessly or launches without panics.
4. Only your own changes are committed.
