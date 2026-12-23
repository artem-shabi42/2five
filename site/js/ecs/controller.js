(function () {
  const tf = window.TwoFive;
  const model = tf.model;
  const render = tf.ecs.render;

  function delay(ms) {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }

  function init() {
    const root = document.getElementById("ecs-world");
    if (!root) return;
    const btnStep = document.getElementById("ecs-step-system");
    const btnTick = document.getElementById("ecs-step-tick");
    const btnReset = document.getElementById("ecs-reset");

    let world = model.createWorld();
    let inspect = { kind: "entity", id: 1 };
    let busy = false;
    let runToken = 0;
    const ui = { runningSystem: null };

    function syncUI() {
      render.update(world, inspect, ui);
    }

    function setBusy(next) {
      busy = next;
      if (btnStep) btnStep.disabled = next;
      if (btnTick) btnTick.disabled = next;
    }

    function toggleComponent(compId) {
      if (inspect.kind !== "entity") return;
      const entity = world.entities.find((e) => e.id === inspect.id);
      if (!entity) return;
      if (compId === "Gravity") {
        entity.Gravity = entity.Gravity ? null : {};
      } else if (compId === "SurfaceState") {
        if (entity.SurfaceState) {
          entity.SurfaceState = null;
        } else {
          const b = entity.PhysicsBody;
          const foot = b ? b.footY : 0;
          entity.SurfaceState = {
            collisionY: foot,
            visualY: foot,
            layer: b ? b.layer : 0,
            layersBits: b ? b.layersBits : 1,
            grounded: b ? b.grounded : false,
            material: model.field.cloneMaterial(model.field.defaultMaterial),
            areaId: null,
          };
        }
      }
      syncUI();
    }

    function handleMessageAction(kind) {
      const player = world.entities[0];
      if (kind === "inputvx") {
        if (player.PhysicsBody) player.PhysicsBody.velocityX = 4;
        inspect = { kind: "system", id: 1 };
        syncUI();
        return;
      }
      if (kind === "impulse") {
        world.messages.push({ type: "ApplyImpulse", entityId: 2, impulseX: 4 });
      } else {
        const spots = {
          bump: { x: -4.5, footY: 0 },
          stairs: { x: -0.8, footY: 0.8 },
          air: { x: -4.5, footY: 3.2 },
          ice: { x: -6.9, footY: 0 },
          bush: { x: -3.0, footY: 0 },
        };
        const spot = spots[kind];
        if (!spot) return;
        world.messages.push({
          type: "TeleportBody",
          entityId: 1,
          x: spot.x,
          footY: spot.footY,
          clearVelocity: true,
        });
      }
      syncUI();
    }

    root.addEventListener("click", (event) => {
      if (busy) return;
      const toggle = event.target.closest("[data-toggle-component]");
      if (toggle) {
        toggleComponent(toggle.dataset.toggleComponent);
        return;
      }
      const action = event.target.closest("[data-msg-action]");
      if (action) {
        handleMessageAction(action.dataset.msgAction);
        return;
      }
      const entityEl = event.target.closest("[data-entity]");
      if (entityEl) {
        inspect = { kind: "entity", id: Number(entityEl.dataset.entity) };
        syncUI();
        return;
      }
      const compEl = event.target.closest("[data-component]");
      if (compEl) {
        inspect = { kind: "component", id: compEl.dataset.component };
        syncUI();
        return;
      }
      const sysEl = event.target.closest("[data-system]");
      if (sysEl) {
        inspect = { kind: "system", id: Number(sysEl.dataset.system) };
        syncUI();
        return;
      }
      const msgEl = event.target.closest("[data-messages]");
      if (msgEl) {
        inspect = { kind: "messages" };
        syncUI();
        return;
      }
      const resEl = event.target.closest("[data-resource]");
      if (resEl) {
        if (event.target.closest("input")) return;
        inspect = { kind: "resource", id: resEl.dataset.resource };
        syncUI();
      }
    });

    root.addEventListener("input", (event) => {
      const id = event.target.id;
      if (id === "ecs-gravity") {
        world.settings.gravity = Number(event.target.value);
        const out = document.getElementById("ecs-gravity-out");
        if (out) out.textContent = world.settings.gravity.toFixed(1);
      } else if (id === "ecs-step-up") {
        world.settings.stepUp = Number(event.target.value);
        const out = document.getElementById("ecs-stepup-out");
        if (out) out.textContent = world.settings.stepUp.toFixed(2);
      } else if (id === "ecs-step-down") {
        world.settings.stepDown = Number(event.target.value);
        const out = document.getElementById("ecs-stepdown-out");
        if (out) out.textContent = world.settings.stepDown.toFixed(2);
      } else {
        return;
      }
      syncUI();
    });

    async function runOneSystem() {
      if (busy) return;
      setBusy(true);
      const token = ++runToken;
      const index = world.systemCursor;
      inspect = { kind: "system", id: index };
      ui.runningSystem = index;
      syncUI();
      await delay(140);
      if (token !== runToken) return;
      model.stepSystem(world);
      syncUI();
      await delay(280);
      if (token !== runToken) return;
      ui.runningSystem = null;
      setBusy(false);
      syncUI();
    }

    async function runTick() {
      if (busy) return;
      setBusy(true);
      const token = ++runToken;
      const start = world.systemCursor;
      const count = start === 0 ? model.SYSTEM_COUNT : model.SYSTEM_COUNT - start;
      for (let n = 0; n < count; n++) {
        const index = world.systemCursor;
        inspect = { kind: "system", id: index };
        ui.runningSystem = index;
        syncUI();
        await delay(130);
        if (token !== runToken) return;
        model.stepSystem(world);
        syncUI();
        await delay(170);
        if (token !== runToken) return;
      }
      inspect = { kind: "system", id: 8 };
      ui.runningSystem = 8;
      syncUI();
      await delay(260);
      if (token !== runToken) return;
      ui.runningSystem = null;
      setBusy(false);
      syncUI();
    }

    function reset() {
      runToken += 1;
      setBusy(false);
      world = model.createWorld();
      inspect = { kind: "entity", id: 1 };
      ui.runningSystem = null;
      render.mount(world);
      syncUI();
    }

    if (btnStep) btnStep.addEventListener("click", runOneSystem);
    if (btnTick) btnTick.addEventListener("click", runTick);
    if (btnReset) btnReset.addEventListener("click", reset);

    tf.i18n.onChange(() => {
      render.mount(world);
      syncUI();
    });

    render.mount(world);
    syncUI();
  }

  window.TwoFive.ecs = window.TwoFive.ecs || {};
  window.TwoFive.ecs.controller = { init };
})();
