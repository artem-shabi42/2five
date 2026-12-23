(function () {
  const tf = window.TwoFive;
  const model = tf.model;
  const C = tf.world.canvas;
  const INSP = tf.world.inspector;
  const CTRL = tf.world.controls;

  const SPOTS = {
    ground: { x: -5.5, footY: 0.0 },
    ice: { x: -6.9, footY: 0.0 },
    bush: { x: -3.0, footY: 0.0 },
    bump: { x: -4.5, footY: 0.0 },
    stairs: { x: -0.8, footY: 0.8 },
    platform: { x: 3.2, footY: 2.0 },
    air: { x: -4.5, footY: 3.2 },
  };

  function init() {
    const canvas = document.getElementById("world-canvas");
    if (!canvas) return;
    const t = tf.i18n.t;

    const refs = {
      play: document.getElementById("world-play"),
      stepTick: document.getElementById("world-step-tick"),
      stepSystem: document.getElementById("world-step-system"),
      reset: document.getElementById("world-reset"),
      tick: document.getElementById("world-tick"),
      next: document.getElementById("world-next-system"),
      pipeline: document.getElementById("system-pipeline"),
      detail: document.getElementById("system-detail"),
      chips: document.getElementById("entity-chips"),
      inspector: document.getElementById("entity-inspector"),
      inputMinus: document.getElementById("input-minus"),
      inputPlus: document.getElementById("input-plus"),
      inputStop: document.getElementById("input-stop"),
      msgImpulse: document.getElementById("msg-impulse"),
      queue: document.getElementById("message-queue"),
      presets: Array.from(document.querySelectorAll("[data-preset-spot]")),
      gravity: document.getElementById("setting-gravity"),
      gravityOut: document.getElementById("setting-gravity-out"),
      stepUp: document.getElementById("setting-step-up"),
      stepUpOut: document.getElementById("setting-step-up-out"),
      stepDown: document.getElementById("setting-step-down"),
      stepDownOut: document.getElementById("setting-step-down-out"),
      statTicks: document.getElementById("stat-ticks"),
      statCollisions: document.getElementById("stat-collisions"),
      statLandings: document.getElementById("stat-landings"),
      heightMap: document.getElementById("height-map-list"),
      trace: document.getElementById("trace-log"),
    };
    const settingsInputs = {
      gravity: refs.gravity,
      gravityOut: refs.gravityOut,
      stepUp: refs.stepUp,
      stepUpOut: refs.stepUpOut,
      stepDown: refs.stepDown,
      stepDownOut: refs.stepDownOut,
    };
    const stats = {
      ticks: refs.statTicks,
      collisions: refs.statCollisions,
      landings: refs.statLandings,
    };

    let world = model.createWorld();
    let selectedId = 1;
    let playing = false;
    let acc = 0;
    let lastFrame = performance.now();
    let dirty = true;
    const pipeline = tf.world.pipeline.init(refs.pipeline, refs.detail);

    function selectedEntity() {
      return model.world.findEntity(world, selectedId);
    }

    function selectedBody() {
      const e = selectedEntity();
      return e && e.PhysicsBody ? e.PhysicsBody : null;
    }

    function buildChips() {
      refs.chips.textContent = "";
      for (const entity of world.entities) {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "entity-chip" + (entity.id === selectedId ? " is-selected" : "");
        btn.dataset.entity = String(entity.id);
        btn.textContent = "#" + entity.id + " " + t("entity" + entity.id);
        btn.addEventListener("click", () => selectEntity(entity.id));
        refs.chips.appendChild(btn);
      }
    }

    function updateChips() {
      refs.chips.querySelectorAll(".entity-chip").forEach((btn) => {
        btn.classList.toggle("is-selected", Number(btn.dataset.entity) === selectedId);
      });
    }

    function updateControlAvailability() {
      const hasBody = !!selectedBody();
      [refs.inputMinus, refs.inputPlus, refs.inputStop, refs.msgImpulse].forEach((btn) => {
        if (btn) btn.disabled = !hasBody;
      });
      refs.presets.forEach((btn) => { btn.disabled = !hasBody; });
    }

    function syncUI() {
      const current = selectedEntity();
      INSP.update(current);
      CTRL.renderMessageQueue(world, refs.queue, t);
      CTRL.renderTrace(world, refs.trace, t);
      CTRL.updateStats(world, stats);
      pipeline.setState(world);
      refs.tick.textContent = t("tickLabel", { tick: world.tick });
      refs.next.textContent = t("nextSystem", { name: t("sys" + world.systemCursor + "Title") });
      refs.play.textContent = t(playing ? "pause" : "play");
      updateControlAvailability();
      dirty = false;
    }

    function refreshStatic() {
      CTRL.renderHeightMap(world, refs.heightMap, t);
      CTRL.syncSettings(world, settingsInputs);
      buildChips();
      INSP.build(selectedEntity());
      pipeline.rebuild();
      syncUI();
    }

    function selectEntity(id) {
      selectedId = id;
      INSP.build(selectedEntity());
      updateChips();
      syncUI();
      dirty = true;
    }

    function finishTick() {
      model.stepTick(world);
      dirty = true;
    }

    function afterAction() {
      if (!playing) finishTick();
      dirty = true;
    }

    canvas.addEventListener("click", (event) => {
      const id = C.hitTest(canvas, event);
      if (id !== null) selectEntity(id);
    });

    refs.play.addEventListener("click", () => {
      playing = !playing;
      lastFrame = performance.now();
      acc = 0;
      dirty = true;
    });

    refs.stepSystem.addEventListener("click", () => {
      playing = false;
      const ran = model.stepSystem(world);
      pipeline.inspect(ran);
      dirty = true;
    });

    refs.stepTick.addEventListener("click", () => {
      playing = false;
      finishTick();
      pipeline.inspect(model.SYSTEM_COUNT - 1);
    });

    refs.reset.addEventListener("click", () => {
      playing = false;
      acc = 0;
      world = model.createWorld();
      selectedId = 1;
      refreshStatic();
      dirty = true;
    });

    function applyInput(delta) {
      const body = selectedBody();
      if (!body) return;
      if (delta === "stop") body.velocityX = 0;
      else body.velocityX += delta;
      model.logEvent(world, 1, "Input(game) #" + selectedId + " vx=" + body.velocityX.toFixed(2));
      afterAction();
    }

    refs.inputMinus.addEventListener("click", () => applyInput(-1));
    refs.inputPlus.addEventListener("click", () => applyInput(1));
    refs.inputStop.addEventListener("click", () => applyInput("stop"));

    refs.msgImpulse.addEventListener("click", () => {
      if (!selectedBody()) return;
      world.messages.push({ type: "ApplyImpulse", entityId: selectedId, impulseX: 4 });
      afterAction();
    });

    refs.presets.forEach((btn) => {
      btn.addEventListener("click", () => {
        if (!selectedBody()) return;
        const spot = SPOTS[btn.dataset.presetSpot];
        if (!spot) return;
        world.messages.push({
          type: "TeleportBody",
          entityId: selectedId,
          x: spot.x,
          footY: spot.footY,
          clearVelocity: true,
        });
        afterAction();
      });
    });

    refs.inspector.addEventListener("input", (event) => {
      if (event.target.id !== "inspector-mass") return;
      const body = selectedBody();
      if (!body) return;
      body.mass = Math.max(0.1, Number(event.target.value));
      dirty = true;
    });

    refs.inspector.addEventListener("click", (event) => {
      if (event.target.id !== "inspector-gravity-toggle") return;
      const entity = selectedEntity();
      if (!entity || !entity.PhysicsBody) return;
      entity.Gravity = entity.Gravity ? null : {};
      model.logEvent(world, 1, "Game: Gravity marker " + (entity.Gravity ? "added" : "removed") + " on #" + entity.id);
      afterAction();
    });

    function bindSetting(input, out, key, decimals) {
      if (!input) return;
      input.addEventListener("input", () => {
        const value = Number(input.value);
        world.settings[key] = value;
        if (out) out.textContent = value.toFixed(decimals);
        dirty = true;
      });
    }
    bindSetting(refs.gravity, refs.gravityOut, "gravity", 1);
    bindSetting(refs.stepUp, refs.stepUpOut, "stepUp", 2);
    bindSetting(refs.stepDown, refs.stepDownOut, "stepDown", 2);

    tf.i18n.onChange(() => {
      refreshStatic();
      dirty = true;
    });

    function frame(now) {
      const realDt = Math.min(0.05, Math.max(0, (now - lastFrame) / 1000));
      lastFrame = now;
      if (playing) {
        acc += realDt;
        const dt = world.settings.dt;
        let steps = 0;
        while (acc >= dt && steps < 4) {
          model.stepTick(world);
          acc -= dt;
          steps += 1;
          dirty = true;
        }
        if (steps > 0) dirty = true;
      }
      if (dirty) syncUI();
      C.draw(canvas, world, selectedId, t);
      requestAnimationFrame(frame);
    }

    refreshStatic();
    requestAnimationFrame(frame);
  }

  window.TwoFive.pages = window.TwoFive.pages || {};
  window.TwoFive.pages.world = { init };
})();
