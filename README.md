# 2five

Standalone deterministic 2.5D collision/physics engine for Bevy.

The world is a top-down XZ plane with height on Y. Geometry and entities belong
to explicit height layers (`LayerId` + `LayerMask`). A `LayerFilter` has a
membership mask (`layers`) and an interaction mask (`mask`): two objects
interact only on a shared membership layer allowed by both masks, and also need
overlapping vertical intervals. Single-layer objects on different layers never
interact, while multi-layer colliders/queries (for example an upward sword
strike or an explosion spanning several layers) can hit all covered layers.
Physics runs in Bevy's `FixedUpdate` at 60 Hz with a defensive timestep clamp.

## Architecture

- `crates/logging` — `debug!`, `info!`, `warn!`, `error!` macros. `debug!` is a
  no-op in release builds.
- `crates/collision` — pure geometry/math: circles, rects, OBBs, single- and
  multi-layer filters, swept circle vs rect/OBB, sliding contacts, ray casts,
  and a layer-partitioned spatial hash that indexes multi-layer objects in
  every covered layer bucket.
- `crates/height` — pure 2.5D height model and queries: layers, vertical
  intervals, flat/ramp areas with priority, `height_at`, `support_below`,
  `smoothing_step` and `gravity_integrate`. Gameplay thresholds and layer
  transition rules are not baked into this crate; the game passes them in.
- `crates/dynamics` — pure dynamic simulation: static prisms, dynamic circles,
  swept sliding movement, circle-circle separation/response, deterministic
  ordering by body id, and layer-filtered radial impulses/explosions.
- `crates/engine` — Bevy integration: components, resources, queued ECS
  messages (`SpawnBody`, `SpawnPrism`, `TeleportBody`, `TransitionLayer`,
  `ApplyImpulse`, `Explode`), multi-layer builders (`with_layers`,
  `Explode::multi_layer`), and chained systems in `FixedUpdate`. Height/falling
  policy is left to game systems; the demo implements it in `height_policy.rs`.
- `crates/demo` — interactive two-layer Bevy demo and headless smoke scenario.

## Demo

The demo is a 2.5D top-down arena rendered in 3D with an angled camera so height
is visible. It has two overlapping height layers: a ground arena (layer 0) with
blocks/crates and an upper platform (layer 1) with rails and a crate. A visible
five-step staircase climbs from layer 0 to layer 1 using the 0.5 m step-up
threshold. Layer 0 walls/obstacles do not affect layer 1 bodies, and explosions
only affect bodies on the same layer and overlapping vertical interval.

Controls:

- `W` / `A` / `S` / `D` — move the kinematic player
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
just run          # cargo run -p demo
just smoke        # cargo run -p demo -- --smoke
```

## Interactive site

`site/index.html` is a self-contained, plain-language explanation page with live
RU/EN switching, a layer/mask playground and a height-policy stairs demo. Open it
directly or serve the folder:

```sh
python3 -m http.server -d site 8000
```
