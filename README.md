# 2five

Standalone deterministic 2.5D collision/physics engine for Bevy.

The world is a top-down XZ plane with height on Y. Height layers are uniform
vertical bands configured at physics setup (`PhysicsSettings.layer_height` /
`layer_count`). A collider's layer membership is derived from its vertical
interval overlapping those bands, then filtered by `LayerMask` membership and
interaction masks. Two objects interact only on a shared membership layer
allowed by both masks and with overlapping vertical intervals; different layers
never interact even when XZ footprints overlap. Physics runs in Bevy's
`FixedUpdate` at 60 Hz with a defensive timestep clamp.

The engine itself is not a game: input, scenarios and visuals live in the
separate top-level `testbench/` binary.

## Features

- **Height surfaces** (`height`): flat/ramp `HeightArea`s with priority,
  `SurfaceMaterial { friction, viscosity }`, and `SurfaceRole` (`Collision` or
  `VisualOnly`). Visual-only elevations affect only model height, never
  colliders, support, layers or friction.
- **Support and layers** (`engine`): `support_below` queries, uniform layer
  bands, derived multi-layer collider coverage, step-up/step-down thresholds.
- **Gravity** (`engine`): separate system that processes entities carrying the
  `Gravity` marker. Vacuum physics: acceleration from config, mass ignored, no
  air drag or instant snap on drops.
- **Ground friction and viscosity** (`dynamics` + `engine`): applied directly
  to grounded bodies' velocity. Friction deceleration is mass-independent;
  viscosity is divided by mass so heavier bodies slow less. The engine never
  reads input; game systems write body velocity in `PhysicsSet::Input`.
- **Model heights** (`engine`): `SurfaceState { collision_y, visual_y, layer,
  layers, grounded, material }` is written every fixed tick for another system
  to position models.
- **Collision** (`collision` + `dynamics`): swept circle vs rect/OBB, sliding,
  circle-circle separation, multi-layer filters, impulses and explosions.
- **Particles** (`particles`): static `ParticleSpace` of OBB prisms with
  `VerticalInterval` tops and `LayerFilter` membership, uniform-grid broad phase
  without per-query allocations, 3D particle state (`ParticleBody { position,
  velocity, radius }`), swept side-wall/roof/floor collisions with restitution,
  drag/gravity integration and stack-allocated hit events (`ParticleHit`).
- **Static restitution** (`dynamics`): per-body `DynamicBody::restitution`
  (`with_restitution`, default `0`) bounces normal velocity and remaining
  displacement off static prisms during swept movement; layer, interval and
  step-up filtering apply before restitution, and contact order stays
  deterministic by `toi`/prism id.

## Architecture

- `crates/logging` — `debug!`, `info!`, `warn!`, `error!` macros. `debug!` is a
  no-op in release builds.
- `crates/collision` — pure geometry/math: circles, rects, OBBs, layer filters,
  swept circle vs rect/OBB, sliding contacts, ray casts, spatial hash.
- `crates/height` — pure 2.5D height model: layers, vertical intervals, bands,
  flat/ramp areas with priority, `SurfaceMaterial`, `SurfaceRole`,
  `height_at`, `visual_height_at`, `support_below`, `gravity_integrate`.
- `crates/dynamics` — pure dynamic simulation: static prisms, circle bodies,
  swept sliding movement, separation/response, surface friction/viscosity
  helpers, deterministic impulses/explosions.
- `crates/particles` — pure particle collision layer: static prism space with
  broad-phase grid, side/roof/floor swept collisions, restitution/tangential
  damping, gravity/drag step and deterministic stack-allocated hit events.
- `crates/engine` — Bevy integration: components (`PhysicsBody`, `Gravity`,
  `SurfaceState`, `StableId`, `StaticCollision`), resources (`HeightMap`,
  `PhysicsSettings`, `EngineStats`), queued messages (`SpawnBody`,
  `SpawnPrism`, `MoveBody`, `TransitionLayer`, `ApplyImpulse`, `Explode`),
  and chained systems in `FixedUpdate`: commands, game input slot, surface
  forces, movement, overlap, gravity, support, finalize.
- `testbench/` — separate verification binary: interactive angled-3D view and
  headless `--smoke` scenario. Not part of the engine API.

## Testbench

`testbench/` renders a two-layer arena with stairs, crates, a visual-only bump
and ice/bush surfaces. It consumes the engine like a game would: input writes
body velocities in `PhysicsSet::Input`, and a model-placement system reads
`SurfaceState.visual_y`.

Controls:

- `W` / `A` / `S` / `D` — accelerate the kinematic player
- `Space` — explosion centered on the player's current layer
- `Q` — multi-layer upward strike hitting both layer 0 and layer 1
- `E` — apply an impulse to the nearest same-layer enemy
- `R` — teleport/reset the player to layer 0

## Commands

```sh
just check        # cargo check --workspace --all-targets
just test         # cargo test --workspace
just test-release # cargo test --workspace --release
just fmt          # cargo fmt --all
just clippy       # cargo clippy --workspace --all-targets -- -D warnings
just build        # cargo build --workspace
just run          # cargo run -p testbench
just smoke        # cargo run -p testbench -- --smoke
```

## Interactive site

`site/index.html` is a single interactive ECS schematic of the engine and
where its components live: engine component palette (`StableId`, `PhysicsBody`,
`Gravity`, `SurfaceState`, `StaticCollision`), entities and Bevy archetypes,
systems with their `Query` signatures, resources and messages. Click nodes to
inspect connections, add or remove `Gravity` / `SurfaceState` to see query
matching and archetypes update, and step one system or a whole tick to watch
live component values change. RU/EN switching and a dark theme toggle are
included. Open `site/index.html` directly or serve the folder:

```sh
python3 -m http.server -d site 8000
```
