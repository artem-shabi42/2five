(function () {
  const model = window.TwoFive.model;
  const field = model.field;
  const { physicsEntities } = model.world;

  function systemGravity(world) {
    const s = world.settings;
    const dt = Math.min(s.dt, s.maxTimestep);
    for (const entity of physicsEntities(world)) {
      const body = entity.PhysicsBody;
      if (!entity.Gravity || body.grounded) continue;
      const oldFoot = body.footY;
      const newVelocity = body.verticalVelocity - s.gravity * dt;
      const newY = oldFoot + newVelocity * dt;
      const travel = Math.max(0, oldFoot - newY);
      const mask = body.maskBits || 3;
      const support = field.supportBelow(world, mask, body.x, oldFoot, travel + 1e-3);
      if (support && newY <= support.height + 1e-4) {
        body.footY = support.height;
        body.verticalVelocity = 0;
        body.grounded = true;
        body.layer = support.layer;
        world.stats.landings += 1;
        model.log(world, 5, "#" + entity.id + " landed on layer " + support.layer + " at y=" + support.height.toFixed(2));
      } else {
        body.footY = newY;
        body.verticalVelocity = newVelocity;
      }
    }
  }

  function systemSupport(world) {
    const s = world.settings;
    for (const entity of physicsEntities(world)) {
      const body = entity.PhysicsBody;
      const state = entity.SurfaceState;
      if (!state) continue;
      const oldGrounded = body.grounded;
      const oldLayer = body.layer;
      const oldArea = state.areaId || null;
      let material = field.cloneMaterial(field.defaultMaterial);
      let supportLayer = body.layer;
      let areaId = null;

      if (body.grounded) {
        const probeOrigin = body.footY + s.stepUp;
        const maxDistance = s.stepUp + s.stepDown + 1e-3;
        const mask = body.maskBits || 3;
        const support = field.supportBelow(world, mask, body.x, probeOrigin, maxDistance);
        if (support) {
          const climb = support.height - body.footY;
          const drop = body.footY - support.height;
          if (climb <= s.stepUp + 1e-4 && drop <= s.stepDown + 1e-4) {
            body.footY = support.height;
            body.verticalVelocity = 0;
            body.grounded = true;
            supportLayer = support.layer;
            material = support.material;
            areaId = support.areaId;
          } else {
            body.grounded = false;
          }
        } else {
          body.grounded = false;
        }
      }

      let derived = field.layersForInterval(body.footY, body.height, s.layerHeight, s.layerCount);
      if (body.layersOverride !== null && body.layersOverride !== undefined) {
        derived = body.layersOverride;
      }
      body.layersBits = derived;
      if (body.grounded) {
        body.layer = supportLayer;
      } else if (body.layersOverride === null || body.layersOverride === undefined) {
        body.layer = field.firstLayer(body.layersBits);
      }

      const visualY = body.grounded ? field.visualHeightAt(world, supportLayer, body.x) : body.footY;
      state.collisionY = body.footY;
      state.visualY = visualY;
      state.layer = body.layer;
      state.layersBits = body.layersBits;
      state.grounded = body.grounded;
      state.material = material;
      state.areaId = areaId;

      if (oldGrounded !== body.grounded || oldLayer !== body.layer || oldArea !== areaId) {
        model.log(
          world,
          6,
          "#" + entity.id + " grounded=" + body.grounded
            + " layer=" + body.layer
            + " layers=" + field.formatLayers(body.layersBits)
            + " collision_y=" + body.footY.toFixed(2)
            + " visual_y=" + visualY.toFixed(2)
        );
      }
    }
  }

  function systemFinalize(world) {
    world.tick += 1;
    world.stats.ticks = world.tick;
    world.stats.lastCollisions = world.tickCollisionCount;
    world.tickCollisionCount = 0;
    if (!world.silent) {
      const bodies = world.entities.filter((e) => e.PhysicsBody).length;
      model.log(world, 7, "tick=" + world.tick + " bodies=" + bodies + " collisions=" + world.stats.lastCollisions);
    }
  }

  model.vertical = { systemGravity, systemSupport, systemFinalize };
})();
