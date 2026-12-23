(function () {
  const model = window.TwoFive.model;
  const field = model.field;
  const worldLib = model.world;
  const { findEntity, physicsEntities, filtersInteract } = worldLib;

  function systemCommands(world) {
    if (world.messages.length === 0) return;
    world.lastAppliedMessages = [];
    const queue = world.messages.splice(0, world.messages.length);
    for (const msg of queue) {
      if (msg.type === "TeleportBody") {
        const entity = findEntity(world, msg.entityId);
        if (!entity || !entity.PhysicsBody) continue;
        const body = entity.PhysicsBody;
        body.x = msg.x;
        body.footY = msg.footY !== null && msg.footY !== undefined
          ? msg.footY
          : field.collisionHeightAt(world, body.layer, msg.x);
        body.verticalVelocity = 0;
        body.grounded = true;
        if (msg.clearVelocity) body.velocityX = 0;
        world.lastAppliedMessages.push("TeleportBody #" + msg.entityId);
        model.log(world, 0, "TeleportBody #" + msg.entityId + " -> x=" + body.x.toFixed(2) + ", foot_y=" + body.footY.toFixed(2));
      } else if (msg.type === "ApplyImpulse") {
        const entity = findEntity(world, msg.entityId);
        if (!entity || !entity.PhysicsBody) continue;
        const body = entity.PhysicsBody;
        const invMass = body.kinematic || body.mass <= 0 ? 0 : 1 / body.mass;
        world.lastAppliedMessages.push("ApplyImpulse #" + msg.entityId);
        if (invMass > 0) {
          body.velocityX += msg.impulseX * invMass;
          model.log(world, 0, "ApplyImpulse #" + msg.entityId + " impulse=" + msg.impulseX.toFixed(1) + " -> vx=" + body.velocityX.toFixed(2));
        } else {
          model.log(world, 0, "ApplyImpulse #" + msg.entityId + " ignored: kinematic inv_mass=0");
        }
      }
    }
  }

  function systemInput() {
    // Game-owned slot: UI writes body.velocity directly, like a game input system.
  }

  function systemSurfaceForces(world) {
    const s = world.settings;
    const dt = Math.min(s.dt, s.maxTimestep);
    for (const entity of physicsEntities(world)) {
      const body = entity.PhysicsBody;
      const surface = entity.SurfaceState;
      if (!body.grounded || !surface || !surface.grounded) continue;
      const before = body.velocityX;
      const speed = Math.abs(before);
      if (speed > 1e-8) {
        const friction = Math.max(0, surface.material.friction);
        const viscosity = Math.max(0, surface.material.viscosity);
        const decel = friction * Math.abs(s.gravity) * dt;
        const newSpeed = Math.max(0, speed - decel);
        body.velocityX = before * (newSpeed / speed);
        if (viscosity > 0) {
          const factor = Math.max(0, Math.min(1, 1 - viscosity * dt / Math.max(body.mass, 1e-6)));
          body.velocityX *= factor;
        }
      }
      if (Math.abs(body.velocityX - before) > 1e-5) {
        model.log(
          world,
          2,
          "#" + entity.id + " vx " + before.toFixed(2) + " -> " + body.velocityX.toFixed(2)
            + " (f=" + surface.material.friction.toFixed(2)
            + ", visc=" + surface.material.viscosity.toFixed(2) + ")"
        );
      }
    }
  }

  function prismBlocks(prism, body, settings) {
    if (!filtersInteract(body.layersBits, body.maskBits, prism.layersBits, prism.maskBits)) return false;
    const minY = body.footY;
    const maxY = body.footY + body.height;
    if (!(Math.max(minY, prism.minY) < Math.min(maxY, prism.maxY))) return false;
    if (settings.stepUp > 0
      && prism.minY <= minY + 1e-4
      && prism.maxY - minY <= settings.stepUp + 1e-4) {
      return false;
    }
    return true;
  }

  function systemMovement(world) {
    const s = world.settings;
    const dt = Math.min(s.dt, s.maxTimestep);
    const prisms = world.entities
      .filter((e) => e.StaticCollision && e.StableId)
      .map((e) => ({ id: e.id, prism: e.StaticCollision }))
      .sort((a, b) => a.id - b.id);
    for (const entity of physicsEntities(world)) {
      const body = entity.PhysicsBody;
      if (Math.abs(body.velocityX) <= 1e-12) continue;
      let targetX = body.x + body.velocityX * dt;
      for (const item of prisms) {
        const prism = item.prism;
        if (!prismBlocks(prism, body, s)) continue;
        const minX = prism.minX - body.radius;
        const maxX = prism.maxX + body.radius;
        if (targetX > minX && targetX < maxX) {
          if (body.velocityX > 0 && body.x <= minX + 1e-4) {
            targetX = minX;
            body.velocityX = 0;
            world.tickCollisionCount += 1;
            model.log(world, 3, "#" + entity.id + " hit prism #" + item.id + " at x=" + targetX.toFixed(2));
            break;
          }
          if (body.velocityX < 0 && body.x >= maxX - 1e-4) {
            targetX = maxX;
            body.velocityX = 0;
            world.tickCollisionCount += 1;
            model.log(world, 3, "#" + entity.id + " hit prism #" + item.id + " at x=" + targetX.toFixed(2));
            break;
          }
        }
      }
      body.x = targetX;
    }
  }

  function systemOverlap(world) {
    const list = physicsEntities(world);
    const restitution = 0.15;
    let anyLogged = false;
    for (let i = 0; i < list.length; i++) {
      for (let j = i + 1; j < list.length; j++) {
        const a = list[i];
        const b = list[j];
        const ab = a.PhysicsBody;
        const bb = b.PhysicsBody;
        if (!filtersInteract(ab.layersBits, ab.maskBits, bb.layersBits, bb.maskBits)) continue;
        if (!(Math.max(ab.footY, bb.footY) < Math.min(ab.footY + ab.height, bb.footY + bb.height))) continue;
        const dx = bb.x - ab.x;
        const dist = Math.abs(dx);
        const minDist = ab.radius + bb.radius;
        if (dist >= minDist) continue;
        const normal = dx >= 0 ? 1 : -1;
        const depth = minDist - dist;
        const invA = ab.kinematic ? 0 : (ab.mass > 0 ? 1 / ab.mass : 0);
        const invB = bb.kinematic ? 0 : (bb.mass > 0 ? 1 / bb.mass : 0);
        const invSum = invA + invB;
        if (invSum <= 0) continue;
        const shareA = invA / invSum;
        const shareB = invB / invSum;
        ab.x -= normal * depth * shareA;
        bb.x += normal * depth * shareB;
        const rel = bb.velocityX - ab.velocityX;
        const closing = rel * normal;
        if (closing < 0) {
          const impulse = -(1 + restitution) * closing / invSum;
          ab.velocityX -= normal * impulse * invA;
          bb.velocityX += normal * impulse * invB;
        }
        world.tickCollisionCount += 1;
        if (!anyLogged) {
          model.log(world, 4, "separated #" + a.id + " and #" + b.id + " depth=" + depth.toFixed(2));
          anyLogged = true;
        }
      }
    }
  }

  model.kinematic = { systemCommands, systemInput, systemSurfaceForces, systemMovement, systemOverlap };
})();
