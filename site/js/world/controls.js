(function () {
  const SYSTEM_NAMES = ["Commands", "Input", "SurfaceForces", "Movement", "Overlap", "Gravity", "Support", "Finalize", "GameModel"];

  function renderHeightMap(world, el, t) {
    if (!el) return;
    const frag = document.createDocumentFragment();
    for (let layer = 0; layer < world.settings.layerCount; layer++) {
      const row = document.createElement("div");
      row.className = "hm-row hm-base";
      row.innerHTML = `<span class="chip">L${layer}</span><span>${t("heightMapBase")} ${world.layerBases[layer].toFixed(1)}</span>`;
      frag.appendChild(row);
    }
    for (const area of world.areas) {
      const row = document.createElement("div");
      row.className = "hm-row";
      const role = area.role === "visual" ? t("heightMapVisualOnly") : t("heightMapCollision");
      row.innerHTML = `<span class="chip">L${area.layer}</span>`
        + `<span>${area.label} · ${role} · [${area.xMin.toFixed(2)}, ${area.xMax.toFixed(2)}]</span>`
        + `<span class="hm-mat">f=${area.material.friction.toFixed(2)} v=${area.material.viscosity.toFixed(2)}</span>`;
      frag.appendChild(row);
    }
    el.textContent = "";
    el.appendChild(frag);
  }

  function renderMessageQueue(world, el, t) {
    if (!el) return;
    el.textContent = "";
    const queued = document.createElement("div");
    queued.className = "message-line";
    const qLabel = document.createElement("span");
    qLabel.className = "small";
    qLabel.textContent = t("messageQueueLabel");
    queued.appendChild(qLabel);
    if (world.messages.length === 0) {
      const chip = document.createElement("span");
      chip.className = "chip chip-muted";
      chip.textContent = t("none");
      queued.appendChild(chip);
    } else {
      for (const msg of world.messages) {
        const chip = document.createElement("span");
        chip.className = "chip chip-warn";
        chip.textContent = msg.type + " #" + msg.entityId;
        queued.appendChild(chip);
      }
    }
    el.appendChild(queued);

    const applied = document.createElement("div");
    applied.className = "message-line";
    const aLabel = document.createElement("span");
    aLabel.className = "small";
    aLabel.textContent = t("messageApplied");
    applied.appendChild(aLabel);
    if (world.lastAppliedMessages.length === 0) {
      const chip = document.createElement("span");
      chip.className = "chip chip-muted";
      chip.textContent = t("none");
      applied.appendChild(chip);
    } else {
      for (const item of world.lastAppliedMessages) {
        const chip = document.createElement("span");
        chip.className = "chip chip-ok";
        chip.textContent = item;
        applied.appendChild(chip);
      }
    }
    el.appendChild(applied);
  }

  function renderTrace(world, el, t) {
    if (!el) return;
    el.textContent = "";
    if (world.log.length === 0) {
      const p = document.createElement("p");
      p.className = "hint";
      p.textContent = t("logEmpty");
      el.appendChild(p);
      return;
    }
    const list = world.log.slice(-14);
    for (const entry of list) {
      const row = document.createElement("div");
      row.className = "trace-entry sys-" + entry.sys;
      const sys = document.createElement("span");
      sys.className = "trace-sys";
      sys.textContent = SYSTEM_NAMES[entry.sys] || "System";
      const text = document.createElement("span");
      text.textContent = entry.text;
      row.append(sys, text);
      el.appendChild(row);
    }
    el.scrollTop = el.scrollHeight;
  }

  function updateStats(world, ids) {
    if (ids.ticks) ids.ticks.textContent = String(world.stats.ticks);
    if (ids.collisions) ids.collisions.textContent = String(world.stats.lastCollisions);
    if (ids.landings) ids.landings.textContent = String(world.stats.landings);
  }

  function syncSettings(world, inputs) {
    if (inputs.gravity) {
      inputs.gravity.value = String(world.settings.gravity);
      if (inputs.gravityOut) inputs.gravityOut.textContent = world.settings.gravity.toFixed(1);
    }
    if (inputs.stepUp) {
      inputs.stepUp.value = String(world.settings.stepUp);
      if (inputs.stepUpOut) inputs.stepUpOut.textContent = world.settings.stepUp.toFixed(2);
    }
    if (inputs.stepDown) {
      inputs.stepDown.value = String(world.settings.stepDown);
      if (inputs.stepDownOut) inputs.stepDownOut.textContent = world.settings.stepDown.toFixed(2);
    }
  }

  window.TwoFive.world = window.TwoFive.world || {};
  window.TwoFive.world.controls = {
    renderHeightMap,
    renderMessageQueue,
    renderTrace,
    updateStats,
    syncSettings,
  };
})();
