# 2five

Standalone deterministic 2.5D collision/physics engine for Bevy.

The world is a top-down XZ plane with height on Y. Geometry and entities belong
to explicit height layers (`LayerId` + `LayerMask`). Different layers never
interact: layer filters and vertical interval overlap are checked before any
broad-phase pair, narrow-phase test, separation, impulse, or explosion. Physics
runs in Bevy's `FixedUpdate` at 60 Hz with a defensive timestep clamp.

## Architecture

- `crates/logging` — `debug!`, `info!`, `warn!`, `error!` macros. `debug!` is a
  no-op in release builds.
- `crates/collision` — pure geometry/math: circles, rects, OBBs, layer filters,
  swept circle vs rect/OBB, sliding contacts, ray casts, and a layer-partitioned
  spatial hash.
- `crates/height` — pure 2.5D height model: layers, vertical intervals, flat and
  ramp areas with priority, proportional height smoothing, step-up threshold,
  gravity for drops, and ramp/stairs/teleport transition helpers.
- `crates/dynamics` — pure dynamic simulation: static prisms, dynamic circles,
  swept sliding movement, circle-circle separation/response, deterministic
  ordering by body id, and layer-filtered radial impulses/explosions.
- `crates/engine` — Bevy integration: components, resources, queued ECS
  messages (`SpawnBody`, `SpawnPrism`, `TeleportBody`, `TransitionLayer`,
  `ApplyImpulse`, `Explode`), and chained systems in `FixedUpdate`.
- `crates/demo` — interactive two-layer Bevy demo and headless smoke scenario.

## Demo

The demo has two overlapping height layers: a ground arena (layer 0) and an
upper platform (layer 1). The player climbs stairs from layer 0 to layer 1 using
the 0.5 m step-up threshold. Layer 0 walls/obstacles do not affect layer 1
bodies, and explosions only affect bodies on the same layer and overlapping
vertical interval.

Controls:

- `W` / `A` / `S` / `D` — move the kinematic player
- `Space` — explosion centered on the player's current layer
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
just run          # cargo run -p demo
just smoke        # cargo run -p demo -- --smoke
```
