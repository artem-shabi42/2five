(function () {
  const tf = window.TwoFive;
  const model = tf.model;
  const wires = tf.schematic.wires;

  const SYSTEM_IO = [
    { reads: ["messages", "resources"], writes: ["components"] },
    { reads: ["components"], writes: ["components"] },
    { reads: ["components", "resources"], writes: ["components"] },
    { reads: ["components", "resources"], writes: ["components"] },
    { reads: ["components"], writes: ["components", "resources"] },
    { reads: ["components", "resources"], writes: ["components", "resources"] },
    { reads: ["components", "resources"], writes: ["components"] },
    { reads: ["components", "resources"], writes: ["resources"] },
  ];
  const MODEL_IO = { reads: ["components"], writes: ["model"] };
  const STORES = ["messages", "resources", "components", "model"];

  function esc(text) {
    return String(text).replace(/[&<>]/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" }[ch]));
  }

  function init() {
    const root = document.getElementById("arch-schematic");
    if (!root) return;
    const board = root.querySelector(".schematic-board");
    const pipeline = document.getElementById("arch-pipeline");
    const svg = document.getElementById("arch-wires");
    const detail = document.getElementById("arch-detail");
    const live = document.getElementById("arch-live");
    const nextLabel = document.getElementById("arch-next");
    const msgBox = document.getElementById("arch-messages-live");
    const resBox = document.getElementById("arch-resources-live");
    const compBox = document.getElementById("arch-components-live");
    const modelBox = document.getElementById("arch-model-live");
    const btnStep = document.getElementById("arch-step");
    const btnTick = document.getElementById("arch-step-tick");
    const btnReset = document.getElementById("arch-reset");
    const gravityInput = document.getElementById("arch-gravity");
    const gravityOut = document.getElementById("arch-gravity-out");
    const stepUpInput = document.getElementById("arch-stepup");
    const stepUpOut = document.getElementById("arch-stepup-out");
    const stepDownInput = document.getElementById("arch-stepdown");
    const stepDownOut = document.getElementById("arch-stepdown-out");

    let world = model.createWorld();
    let inspect = { kind: "system", index: 0 };
    let busy = false;
    let runToken = 0;

    function sysName(index) {
      return tf.i18n.t("sys" + index + "Title");
    }

    function buildPipeline() {
      pipeline.innerHTML = "";
      for (let i = 0; i < model.SYSTEM_COUNT; i++) {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "sys-node";
        btn.dataset.system = String(i);
        btn.textContent = sysName(i);
        btn.addEventListener("click", () => {
          if (busy) return;
          inspect = { kind: "system", index: i };
          render();
        });
        pipeline.appendChild(btn);
      }
      const sep = document.createElement("span");
      sep.className = "pipeline-sep";
      sep.textContent = "→";
      pipeline.appendChild(sep);
      const game = document.createElement("button");
      game.type = "button";
      game.className = "sys-node game-node";
      game.dataset.modelNode = "1";
      game.textContent = tf.i18n.t("modelNodeTitle");
      game.addEventListener("click", () => {
        if (busy) return;
        inspect = { kind: "model" };
        render();
      });
      pipeline.appendChild(game);
    }

    function storeEl(id) {
      return root.querySelector('[data-store="' + id + '"]');
    }

    function nodeEl(kind, index) {
      if (kind === "model") return root.querySelector("[data-model-node]");
      return pipeline.querySelector('[data-system="' + index + '"]');
    }

    function ioForInspect() {
      if (inspect.kind === "system") return SYSTEM_IO[inspect.index];
      if (inspect.kind === "model") return MODEL_IO;
      return null;
    }

    function clearMarks() {
      root.querySelectorAll(".is-running, .is-inspect, .is-read, .is-write, .is-reader, .is-writer")
        .forEach((el) => {
          el.classList.remove("is-running", "is-inspect", "is-read", "is-write", "is-reader", "is-writer");
        });
    }

    function drawWires(flowing) {
      wires.clear(svg);
      wires.resize(svg, board);
      const boardRect = board.getBoundingClientRect();
      if (inspect.kind === "system" || inspect.kind === "model") {
        const node = nodeEl(inspect.kind, inspect.index);
        const io = ioForInspect();
        if (!node || !io) return;
        node.classList.add("is-inspect");
        for (const store of io.reads) {
          const target = storeEl(store);
          target.classList.add("is-read");
          wires.connection(svg, boardRect, target, node, "wire-read" + (flowing ? " is-flowing" : ""), -5);
        }
        for (const store of io.writes) {
          const target = storeEl(store);
          target.classList.add("is-write");
          wires.connection(svg, boardRect, node, target, "wire-write" + (flowing ? " is-flowing" : ""), 5);
        }
      } else if (inspect.kind === "store") {
        const store = storeEl(inspect.id);
        if (!store) return;
        store.classList.add("is-inspect");
        for (let i = 0; i < model.SYSTEM_COUNT; i++) {
          const node = nodeEl("system", i);
          const io = SYSTEM_IO[i];
          if (io.reads.includes(inspect.id)) {
            node.classList.add("is-reader");
            wires.connection(svg, boardRect, store, node, "wire-read", -4);
          }
          if (io.writes.includes(inspect.id)) {
            node.classList.add("is-writer");
            wires.connection(svg, boardRect, node, store, "wire-write", 4);
          }
        }
        const game = nodeEl("model");
        if (inspect.id === "components" || inspect.id === "model") {
          game.classList.add("is-reader");
          wires.connection(svg, boardRect, storeEl("components"), game, "wire-read", -4);
        }
        if (inspect.id === "model") {
          game.classList.add("is-writer");
          wires.connection(svg, boardRect, game, storeEl("model"), "wire-write", 4);
        }
      }
    }

    function systemReadsWrites(index) {
      const io = SYSTEM_IO[index];
      return {
        reads: io.reads.map(storeTitle).join(", "),
        writes: io.writes.map(storeTitle).join(", "),
      };
    }

    function storeTitle(id) {
      const map = {
        messages: "storeMessagesTitle",
        resources: "storeResourcesTitle",
        components: "storeComponentsTitle",
        model: "storeModelTitle",
      };
      return tf.i18n.t(map[id]);
    }

    function relatedSystems(storeId) {
      const names = [];
      for (let i = 0; i < model.SYSTEM_COUNT; i++) {
        const io = SYSTEM_IO[i];
        if (io.reads.includes(storeId) || io.writes.includes(storeId)) names.push(sysName(i));
      }
      if (storeId === "components" || storeId === "model") {
        names.push(tf.i18n.t("modelNodeTitle"));
      }
      return names.join(", ");
    }

    function renderDetail() {
      const t = tf.i18n.t;
      if (inspect.kind === "store") {
        const titleKey = {
          messages: "storeMessagesTitle",
          resources: "storeResourcesTitle",
          components: "storeComponentsTitle",
          model: "storeModelTitle",
        }[inspect.id];
        const textKey = {
          messages: "storeMessagesText",
          resources: "storeResourcesText",
          components: "storeComponentsText",
          model: "storeModelText",
        }[inspect.id];
        detail.innerHTML = `
          <h4>${esc(t(titleKey))}</h4>
          <p>${esc(t(textKey))}</p>
          <div class="detail-row"><span class="tag tag-muted">${esc(t("schemRelated"))}</span><span>${esc(relatedSystems(inspect.id))}</span></div>`;
        return;
      }
      let title, reads, writes, text;
      if (inspect.kind === "model") {
        title = t("modelNodeTitle");
        reads = t("modelNodeReads");
        writes = t("modelNodeWrites");
        text = t("modelNodeText");
      } else {
        const i = inspect.index;
        const rw = systemReadsWrites(i);
        title = t("sys" + i + "Title");
        reads = rw.reads + " — " + t("sys" + i + "Reads");
        writes = rw.writes + " — " + t("sys" + i + "Writes");
        text = t("sys" + i + "Text");
      }
      detail.innerHTML = `
        <h4>${esc(title)}</h4>
        <p>${esc(text)}</p>
        <div class="detail-row"><span class="tag tag-read">${esc(t("tableReads"))}</span><span>${esc(reads)}</span></div>
        <div class="detail-row"><span class="tag tag-write">${esc(t("tableWrites"))}</span><span>${esc(writes)}</span></div>`;
    }

    function syncControls() {
      gravityInput.value = String(world.settings.gravity);
      gravityOut.textContent = world.settings.gravity.toFixed(1);
      stepUpInput.value = String(world.settings.stepUp);
      stepUpOut.textContent = world.settings.stepUp.toFixed(2);
      stepDownInput.value = String(world.settings.stepDown);
      stepDownOut.textContent = world.settings.stepDown.toFixed(2);
    }

    function updateLive() {
      const t = tf.i18n.t;
      const queueText = t("schemQueue") + ": " + world.messages.length
        + (world.lastAppliedMessages.length ? " · " + t("schemApplied") + ": " + world.lastAppliedMessages.join(", ") : "");
      msgBox.textContent = queueText;
      resBox.textContent = t("schemTick") + "=" + world.tick
        + " · gravity=" + world.settings.gravity.toFixed(1)
        + " · step_up=" + world.settings.stepUp.toFixed(2)
        + " · step_down=" + world.settings.stepDown.toFixed(2);
      const player = world.entities[0];
      const enemy = world.entities[1];
      const drone = world.entities[2];
      compBox.textContent = [
        "#" + player.id + ": PhysicsBody, Gravity, SurfaceState",
        "#" + enemy.id + ": PhysicsBody, Gravity, SurfaceState",
        "#" + drone.id + ": PhysicsBody, SurfaceState (no Gravity)",
      ].join(" · ");
      const modelY = player.SurfaceState.visualY + player.PhysicsBody.height * 0.5;
      modelBox.textContent = "#1 Transform.y=" + modelY.toFixed(2)
        + " (visual_y=" + player.SurfaceState.visualY.toFixed(2) + ")";

      const rows = world.entities.filter((e) => e.PhysicsBody).map((e) => {
        const b = e.PhysicsBody;
        const s = e.SurfaceState;
        const modelHeight = s.visualY + b.height * 0.5;
        return `<tr>
          <td>#${e.id}</td>
          <td>${b.mass.toFixed(1)}</td>
          <td>${b.footY.toFixed(2)}</td>
          <td>${b.velocityX.toFixed(2)}</td>
          <td>${b.verticalVelocity.toFixed(2)}</td>
          <td>${b.grounded ? t("yes") : t("no")}</td>
          <td>${b.layer}</td>
          <td>${model.formatLayers(b.layersBits)}</td>
          <td>${s.collisionY.toFixed(2)}</td>
          <td>${s.visualY.toFixed(2)}</td>
          <td>${modelHeight.toFixed(2)}</td>
          <td>${s.material.friction.toFixed(2)}/${s.material.viscosity.toFixed(2)}</td>
        </tr>`;
      }).join("");
      live.innerHTML = `
        <table class="live-table">
          <thead><tr>
            <th>${t("schemLiveEntity")}</th>
            <th>${t("schemLiveMass")}</th>
            <th>${t("schemLiveFootY")}</th>
            <th>${t("schemLiveVx")}</th>
            <th>${t("schemLiveVy")}</th>
            <th>${t("schemLiveGrounded")}</th>
            <th>${t("schemLiveLayer")}</th>
            <th>${t("schemLiveLayers")}</th>
            <th>${t("schemLiveCollisionY")}</th>
            <th>${t("schemLiveVisualY")}</th>
            <th>${t("schemLiveModelY")}</th>
            <th>${t("schemLiveMaterial")}</th>
          </tr></thead>
          <tbody>${rows}</tbody>
        </table>`;
    }

    function updateStatus() {
      const t = tf.i18n.t;
      const next = world.systemCursor;
      nextLabel.textContent = t("schemNext", { name: sysName(next) });
      pipeline.querySelectorAll("[data-system]").forEach((btn, i) => {
        btn.classList.toggle("is-next", i === next && !busy);
      });
      root.querySelectorAll("[data-store]").forEach((el) => {
        el.classList.toggle("is-pulse", false);
      });
      btnStep.disabled = busy;
      btnTick.disabled = busy;
    }

    function pulseStores(io) {
      const all = new Set([].concat(io.reads || [], io.writes || []));
      all.forEach((id) => {
        const el = storeEl(id);
        if (!el) return;
        el.classList.add("is-pulse");
      });
    }

    function render() {
      clearMarks();
      pipeline.querySelectorAll("[data-system]").forEach((btn, i) => {
        btn.textContent = sysName(i);
      });
      const gameBtn = pipeline.querySelector("[data-model-node]");
      if (gameBtn) gameBtn.textContent = tf.i18n.t("modelNodeTitle");
      renderDetail();
      updateLive();
      updateStatus();
      drawWires(false);
    }

    function showRunning(node, io) {
      clearMarks();
      node.classList.add("is-running", "is-inspect");
      const boardRect = board.getBoundingClientRect();
      wires.clear(svg);
      wires.resize(svg, board);
      for (const store of io.reads || []) {
        const s = storeEl(store);
        s.classList.add("is-read");
        wires.connection(svg, boardRect, s, node, "wire-read is-flowing", -5);
      }
      for (const store of io.writes || []) {
        const s = storeEl(store);
        s.classList.add("is-write");
        wires.connection(svg, boardRect, node, s, "wire-write is-flowing", 5);
      }
      pulseStores(io);
    }

    function delay(ms) {
      return new Promise((resolve) => setTimeout(resolve, ms));
    }

    async function animateSystem(index, token) {
      const node = nodeEl("system", index);
      const io = SYSTEM_IO[index];
      inspect = { kind: "system", index };
      showRunning(node, io);
      renderDetail();
      await delay(120);
      if (token !== runToken) return false;
      model.stepSystem(world);
      updateLive();
      await delay(330);
      return token === runToken;
    }

    async function animateTick() {
      if (busy) return;
      busy = true;
      updateStatus();
      const token = ++runToken;
      const start = world.systemCursor;
      const count = start === 0 ? model.SYSTEM_COUNT : model.SYSTEM_COUNT - start;
      for (let n = 0; n < count; n++) {
        const index = world.systemCursor;
        const ok = await animateSystem(index, token);
        if (!ok) return;
      }
      const gameNode = nodeEl("model");
      inspect = { kind: "model" };
      showRunning(gameNode, MODEL_IO);
      renderDetail();
      model.logEvent(world, 8, "Game model system: Sync Transform from SurfaceState.visual_y");
      updateLive();
      await delay(360);
      if (token !== runToken) return;
      busy = false;
      updateStatus();
      clearMarks();
      drawWires(false);
    }

    async function stepOneSystem() {
      if (busy) return;
      busy = true;
      updateStatus();
      const token = ++runToken;
      const index = world.systemCursor;
      const ok = await animateSystem(index, token);
      if (!ok) return;
      busy = false;
      updateStatus();
      clearMarks();
      drawWires(false);
    }

    function reset() {
      runToken += 1;
      busy = false;
      world = model.createWorld();
      inspect = { kind: "system", index: 0 };
      syncControls();
      render();
    }

    gravityInput.addEventListener("input", () => {
      world.settings.gravity = Number(gravityInput.value);
      gravityOut.textContent = world.settings.gravity.toFixed(1);
      updateLive();
    });
    stepUpInput.addEventListener("input", () => {
      world.settings.stepUp = Number(stepUpInput.value);
      stepUpOut.textContent = world.settings.stepUp.toFixed(2);
      updateLive();
    });
    stepDownInput.addEventListener("input", () => {
      world.settings.stepDown = Number(stepDownInput.value);
      stepDownOut.textContent = world.settings.stepDown.toFixed(2);
      updateLive();
    });

    btnStep.addEventListener("click", stepOneSystem);
    btnTick.addEventListener("click", animateTick);
    btnReset.addEventListener("click", reset);

    root.querySelectorAll("[data-store]").forEach((el) => {
      el.addEventListener("click", () => {
        if (busy) return;
        inspect = { kind: "store", id: el.dataset.store };
        render();
      });
    });

    root.querySelectorAll("[data-arch-msg]").forEach((btn) => {
      btn.addEventListener("click", () => {
        if (busy) return;
        const kind = btn.dataset.archMsg;
        if (kind === "inputvx") {
          const player = world.entities[0];
          player.PhysicsBody.velocityX = 4;
          model.logEvent(world, 1, "Input(game) #1 vx=4.00");
          inspect = { kind: "system", index: 1 };
          render();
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
        updateLive();
        updateStatus();
        pulseStores({ reads: [], writes: ["messages"] });
        const el = storeEl("messages");
        if (el) el.classList.add("is-pulse");
      });
    });

    window.addEventListener("resize", () => { if (!busy) drawWires(false); });
    tf.i18n.onChange(() => {
      if (busy) return;
      buildPipeline();
      render();
    });

    buildPipeline();
    syncControls();
    render();
  }

  window.TwoFive.schematic.controller = { init };
})();
