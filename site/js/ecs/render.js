(function () {
  const tf = window.TwoFive;
  const schema = tf.ecs.schema;

  function esc(text) {
    return String(text).replace(/[&<>]/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" }[ch]));
  }

  function t(key, params) {
    return tf.i18n.t(key, params);
  }

  function componentNames(entity) {
    return schema.COMPONENTS.filter((comp) => schema.hasComponent(entity, comp.id)).map((comp) => comp.id);
  }

  function systemTitle(system) {
    return t("sys" + system.id + "Title");
  }

  function entityName(entity) {
    return t("entity" + entity.id);
  }

  function liveEntityHtml(entity) {
    const lines = [];
    const b = entity.PhysicsBody;
    const s = entity.SurfaceState;
    if (b) {
      lines.push(
        `<div><b>${t("livePhysicsBody")}</b>: x=${b.x.toFixed(2)} · foot_y=${b.footY.toFixed(2)}`
          + ` · vx=${b.velocityX.toFixed(2)} · vy=${b.verticalVelocity.toFixed(2)}`
          + ` · grounded=${b.grounded ? t("yes") : t("no")} · layers=${esc(tf.model.formatLayers(b.layersBits))}</div>`
      );
    }
    if (s) {
      lines.push(
        `<div><b>${t("liveSurfaceState")}</b>: collision_y=${s.collisionY.toFixed(2)}`
          + ` · visual_y=${s.visualY.toFixed(2)} · layer=${s.layer}`
          + ` · layers=${esc(tf.model.formatLayers(s.layersBits))}`
          + ` · f/v=${s.material.friction.toFixed(2)}/${s.material.viscosity.toFixed(2)}</div>`
      );
    }
    if (entity.StaticCollision) {
      const p = entity.StaticCollision;
      lines.push(
        `<div><b>${t("liveStatic")}</b>: X[${p.minX.toFixed(2)}, ${p.maxX.toFixed(2)}]`
          + ` · Y[${p.minY.toFixed(2)}, ${p.maxY.toFixed(2)}]`
          + ` · layers=${esc(tf.model.formatLayers(p.layersBits))}</div>`
      );
    }
    if (b && !s) lines.push(`<div class="mini-warn">${esc(t("noSurfaceState"))}</div>`);
    if (!b) lines.push(`<div class="mini-warn">${esc(t("noPhysicsBody"))}</div>`);
    if (b && !entity.Gravity) lines.push(`<div class="mini-note">${esc(t("noGravity"))}</div>`);
    return lines.join("");
  }

  function mount(world) {
    const compEl = document.getElementById("ecs-components");
    if (compEl) {
      compEl.innerHTML = schema.COMPONENTS.map((comp) => `
        <button type="button" class="comp-card" data-component="${comp.id}">
          <div class="card-head">
            <strong>${comp.id}</strong>
            <span class="badge">${esc(t("componentTag"))}</span>
          </div>
          <pre class="card-code"><code>${esc(comp.fields)}</code></pre>
          <span class="comp-count" data-comp-count="${comp.id}"></span>
        </button>`).join("");
    }

    const systemsEl = document.getElementById("ecs-systems");
    if (systemsEl) {
      systemsEl.innerHTML = schema.SYSTEMS.map((system) => {
        const order = system.id <= 7 ? String(system.id + 1) : "G";
        const badge = system.game ? t("gameSystemTag") : t("engineSystemTag");
        return `
          <button type="button" class="system-card${system.game ? " is-game" : ""}" data-system="${system.id}">
            <div class="card-head">
              <span class="sys-order">${order}</span>
              <strong>${esc(systemTitle(system))}</strong>
              <span class="badge${system.game ? " badge-game" : ""}">${esc(badge)}</span>
              <span class="sys-match" data-sys-match="${system.id}"></span>
            </div>
            <pre class="card-code query-code"><code>${esc(system.query)}</code></pre>
          </button>`;
      }).join("");
    }

    const resEl = document.getElementById("ecs-resources");
    if (resEl) {
      resEl.innerHTML = schema.RESOURCES.map((res) => {
        const sliders = res.id === "PhysicsSettings" ? `
          <div class="resource-sliders">
            <div class="setting-row">
              <label for="ecs-gravity"><span>${esc(t("settingGravity"))}</span> <output id="ecs-gravity-out">${world.settings.gravity.toFixed(1)}</output></label>
              <input id="ecs-gravity" type="range" min="0" max="30" step="0.5" value="${world.settings.gravity}">
            </div>
            <div class="setting-row">
              <label for="ecs-step-up"><span>${esc(t("settingStepUp"))}</span> <output id="ecs-stepup-out">${world.settings.stepUp.toFixed(2)}</output></label>
              <input id="ecs-step-up" type="range" min="0" max="1.2" step="0.05" value="${world.settings.stepUp}">
            </div>
            <div class="setting-row">
              <label for="ecs-step-down"><span>${esc(t("settingStepDown"))}</span> <output id="ecs-stepdown-out">${world.settings.stepDown.toFixed(2)}</output></label>
              <input id="ecs-step-down" type="range" min="0" max="1.2" step="0.05" value="${world.settings.stepDown}">
            </div>
            <div class="setting-row static-row">
              <label><span>${esc(t("settingLayerHeight"))}</span> <output>2.0</output></label>
            </div>
          </div>` : "";
        return `
          <div class="resource-card" data-resource="${res.id}">
            <div class="card-head">
              <strong>${res.id}</strong>
              <span class="badge">${esc(t("resourceTag"))}</span>
            </div>
            <p class="small">${esc(t(res.descKey))}</p>
            <pre class="card-code"><code>${esc(res.fields)}</code></pre>
            ${sliders}
            ${res.id === "PhysicsSettings" ? "" : `<code class="res-live" data-res-live="${res.id}"></code>`}
          </div>`;
      }).join("");
    }

    const msgEl = document.getElementById("ecs-messages");
    if (msgEl) {
      const actions = [
        ["bump", "msgBump"], ["stairs", "msgStairs"], ["air", "msgAir"],
        ["ice", "msgIce"], ["bush", "msgBush"], ["impulse", "msgImpulse"],
        ["inputvx", "msgInputVx"],
      ];
      msgEl.innerHTML = `
        <div class="message-card" data-messages="1">
          <div class="card-head">
            <strong>Messages</strong>
            <span class="badge">${esc(t("messageTag"))}</span>
          </div>
          <p class="small">${esc(t("messagesDesc"))}</p>
          <div class="queue-row"><span class="small">${esc(t("msgQueueLabel"))}</span><span id="ecs-queue"></span></div>
          <div class="queue-row"><span class="small">${esc(t("msgAppliedLabel"))}</span><span id="ecs-applied"></span></div>
          <div class="btn-row wrap msg-actions">
            ${actions.map(([id, key]) => `<button type="button" data-msg-action="${id}">${esc(t(key))}</button>`).join("")}
          </div>
        </div>`;
    }
  }

  function update(world, inspect, ui) {
    const root = document.getElementById("ecs-world");
    if (!root) return;
    const selectedSystem = inspect.kind === "system"
      ? schema.SYSTEMS.find((system) => system.id === inspect.id) || null
      : null;
    const selectedComponent = inspect.kind === "component" ? inspect.id : null;
    const selectedResource = inspect.kind === "resource" ? inspect.id : null;
    const selectedEntity = inspect.kind === "entity"
      ? world.entities.find((entity) => entity.id === inspect.id) || null
      : null;
    const selectedMessages = inspect.kind === "messages";
    const running = ui.runningSystem !== null && ui.runningSystem !== undefined
      ? schema.SYSTEMS.find((system) => system.id === ui.runningSystem) || null
      : null;

    const nextEl = document.getElementById("ecs-next");
    if (nextEl) {
      nextEl.textContent = t("nextSystem", { name: t("sys" + world.systemCursor + "Title") });
    }

    // Component palette cards.
    root.querySelectorAll(".comp-card").forEach((card) => {
      const id = card.dataset.component;
      const comp = schema.COMPONENTS.find((c) => c.id === id);
      const entities = schema.entitiesWithComponent(world, id);
      const required = selectedSystem && selectedSystem.required.includes(id);
      const optional = selectedSystem && selectedSystem.optional.includes(id);
      const written = selectedSystem && selectedSystem.componentsWrite.includes(id);
      const used = selectedSystem && schema.systemUsesComponent(selectedSystem, id);
      const runningUses = running && (schema.systemUsesComponent(running, id));
      card.classList.toggle("is-inspect", selectedComponent === id);
      card.classList.toggle("is-required", !!required);
      card.classList.toggle("is-optional", !!optional);
      card.classList.toggle("is-written", !!written);
      card.classList.toggle("is-used", !!used && !required && !optional);
      card.classList.toggle("is-step", !!runningUses);
      card.classList.toggle("is-present", !!selectedEntity && schema.hasComponent(selectedEntity, id));
      const count = card.querySelector("[data-comp-count]");
      if (count) {
        count.textContent = entities.length
          ? `${t("componentOnEntities")}: ${entities.map((e) => "#" + e.id).join(", ")}`
          : t("componentNone");
      }
      if (comp) card.title = t(comp.descKey);
    });

    // Entity cards.
    const entitiesEl = document.getElementById("ecs-entities");
    if (entitiesEl) {
      const reqSet = selectedSystem ? new Set(selectedSystem.required) : null;
      const optSet = selectedSystem ? new Set(selectedSystem.optional) : null;
      entitiesEl.innerHTML = world.entities.map((entity) => {
        const present = componentNames(entity);
        const chips = present.map((compId) => {
          let cls = "comp-chip";
          if (reqSet && reqSet.has(compId)) cls += " is-required";
          if (optSet && optSet.has(compId)) cls += " is-optional";
          if (selectedComponent === compId) cls += " is-picked";
          if (selectedSystem && selectedSystem.componentsWrite.includes(compId)) cls += " is-written";
          return `<span class="${cls}">${esc(compId)}</span>`;
        }).join("");
        const cls = ["entity-card"];
        if (selectedEntity && selectedEntity.id === entity.id) cls.push("is-inspect");
        if (selectedSystem && schema.matchesEntity(selectedSystem, entity)) cls.push("is-matched");
        if (selectedComponent && schema.hasComponent(entity, selectedComponent)) cls.push("is-has");
        if (running && schema.matchesEntity(running, entity)) cls.push("is-pulse");
        return `
          <button type="button" class="${cls.join(" ")}" data-entity="${entity.id}">
            <div class="card-head">
              <strong>Entity #${entity.id}</strong>
              <span class="entity-name">${esc(entityName(entity))}</span>
            </div>
            <div class="entity-comps">${chips}</div>
            <div class="entity-live">${liveEntityHtml(entity)}</div>
          </button>`;
      }).join("");
    }

    // Archetypes panel (groups by component set).
    const archEl = document.getElementById("ecs-archetypes");
    if (archEl) {
      const groups = new Map();
      for (const entity of world.entities) {
        const key = componentNames(entity).join(", ");
        if (!groups.has(key)) groups.set(key, []);
        groups.get(key).push("#" + entity.id);
      }
      archEl.innerHTML = Array.from(groups.entries()).map(([key, ids]) => `
        <div class="archetype-row">
          <code>[${esc(key)}]</code>
          <span>${esc(ids.join(", "))}</span>
        </div>`).join("");
    }

    // System cards.
    root.querySelectorAll(".system-card").forEach((card) => {
      const id = Number(card.dataset.system);
      const system = schema.SYSTEMS.find((s) => s.id === id);
      if (!system) return;
      card.classList.toggle("is-inspect", !!selectedSystem && selectedSystem.id === id);
      card.classList.toggle("is-user", !!selectedComponent && schema.systemUsesComponent(system, selectedComponent));
      card.classList.toggle("is-match-entity", !!selectedEntity && schema.matchesEntity(system, selectedEntity));
      card.classList.toggle("is-reader-res", !!selectedResource && system.resourcesRead.includes(selectedResource)
        || (selectedMessages && system.messagesRead));
      card.classList.toggle("is-writer-res", !!selectedResource && system.resourcesWrite.includes(selectedResource));
      card.classList.toggle("is-running", !!running && running.id === id);
      const matchEl = card.querySelector(`[data-sys-match="${id}"]`);
      if (matchEl) {
        if (id === 0) {
          matchEl.textContent = `${t("matchedMessagesLabel")}: ${world.messages.length}`;
        } else {
          const list = schema.matchingEntities(world, system);
          let text = `${t("matchedLabel")}: ${list.length}`;
          if (id === 5) {
            const withGravity = list.filter((e) => schema.hasComponent(e, "Gravity")).length;
            text += ` · ${t("matchedGravityLabel")}: ${withGravity}`;
          }
          if (id === 7) {
            const prisms = world.entities.filter((e) => schema.hasComponent(e, "StaticCollision")).length;
            text += ` · ${t("matchedPrismsLabel")}: ${prisms}`;
          }
          matchEl.textContent = text;
        }
      }
    });

    // Resource cards.
    root.querySelectorAll(".resource-card").forEach((card) => {
      const id = card.dataset.resource;
      const res = schema.RESOURCES.find((r) => r.id === id);
      card.classList.toggle("is-inspect", selectedResource === id);
      const read = selectedSystem && selectedSystem.resourcesRead.includes(id);
      const write = selectedSystem && selectedSystem.resourcesWrite.includes(id);
      card.classList.toggle("is-reader-res", !!read);
      card.classList.toggle("is-writer-res", !!write);
      const runningRead = running && running.resourcesRead.includes(id);
      const runningWrite = running && running.resourcesWrite.includes(id);
      card.classList.toggle("is-step", !!(runningRead || runningWrite));
      const live = card.querySelector(`[data-res-live="${id}"]`);
      if (live) {
        if (id === "HeightMap") live.textContent = t("resHeightMapLive", { n: world.areas.length });
        else if (id === "EngineStats") {
          live.textContent = t("resStatsLive", {
            tick: world.stats.ticks,
            collisions: world.stats.lastCollisions,
            landings: world.stats.landings,
          });
        } else if (id === "NextStableId") {
          const maxBody = world.entities.reduce((acc, e) => Math.max(acc, e.id), 0);
          const prisms = world.entities.filter((e) => schema.hasComponent(e, "StaticCollision")).length;
          live.textContent = t("resNextLive", { body: maxBody + 1, prism: prisms + 1 });
        }
      }
      if (res) card.title = t(res.descKey);
    });

    // Messages card.
    const messageCard = root.querySelector("[data-messages]");
    if (messageCard) {
      messageCard.classList.toggle("is-inspect", selectedMessages);
      messageCard.classList.toggle("is-reader-res", (!!selectedSystem && selectedSystem.messagesRead)
        || (!!running && running.messagesRead));
      const queue = document.getElementById("ecs-queue");
      if (queue) {
        queue.innerHTML = world.messages.length
          ? world.messages.map((m) => `<span class="chip chip-warn">${esc(m.type)} #${m.entityId}</span>`).join("")
          : `<span class="chip chip-muted">${esc(t("noResources"))}</span>`;
      }
      const applied = document.getElementById("ecs-applied");
      if (applied) {
        applied.innerHTML = world.lastAppliedMessages.length
          ? world.lastAppliedMessages.map((m) => `<span class="chip chip-ok">${esc(m)}</span>`).join("")
          : `<span class="chip chip-muted">${esc(t("noResources"))}</span>`;
      }
    }

    renderDetail(world, inspect, {
      selectedSystem, selectedComponent, selectedResource, selectedEntity, selectedMessages,
    });
  }

  function renderDetail(world, inspect, sel) {
    const detail = document.getElementById("ecs-detail");
    if (!detail) return;
    const { selectedSystem, selectedComponent, selectedResource, selectedEntity } = sel;

    if (inspect.kind === "entity" && selectedEntity) {
      const entity = selectedEntity;
      const present = componentNames(entity);
      const toggleButtons = schema.COMPONENTS.filter((comp) => comp.toggleable).map((comp) => {
        const has = schema.hasComponent(entity, comp.id);
        return `<button type="button" class="toggle-btn${has ? " is-on" : ""}" data-toggle-component="${comp.id}">`
          + `${esc(t(has ? "toggleRemove" : "toggleAdd"))} ${comp.id}</button>`;
      }).join("");
      const matched = schema.SYSTEMS.filter((system) =>
        schema.matchesEntity(system, entity)
        || (schema.hasComponent(entity, "StaticCollision")
          && system.id !== 0
          && system.componentsRead.includes("StaticCollision"))
      ).map((system) => `<span class="chip chip-read">${esc(systemTitle(system))}</span>`).join("");
      detail.innerHTML = `
        <h3>Entity #${entity.id} · ${esc(entityName(entity))}</h3>
        <div class="detail-grid">
          <div class="detail-block">
            <strong>${esc(t("entityComponentSet"))}</strong>
            <div class="chip-row">${present.map((c) => `<span class="comp-chip">${esc(c)}</span>`).join("")}</div>
            <strong>${esc(t("entityToggle"))}</strong>
            <div class="btn-row">${toggleButtons}</div>
            <p class="small">${esc(t("entityToggleHint"))}</p>
          </div>
          <div class="detail-block">
            <strong>${esc(t("detailEntityQueryMatches"))}</strong>
            <div class="chip-row">${matched || `<span class="chip chip-muted">${esc(t("detailNoMatches"))}</span>`}</div>
          </div>
        </div>
        <div class="detail-block">
          <strong>${esc(t("detailEntityLive"))}</strong>
          <div class="entity-live detail-live">${liveEntityHtml(entity)}</div>
        </div>`;
      return;
    }

    if (inspect.kind === "component" && selectedComponent) {
      const comp = schema.COMPONENTS.find((c) => c.id === selectedComponent);
      const entities = schema.entitiesWithComponent(world, selectedComponent);
      const systems = schema.systemsUsingComponent(selectedComponent);
      detail.innerHTML = `
        <h3>Component · ${esc(selectedComponent)}</h3>
        <p>${esc(t(comp.descKey))}</p>
        <div class="detail-grid">
          <div class="detail-block">
            <strong>${esc(t("detailComponentFields"))}</strong>
            <pre class="card-code"><code>${esc(comp.fields)}</code></pre>
          </div>
          <div class="detail-block">
            <strong>${esc(t("componentOnEntities"))}</strong>
            <div class="chip-row">${entities.length
              ? entities.map((e) => `<span class="chip chip-read">#${e.id} ${esc(entityName(e))}</span>`).join("")
              : `<span class="chip chip-muted">${esc(t("componentNone"))}</span>`}</div>
            <strong>${esc(t("detailComponentUsedBy"))}</strong>
            <div class="chip-row">${systems.map((s) => `<span class="chip chip-write">${esc(systemTitle(s))}</span>`).join("")}</div>
          </div>
        </div>`;
      return;
    }

    if (inspect.kind === "system" && selectedSystem) {
      const system = selectedSystem;
      let matchesHtml = "";
      if (system.id === 0) {
        matchesHtml = `<div class="chip-row"><span class="chip chip-warn">Messages: ${world.messages.length}</span></div>`;
      } else if (system.match) {
        const list = schema.matchingEntities(world, system);
        matchesHtml = list.length
          ? `<div class="chip-row">${list.map((e) => `<span class="chip chip-read">#${e.id} ${esc(entityName(e))}</span>`).join("")}</div>`
          : `<div class="chip-row"><span class="chip chip-muted">${esc(t("detailNoMatches"))}</span></div>`;
        if (system.id === 5) {
          const withGravity = list.filter((e) => schema.hasComponent(e, "Gravity")).length;
          matchesHtml += `<p class="small">${esc(t("matchedGravityLabel"))}: ${withGravity} · ${esc(t("detailMatchGravityNote"))}</p>`;
        }
        if (system.id === 7) {
          const prisms = world.entities.filter((e) => schema.hasComponent(e, "StaticCollision")).length;
          matchesHtml += `<p class="small">${esc(t("matchedPrismsLabel"))}: ${prisms}</p>`;
        }
        if (system.id === 8) {
          matchesHtml += `<p class="small">${esc(t("matchedGameLabel"))}</p>`;
        }
      }
      const io = [];
      if (system.messagesRead) io.push(`<span class="chip chip-read">Messages</span>`);
      if (system.componentsRead.length) {
        io.push(`<span class="tag tag-read">${esc(t("readsLabel"))}</span> ` + system.componentsRead.map((c) => `<span class="comp-chip">${esc(c)}</span>`).join(" "));
      }
      if (system.componentsWrite.length) {
        io.push(`<span class="tag tag-write">${esc(t("writesLabel"))}</span> ` + system.componentsWrite.map((c) => `<span class="comp-chip is-written">${esc(c)}</span>`).join(" "));
      }
      if (system.resourcesRead.length) io.push(`${esc(t("resourcesReadLabel"))}: ${system.resourcesRead.map(esc).join(", ")}`);
      if (system.resourcesWrite.length) io.push(`${esc(t("resourcesWriteLabel"))}: ${system.resourcesWrite.map(esc).join(", ")}`);
      detail.innerHTML = `
        <h3>System · ${esc(systemTitle(system))}
          <span class="badge${system.game ? " badge-game" : ""}">${esc(t(system.game ? "gameSystemTag" : "engineSystemTag"))}</span>
        </h3>
        <p>${esc(t("sys" + system.id + "Text"))}</p>
        <div class="detail-grid">
          <div class="detail-block">
            <strong>${esc(t("detailSystemQuery"))}</strong>
            <pre class="card-code"><code>${esc(system.query)}</code></pre>
          </div>
          <div class="detail-block">
            <strong>${esc(t("detailSystemMatches"))}</strong>
            ${matchesHtml}
            <strong>${esc(t("detailSystemReads"))}</strong>
            <div class="io-line">${io.join("")}</div>
          </div>
        </div>`;
      return;
    }

    if (inspect.kind === "resource" && selectedResource) {
      const res = schema.RESOURCES.find((r) => r.id === selectedResource);
      const readers = schema.SYSTEMS.filter((s) => s.resourcesRead.includes(selectedResource));
      const writers = schema.SYSTEMS.filter((s) => s.resourcesWrite.includes(selectedResource));
      detail.innerHTML = `
        <h3>Resource · ${esc(selectedResource)}</h3>
        <p>${esc(t(res.descKey))}</p>
        <div class="detail-grid">
          <div class="detail-block">
            <strong>${esc(t("componentFields"))}</strong>
            <pre class="card-code"><code>${esc(res.fields)}</code></pre>
          </div>
          <div class="detail-block">
            <strong>${esc(t("readsLabel"))}</strong>
            <div class="chip-row">${readers.length ? readers.map((s) => `<span class="chip chip-read">${esc(systemTitle(s))}</span>`).join("") : `<span class="chip chip-muted">${esc(t("noResources"))}</span>`}</div>
            <strong>${esc(t("writesLabel"))}</strong>
            <div class="chip-row">${writers.length ? writers.map((s) => `<span class="chip chip-write">${esc(systemTitle(s))}</span>`).join("") : `<span class="chip chip-muted">${esc(t("noResources"))}</span>`}</div>
          </div>
        </div>`;
      return;
    }

    if (inspect.kind === "messages") {
      const readers = schema.SYSTEMS.filter((s) => s.messagesRead);
      detail.innerHTML = `
        <h3>Messages</h3>
        <p>${esc(t("messagesDesc"))}</p>
        <div class="detail-grid">
          <div class="detail-block">
            <strong>${esc(t("msgQueueLabel"))}</strong>
            <div class="chip-row">${world.messages.length
              ? world.messages.map((m) => `<span class="chip chip-warn">${esc(m.type)} #${m.entityId}</span>`).join("")
              : `<span class="chip chip-muted">${esc(t("noResources"))}</span>`}</div>
            <strong>${esc(t("msgAppliedLabel"))}</strong>
            <div class="chip-row">${world.lastAppliedMessages.length
              ? world.lastAppliedMessages.map((m) => `<span class="chip chip-ok">${esc(m)}</span>`).join("")
              : `<span class="chip chip-muted">${esc(t("noResources"))}</span>`}</div>
          </div>
          <div class="detail-block">
            <strong>${esc(t("detailMessagesReadBy"))}</strong>
            <div class="chip-row">${readers.map((s) => `<span class="chip chip-read">${esc(systemTitle(s))}</span>`).join("")}</div>
          </div>
        </div>`;
      return;
    }

    detail.innerHTML = `<p class="hint">${esc(t("detailHint"))}</p>`;
  }

  window.TwoFive.ecs = window.TwoFive.ecs || {};
  window.TwoFive.ecs.render = { mount, update };
})();
