(function () {
  const field = window.TwoFive.model.field;
  const DT = 1 / 60;

  function makeBody(x, footY, opts) {
    opts = opts || {};
    return {
      x, z: 0, footY,
      velocityX: 0, velocityZ: 0, verticalVelocity: 0,
      radius: opts.radius || 0.4,
      height: opts.height || 1.5,
      mass: opts.mass || 1.0,
      kinematic: !!opts.kinematic,
      grounded: opts.grounded !== false,
      layer: opts.layer || 0,
      layersBits: 1,
      maskBits: opts.maskBits || 3,
      layersOverride: null,
    };
  }

  function makeSurface(footY, layer, grounded) {
    return {
      collisionY: footY,
      visualY: footY,
      layer,
      layersBits: 1,
      grounded,
      material: field.cloneMaterial(field.defaultMaterial),
      areaId: null,
    };
  }

  function makeEntity(id, body, gravity, surface) {
    return {
      id,
      StableId: { value: id },
      PhysicsBody: body || null,
      Gravity: gravity ? {} : null,
      SurfaceState: surface || null,
      StaticCollision: null,
    };
  }

  function createWorld() {
    const world = {
      settings: {
        dt: DT,
        maxTimestep: 1 / 20,
        gravity: 20.0,
        stepUp: 0.5,
        stepDown: 0.5,
        layerHeight: 2.0,
        layerCount: 2,
      },
      tick: 0,
      systemCursor: 0,
      silent: false,
      layerBases: [0, 0],
      areas: field.buildAreas(),
      entities: [],
      messages: [],
      lastAppliedMessages: [],
      log: [],
      tickCollisionCount: 0,
      stats: { ticks: 0, lastCollisions: 0, landings: 0 },
    };
    world.field = field.makeField(world);
    world.entities = [
      makeEntity(1, makeBody(-5.5, 0, {
        radius: 0.4, height: 1.5, mass: 1.0, kinematic: true, layer: 0,
      }), true, makeSurface(0, 0, true)),
      makeEntity(2, makeBody(3.2, 2.0, {
        radius: 0.45, height: 1.5, mass: 2.0, kinematic: false, layer: 1,
      }), true, makeSurface(2.0, 1, true)),
      makeEntity(3, makeBody(0.5, 3.2, {
        radius: 0.35, height: 1.0, mass: 0.5, kinematic: false, grounded: false, layer: 1,
      }), false, makeSurface(3.2, 1, false)),
      makeEntity(4, null, false, null),
    ];
    world.entities[3].StaticCollision = {
      minX: 5.7, maxX: 6.0, minY: 2.0, maxY: 3.2,
      layersBits: 1 << 1, maskBits: 1 << 1,
    };
    return world;
  }

  function findEntity(world, id) {
    return world.entities.find((e) => e.StableId && e.StableId.value === id) || null;
  }

  function physicsEntities(world) {
    return world.entities
      .filter((e) => e.PhysicsBody && e.StableId)
      .slice()
      .sort((a, b) => a.StableId.value - b.StableId.value);
  }

  function filtersInteract(aLayers, aMask, bLayers, bMask) {
    const common = aLayers & bLayers;
    return common !== 0 && (common & aMask) !== 0 && (common & bMask) !== 0;
  }

  function bodyInterval(body) {
    return [body.footY, body.footY + body.height];
  }

  window.TwoFive.model.world = {
    createWorld,
    makeBody,
    makeSurface,
    makeEntity,
    findEntity,
    physicsEntities,
    filtersInteract,
    bodyInterval,
  };
})();
