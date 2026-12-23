(function () {
  const model = window.TwoFive.model;
  const { field, world } = model;
  const SYSTEM_COUNT = 8;

  model.log = function (worldState, sys, text) {
    if (worldState.silent) return;
    worldState.log.push({ sys, text });
    if (worldState.log.length > 90) worldState.log.shift();
  };

  function logEvent(worldState, sys, text) {
    model.log(worldState, sys, text);
  }

  function runSystem(worldState, index) {
    switch (index) {
      case 0: model.kinematic.systemCommands(worldState); break;
      case 1: model.kinematic.systemInput(worldState); break;
      case 2: model.kinematic.systemSurfaceForces(worldState); break;
      case 3: model.kinematic.systemMovement(worldState); break;
      case 4: model.kinematic.systemOverlap(worldState); break;
      case 5: model.vertical.systemGravity(worldState); break;
      case 6: model.vertical.systemSupport(worldState); break;
      case 7: model.vertical.systemFinalize(worldState); break;
      default: break;
    }
  }

  function createWorld() {
    const w = world.createWorld();
    w.silent = true;
    runSystem(w, 6);
    w.silent = false;
    w.log = [];
    w.tick = 0;
    w.stats.ticks = 0;
    w.systemCursor = 0;
    return w;
  }

  function stepSystem(worldState) {
    const index = worldState.systemCursor;
    runSystem(worldState, index);
    worldState.systemCursor = (index + 1) % SYSTEM_COUNT;
    worldState.lastSystem = index;
    return index;
  }

  function stepTick(worldState) {
    const ran = [];
    if (worldState.systemCursor === 0) {
      for (let i = 0; i < SYSTEM_COUNT; i++) {
        ran.push(i);
        runSystem(worldState, i);
      }
    } else {
      while (worldState.systemCursor !== 0) {
        const index = worldState.systemCursor;
        ran.push(index);
        runSystem(worldState, index);
        worldState.systemCursor = (index + 1) % SYSTEM_COUNT;
      }
    }
    worldState.lastSystem = SYSTEM_COUNT - 1;
    worldState.systemCursor = 0;
    return ran;
  }

  model.SYSTEM_COUNT = SYSTEM_COUNT;
  model.createWorld = createWorld;
  model.runSystem = runSystem;
  model.stepSystem = stepSystem;
  model.stepTick = stepTick;
  model.logEvent = logEvent;
  model.formatLayers = field.formatLayers;
  model.layersForInterval = field.layersForInterval;
  model.firstLayer = field.firstLayer;
  model.bodyInterval = world.bodyInterval;

  window.TwoFiveWorld = model;
})();
