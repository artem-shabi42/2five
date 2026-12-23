(function () {
  const COMPONENTS = [
    {
      id: "StableId",
      fields: "value: u64",
      descKey: "compStableIdText",
      toggleable: false,
    },
    {
      id: "PhysicsBody",
      fields: "position: Vec2, velocity: Vec2,\nfoot_y, vertical_velocity,\nradius, height, mass,\nkinematic, grounded,\nlayer, layers, mask",
      descKey: "compPhysicsBodyText",
      toggleable: false,
    },
    {
      id: "Gravity",
      fields: "(нет полей — маркер)",
      descKey: "compGravityText",
      toggleable: true,
    },
    {
      id: "SurfaceState",
      fields: "collision_y, visual_y,\nlayer, layers, grounded,\nmaterial: SurfaceMaterial",
      descKey: "compSurfaceStateText",
      toggleable: true,
    },
    {
      id: "StaticCollision",
      fields: "StaticPrism {\n  footprint: Obb,\n  interval: VerticalInterval,\n  filter: LayerFilter,\n}",
      descKey: "compStaticCollisionText",
      toggleable: false,
    },
  ];

  const RESOURCES = [
    { id: "HeightMap", fields: "HeightField { areas, materials }", descKey: "resHeightMapText" },
    { id: "PhysicsSettings", fields: "gravity, step_up, step_down,\nlayer_height, layer_count", descKey: "resSettingsText" },
    { id: "EngineStats", fields: "ticks, lastCollisions, landings", descKey: "resStatsText" },
    { id: "NextStableId", fields: "next_body: u64\nnext_prism: u64", descKey: "resNextIdText" },
  ];

  const SYSTEMS = [
    {
      id: 0, game: false, match: null, messagesRead: true,
      query: "MessageReader<SpawnBody, TeleportBody,\n  ApplyImpulse, ...>\n+ Commands",
      required: [], optional: [],
      componentsRead: [],
      componentsWrite: ["StableId", "PhysicsBody", "Gravity", "SurfaceState", "StaticCollision"],
      resourcesRead: ["PhysicsSettings"], resourcesWrite: ["NextStableId"],
    },
    {
      id: 1, game: true, match: "PB", messagesRead: false,
      query: "Query<&mut PhysicsBody>\n// игровые системы ввода",
      required: ["PhysicsBody"], optional: [],
      componentsRead: ["PhysicsBody"], componentsWrite: ["PhysicsBody"],
      resourcesRead: [], resourcesWrite: [],
    },
    {
      id: 2, game: false, match: "PB_SS", messagesRead: false,
      query: "Query<(&PhysicsBody, &SurfaceState)>\n+ Res<PhysicsSettings>",
      required: ["PhysicsBody", "SurfaceState"], optional: [],
      componentsRead: ["PhysicsBody", "SurfaceState"],
      componentsWrite: ["PhysicsBody"],
      resourcesRead: ["PhysicsSettings"], resourcesWrite: [],
    },
    {
      id: 3, game: false, match: "PB", messagesRead: false,
      query: "Query<(&StableId, &mut PhysicsBody)>\n+ Query<&StaticCollision>\n+ Res<PhysicsSettings>",
      required: ["StableId", "PhysicsBody"], optional: [],
      componentsRead: ["StableId", "PhysicsBody", "StaticCollision"],
      componentsWrite: ["PhysicsBody"],
      resourcesRead: ["PhysicsSettings"], resourcesWrite: ["EngineStats"],
    },
    {
      id: 4, game: false, match: "PB", messagesRead: false,
      query: "Query<(&StableId, &mut PhysicsBody)>",
      required: ["StableId", "PhysicsBody"], optional: [],
      componentsRead: ["StableId", "PhysicsBody"],
      componentsWrite: ["PhysicsBody"],
      resourcesRead: [], resourcesWrite: ["EngineStats"],
    },
    {
      id: 5, game: false, match: "PB", messagesRead: false,
      query: "Query<(&StableId, &mut PhysicsBody,\n  Option<&Gravity>)>\n+ Res<HeightMap> + Res<PhysicsSettings>",
      required: ["StableId", "PhysicsBody"], optional: ["Gravity"],
      componentsRead: ["StableId", "PhysicsBody", "Gravity"],
      componentsWrite: ["PhysicsBody"],
      resourcesRead: ["HeightMap", "PhysicsSettings"], resourcesWrite: ["EngineStats"],
    },
    {
      id: 6, game: false, match: "PB_SS", messagesRead: false,
      query: "Query<(&StableId, &mut PhysicsBody,\n  &mut SurfaceState)>\n+ Res<HeightMap> + Res<PhysicsSettings>",
      required: ["StableId", "PhysicsBody", "SurfaceState"], optional: [],
      componentsRead: ["StableId", "PhysicsBody", "SurfaceState"],
      componentsWrite: ["PhysicsBody", "SurfaceState"],
      resourcesRead: ["HeightMap", "PhysicsSettings"], resourcesWrite: [],
    },
    {
      id: 7, game: false, match: "PB", messagesRead: false,
      query: "Query<&StableId, With<PhysicsBody>>\n+ Query<&StaticCollision>\n+ ResMut<EngineStats>",
      required: ["StableId", "PhysicsBody"], optional: [],
      componentsRead: ["StableId", "PhysicsBody", "StaticCollision"],
      componentsWrite: [],
      resourcesRead: [], resourcesWrite: ["EngineStats"],
    },
    {
      id: 8, game: true, match: "PB_SS", messagesRead: false,
      query: "Query<(&PhysicsBody, &SurfaceState,\n  &mut Transform)>",
      required: ["PhysicsBody", "SurfaceState"], optional: [],
      componentsRead: ["PhysicsBody", "SurfaceState"],
      componentsWrite: [],
      resourcesRead: [], resourcesWrite: [],
    },
  ];

  function hasComponent(entity, id) {
    return !!(entity && entity[id]);
  }

  function matchesEntity(system, entity) {
    if (!system || !system.match) return false;
    if (system.match === "PB") return hasComponent(entity, "PhysicsBody");
    if (system.match === "PB_SS") {
      return hasComponent(entity, "PhysicsBody") && hasComponent(entity, "SurfaceState");
    }
    return false;
  }

  function matchingEntities(world, system) {
    return world.entities.filter((entity) => matchesEntity(system, entity));
  }

  function systemUsesComponent(system, compId) {
    return system.required.includes(compId)
      || system.optional.includes(compId)
      || system.componentsRead.includes(compId)
      || system.componentsWrite.includes(compId);
  }

  function systemsUsingComponent(compId) {
    return SYSTEMS.filter((system) => systemUsesComponent(system, compId));
  }

  function systemsUsingResource(resId) {
    return SYSTEMS.filter((system) => system.resourcesRead.includes(resId) || system.resourcesWrite.includes(resId));
  }

  function entitiesWithComponent(world, compId) {
    return world.entities.filter((entity) => hasComponent(entity, compId));
  }

  function entitiesMatchingQuery(world, system) {
    return matchingEntities(world, system);
  }

  window.TwoFive.ecs = window.TwoFive.ecs || {};
  window.TwoFive.ecs.schema = {
    COMPONENTS,
    RESOURCES,
    SYSTEMS,
    SYSTEM_COUNT: 8,
    hasComponent,
    matchesEntity,
    matchingEntities,
    systemUsesComponent,
    systemsUsingComponent,
    systemsUsingResource,
    entitiesWithComponent,
    entitiesMatchingQuery,
  };
})();
