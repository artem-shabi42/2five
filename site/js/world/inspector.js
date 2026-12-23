(function () {
  const tf = window.TwoFive;

  function row(labelKey, bind, extra) {
    return `<dt data-i18n="${labelKey}"></dt><dd>${extra || `<span data-bind="${bind}"></span>`}</dd>`;
  }

  function build(entity) {
    const root = document.getElementById("entity-inspector");
    if (!root) return;
    const t = tf.i18n.t;
    if (!entity) {
      root.innerHTML = "";
      return;
    }
    if (!entity.PhysicsBody) {
      const p = entity.StaticCollision;
      root.innerHTML = `
        <div class="component-card">
          <div class="component-head"><strong>#${entity.id}</strong><span class="tag">${t("componentStaticCollision")}</span></div>
          <dl class="kv">
            <dt>${t("fieldFootprint")}</dt><dd>X [${p.minX.toFixed(2)}, ${p.maxX.toFixed(2)}]</dd>
            <dt>${t("fieldInterval")}</dt><dd>[${p.minY.toFixed(2)}, ${p.maxY.toFixed(2)}]</dd>
            <dt>${t("fieldLayers")}</dt><dd>${tf.model.formatLayers(p.layersBits)}</dd>
            <dt>${t("fieldMask")}</dt><dd>${tf.model.formatLayers(p.maskBits)}</dd>
          </dl>
        </div>`;
      return;
    }
    root.innerHTML = `
      <div class="component-card">
        <div class="component-head">
          <strong>#${entity.id} ${t("entity" + entity.id)}</strong>
          <span class="tag" data-bind="kind"></span>
          <span class="tag tag-gravity" data-bind="gravityTag"></span>
        </div>
      </div>
      <div class="component-card">
        <h4>${t("componentPhysicsBody")}</h4>
        <dl class="kv">
          <dt>${t("fieldKind")}</dt><dd data-bind="kindLong"></dd>
          <dt>${t("fieldX")}</dt><dd data-bind="x"></dd>
          <dt>${t("fieldFootY")}</dt><dd data-bind="footY"></dd>
          <dt>${t("fieldVx")}</dt><dd data-bind="vx"></dd>
          <dt>${t("fieldVy")}</dt><dd data-bind="vy"></dd>
          <dt>${t("fieldMass")}</dt><dd><input id="inspector-mass" type="range" min="0.1" max="10" step="0.1"><span data-bind="mass"></span></dd>
          <dt>${t("fieldHeight")}</dt><dd data-bind="height"></dd>
          <dt>${t("fieldRadius")}</dt><dd data-bind="radius"></dd>
          <dt>${t("fieldGrounded")}</dt><dd data-bind="grounded"></dd>
          <dt>${t("fieldLayer")}</dt><dd data-bind="layer"></dd>
          <dt>${t("fieldLayers")}</dt><dd data-bind="layers"></dd>
          <dt>${t("fieldMask")}</dt><dd data-bind="mask"></dd>
          <dt>${t("fieldInterval")}</dt><dd data-bind="interval"></dd>
        </dl>
      </div>
      <div class="component-card">
        <h4>${t("componentGravity")}</h4>
        <div class="gravity-row">
          <span data-bind="gravityText"></span>
          <button type="button" id="inspector-gravity-toggle"></button>
        </div>
      </div>
      <div class="component-card">
        <h4>${t("componentSurfaceState")}</h4>
        <dl class="kv">
          <dt>${t("fieldCollisionY")}</dt><dd data-bind="collisionY"></dd>
          <dt>${t("fieldVisualY")}</dt><dd data-bind="visualY"></dd>
          <dt>${t("fieldLayer")}</dt><dd data-bind="stateLayer"></dd>
          <dt>${t("fieldLayers")}</dt><dd data-bind="stateLayers"></dd>
          <dt>${t("fieldGrounded")}</dt><dd data-bind="stateGrounded"></dd>
          <dt>${t("fieldMaterial")}</dt><dd data-bind="material"></dd>
          <dt>${t("fieldFriction")}</dt><dd data-bind="friction"></dd>
          <dt>${t("fieldViscosity")}</dt><dd data-bind="viscosity"></dd>
        </dl>
        <div class="offset-note" data-bind="offset" hidden></div>
      </div>`;
  }

  function setText(root, bind, text) {
    const el = root.querySelector('[data-bind="' + bind + '"]');
    if (el) el.textContent = text;
  }

  function update(entity) {
    const root = document.getElementById("entity-inspector");
    if (!root || !entity || !entity.PhysicsBody) return;
    const b = entity.PhysicsBody;
    const s = entity.SurfaceState;
    const t = tf.i18n.t;
    const kind = b.kinematic ? t("fieldKinematic") : t("fieldDynamic");
    setText(root, "kind", kind);
    setText(root, "kindLong", kind);
    setText(root, "x", b.x.toFixed(2) + " м");
    setText(root, "footY", b.footY.toFixed(2) + " м");
    setText(root, "vx", b.velocityX.toFixed(2) + " м/с");
    setText(root, "vy", b.verticalVelocity.toFixed(2) + " м/с");
    setText(root, "mass", b.mass.toFixed(1) + " кг");
    setText(root, "height", b.height.toFixed(2) + " м");
    setText(root, "radius", b.radius.toFixed(2) + " м");
    setText(root, "grounded", b.grounded ? t("yes") : t("no"));
    setText(root, "layer", String(b.layer));
    setText(root, "layers", tf.model.formatLayers(b.layersBits));
    setText(root, "mask", tf.model.formatLayers(b.maskBits));
    setText(root, "interval", "[" + b.footY.toFixed(2) + ", " + (b.footY + b.height).toFixed(2) + "]");
    setText(root, "gravityTag", entity.Gravity ? "Gravity ✓" : "Gravity —");
    setText(root, "gravityText", entity.Gravity ? "Gravity: on" : "Gravity: off");
    setText(root, "collisionY", s.collisionY.toFixed(2) + " м");
    setText(root, "visualY", s.visualY.toFixed(2) + " м");
    setText(root, "stateLayer", String(s.layer));
    setText(root, "stateLayers", tf.model.formatLayers(s.layersBits));
    setText(root, "stateGrounded", s.grounded ? t("yes") : t("no"));
    const materialLabel = (s.material.friction < 0.3 ? "ice" : (s.material.viscosity > 0 ? "bush" : "default"));
    setText(root, "material", materialLabel);
    setText(root, "friction", s.material.friction.toFixed(2));
    setText(root, "viscosity", s.material.viscosity.toFixed(2));

    const massInput = root.querySelector("#inspector-mass");
    if (massInput && document.activeElement !== massInput) massInput.value = String(b.mass);
    if (massInput) massInput.disabled = false;

    const gravityBtn = root.querySelector("#inspector-gravity-toggle");
    if (gravityBtn) gravityBtn.textContent = entity.Gravity ? t("gravityRemove") : t("gravityAdd");

    const offset = root.querySelector('[data-bind="offset"]');
    if (offset) {
      const diff = s.visualY - s.collisionY;
      if (Math.abs(diff) > 1e-3) {
        offset.hidden = false;
        offset.textContent = t("fieldVisualOffset", { d: diff.toFixed(2) });
      } else {
        offset.hidden = true;
        offset.textContent = "";
      }
    }
  }

  window.TwoFive.world = window.TwoFive.world || {};
  window.TwoFive.world.inspector = { build, update };
})();
