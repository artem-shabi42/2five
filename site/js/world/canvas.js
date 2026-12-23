(function () {
  const tf = window.TwoFive;
  const X_MIN = -8.2;
  const X_MAX = 7.2;
  const Y_MIN = -0.4;
  const Y_MAX = 5.2;
  const PAD_L = 54;
  const PAD_R = 28;
  const PAD_T = 26;
  const PAD_B = 40;

  const LIGHT = {
    bg: "#fbf9f3", band0: "#edf5e8", band1: "#f0ecfa", below: "#f3f1ea",
    boundary: "#9b8bc7", axis: "#c6c1b5", label0: "#58705f", label1: "#6a5a9b",
    ground: "#3b443e",
    stairsFill: "#f1e4c2", stairsStroke: "#a7863d",
    platformFill: "#d9d1ef", platformStroke: "#6c5aa0", platformText: "#5d4c91",
    iceFill: "rgba(92,176,214,0.35)", iceText: "#2e708d",
    bushFill: "rgba(78,137,72,0.28)", bushText: "#39663a",
    bumpStroke: "#c08a20", bumpText: "#8d6517",
    prismFill: "rgba(88,98,92,0.55)", prismStroke: "#4d5751", prismText: "#333c37",
    e1: { fill: "#0f7f8c", soft: "rgba(15,127,140,0.18)" },
    e2: { fill: "#c7532c", soft: "rgba(199,83,44,0.18)" },
    e3: { fill: "#b98a16", soft: "rgba(185,138,22,0.18)" },
    e4: { fill: "#67706b", soft: "rgba(103,112,107,0.18)" },
    splitLine: "#ffffff", label: "#1f2823", meta: "#4d5751", selected: "#1d5b86",
    arrow: "#2f352f", gravityBg: "rgba(255,255,255,0.85)",
    materialDefault: "#6d7a72", materialIce: "#4aa3cf", materialBush: "#3e7d45",
    visualOffset: "#c08a20", visualOffsetText: "#8d6517",
  };
  const DARK = {
    bg: "#121a15", band0: "#17261d", band1: "#1e1c2d", below: "#0f140f",
    boundary: "#7f70b5", axis: "#394740", label0: "#8fb49f", label1: "#b2a4e0",
    ground: "#9fb0a4",
    stairsFill: "#2e2a1f", stairsStroke: "#9b8443",
    platformFill: "#272338", platformStroke: "#8c7bc4", platformText: "#b9a9ea",
    iceFill: "rgba(80,170,210,0.28)", iceText: "#8ccbe6",
    bushFill: "rgba(80,150,80,0.26)", bushText: "#9bd095",
    bumpStroke: "#d9a544", bumpText: "#e3bd72",
    prismFill: "rgba(120,135,128,0.45)", prismStroke: "#8fa096", prismText: "#cdd9d1",
    e1: { fill: "#3fb7c4", soft: "rgba(63,183,196,0.22)" },
    e2: { fill: "#e87950", soft: "rgba(232,121,80,0.22)" },
    e3: { fill: "#d8b04a", soft: "rgba(216,176,74,0.22)" },
    e4: { fill: "#8fa096", soft: "rgba(143,160,150,0.22)" },
    splitLine: "#e4eee7", label: "#e4eee7", meta: "#9db0a3", selected: "#5ba6d6",
    arrow: "#d5e0d8", gravityBg: "rgba(8,13,10,0.72)",
    materialDefault: "#7f9487", materialIce: "#6db9de", materialBush: "#69b373",
    visualOffset: "#d9a544", visualOffsetText: "#e3bd72",
  };
  let P = LIGHT;

  function mapper(canvas) {
    const w = canvas.width - PAD_L - PAD_R;
    const h = canvas.height - PAD_T - PAD_B;
    return {
      x: (worldX) => PAD_L + ((worldX - X_MIN) / (X_MAX - X_MIN)) * w,
      y: (worldY) => canvas.height - PAD_B - ((worldY - Y_MIN) / (Y_MAX - Y_MIN)) * h,
    };
  }

  function entityColor(id) {
    return P["e" + id] || P.e4;
  }

  function roundRect(ctx, x, y, w, h, r) {
    const rr = Math.min(r, Math.abs(w) / 2, Math.abs(h) / 2);
    ctx.beginPath();
    ctx.moveTo(x + rr, y);
    ctx.lineTo(x + w - rr, y);
    ctx.quadraticCurveTo(x + w, y, x + w, y + rr);
    ctx.lineTo(x + w, y + h - rr);
    ctx.quadraticCurveTo(x + w, y + h, x + w - rr, y + h);
    ctx.lineTo(x + rr, y + h);
    ctx.quadraticCurveTo(x, y + h, x, y + h - rr);
    ctx.lineTo(x, y + rr);
    ctx.quadraticCurveTo(x, y, x + rr, y);
    ctx.closePath();
  }

  function drawBands(ctx, map, canvas) {
    const x0 = map.x(X_MIN);
    const x1 = map.x(X_MAX);
    const y2 = map.y(2);
    const y0 = map.y(0);
    const yBottom = map.y(Y_MIN);
    ctx.fillStyle = P.band0;
    ctx.fillRect(x0, y2, x1 - x0, y0 - y2);
    ctx.fillStyle = P.band1;
    ctx.fillRect(x0, map.y(Y_MAX), x1 - x0, y2 - map.y(Y_MAX));
    ctx.fillStyle = P.below;
    ctx.fillRect(x0, y0, x1 - x0, yBottom - y0);

    ctx.strokeStyle = P.boundary;
    ctx.setLineDash([6, 5]);
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.moveTo(x0, y2);
    ctx.lineTo(x1, y2);
    ctx.stroke();
    ctx.setLineDash([]);

    ctx.strokeStyle = P.axis;
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(x0, map.y(4));
    ctx.lineTo(x1, map.y(4));
    ctx.stroke();

    ctx.font = "14px ui-monospace, monospace";
    ctx.fillStyle = P.label0;
    ctx.fillText("L0  [0, 2)", x0 + 8, map.y(1.85));
    ctx.fillStyle = P.label1;
    ctx.fillText("L1  [2, ∞)", x0 + 8, map.y(3.85));
  }

  function drawAreas(ctx, map, world, t) {
    const y0 = map.y(0);
    ctx.strokeStyle = P.ground;
    ctx.lineWidth = 2.5;
    ctx.beginPath();
    ctx.moveTo(map.x(X_MIN), y0);
    ctx.lineTo(map.x(X_MAX), y0);
    ctx.stroke();

    for (const area of world.areas) {
      const x = map.x(area.xMin);
      const w = map.x(area.xMax) - x;
      if (area.id.startsWith("stairs")) {
        const top = map.y(area.height);
        ctx.fillStyle = P.stairsFill;
        ctx.strokeStyle = P.stairsStroke;
        ctx.lineWidth = 1.5;
        ctx.fillRect(x, top, w, y0 - top);
        ctx.strokeRect(x, top, w, y0 - top);
      } else if (area.id === "platform") {
        const top = map.y(2.0);
        const slab = map.y(1.84);
        ctx.fillStyle = P.platformFill;
        ctx.strokeStyle = P.platformStroke;
        ctx.lineWidth = 1.8;
        ctx.fillRect(x, top, w, slab - top);
        ctx.strokeRect(x, top, w, slab - top);
        ctx.font = "13px system-ui, sans-serif";
        ctx.fillStyle = P.platformText;
        ctx.fillText("platform 2.0", x + 8, top - 7);
      } else if (area.id === "ice") {
        ctx.fillStyle = P.iceFill;
        ctx.fillRect(x, y0 - 7, w, 10);
        ctx.font = "13px system-ui, sans-serif";
        ctx.fillStyle = P.iceText;
        ctx.fillText("ice", x + 8, y0 + 18);
      } else if (area.id === "bush") {
        const top = map.y(0.45);
        ctx.fillStyle = P.bushFill;
        ctx.fillRect(x, top, w, y0 - top);
        ctx.font = "13px system-ui, sans-serif";
        ctx.fillStyle = P.bushText;
        ctx.fillText("bush", x + 10, top - 5);
      } else if (area.id === "bump") {
        const top = map.y(0.3);
        ctx.save();
        ctx.strokeStyle = P.bumpStroke;
        ctx.setLineDash([4, 3]);
        ctx.lineWidth = 1.6;
        ctx.strokeRect(x, top, w, y0 - top);
        ctx.restore();
        ctx.font = "13px system-ui, sans-serif";
        ctx.fillStyle = P.bumpText;
        ctx.fillText(t("legendBump"), x + 2, top - 6);
      }
    }
  }

  function drawPrism(ctx, map, entity) {
    const p = entity.StaticCollision;
    if (!p) return null;
    const x = map.x(p.minX);
    const w = map.x(p.maxX) - x;
    const top = map.y(p.maxY);
    const bottom = map.y(p.minY);
    ctx.fillStyle = P.prismFill;
    ctx.strokeStyle = P.prismStroke;
    ctx.lineWidth = 2;
    ctx.fillRect(x, top, w, bottom - top);
    ctx.strokeRect(x, top, w, bottom - top);
    ctx.font = "13px system-ui, sans-serif";
    ctx.fillStyle = P.prismText;
    ctx.fillText("#" + entity.id + " prism", x - 12, top - 7);
    return { id: entity.id, x: x + w / 2, y: (top + bottom) / 2 };
  }

  function drawEntity(ctx, map, world, entity, selectedId, t) {
    const b = entity.PhysicsBody;
    const s = entity.SurfaceState;
    const color = entityColor(entity.id);
    const x = map.x(b.x);
    const foot = map.y(b.footY);
    const top = map.y(b.footY + b.height);
    const visFoot = map.y(s.visualY);
    const visTop = map.y(s.visualY + b.height);

    ctx.fillStyle = color.soft;
    ctx.strokeStyle = color.fill;
    ctx.lineWidth = selectedId === entity.id ? 2.6 : 1.8;
    ctx.fillRect(x - 8, top, 16, foot - top);
    ctx.strokeRect(x - 8, top, 16, foot - top);

    const h = world.settings.layerHeight;
    for (let layer = 1; layer < world.settings.layerCount; layer++) {
      const boundaryY = layer * h;
      if (boundaryY > b.footY + 1e-4 && boundaryY < b.footY + b.height - 1e-4) {
        const py = map.y(boundaryY);
        ctx.save();
        ctx.strokeStyle = P.splitLine;
        ctx.setLineDash([3, 3]);
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        ctx.moveTo(x - 8, py);
        ctx.lineTo(x + 8, py);
        ctx.stroke();
        ctx.restore();
      }
    }

    ctx.fillStyle = color.fill;
    roundRect(ctx, x - 12, visTop, 24, visFoot - visTop, 12);
    ctx.fill();
    if (entity.Gravity) {
      const cy = (visTop + visFoot) / 2;
      ctx.fillStyle = P.gravityBg;
      ctx.beginPath();
      ctx.arc(x, cy, 7, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = color.fill;
      ctx.font = "bold 10px ui-monospace, monospace";
      ctx.fillText("G", x - 3.5, cy + 3.5);
    }

    if (s.grounded) {
      const m = s.material;
      ctx.fillStyle = m.viscosity > 0
        ? P.materialBush
        : (m.friction < 0.3 ? P.materialIce : P.materialDefault);
      ctx.fillRect(x - 14, foot - 2, 28, 4);
    }

    if (Math.abs(s.visualY - s.collisionY) > 1e-3) {
      ctx.save();
      ctx.strokeStyle = P.visualOffset;
      ctx.setLineDash([3, 3]);
      ctx.beginPath();
      ctx.moveTo(x + 16, foot);
      ctx.lineTo(x + 16, visFoot);
      ctx.stroke();
      ctx.restore();
      ctx.fillStyle = P.visualOffsetText;
      ctx.font = "13px ui-monospace, monospace";
      ctx.fillText("+" + (s.visualY - s.collisionY).toFixed(2), x + 20, visFoot - 3);
    }

    if (Math.abs(b.velocityX) > 0.03) {
      const cy = (visTop + visFoot) / 2;
      const len = Math.max(-80, Math.min(80, b.velocityX * 16));
      ctx.strokeStyle = P.arrow;
      ctx.fillStyle = P.arrow;
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(x, cy);
      ctx.lineTo(x + len, cy);
      ctx.stroke();
      const dir = len >= 0 ? 1 : -1;
      ctx.beginPath();
      ctx.moveTo(x + len, cy);
      ctx.lineTo(x + len - 7 * dir, cy - 4);
      ctx.lineTo(x + len - 7 * dir, cy + 4);
      ctx.closePath();
      ctx.fill();
    }

    ctx.font = "bold 14px system-ui, sans-serif";
    ctx.fillStyle = P.label;
    ctx.fillText("#" + entity.id + " " + t("entity" + entity.id), x - 20, Math.min(visTop, top) - 22);
    ctx.font = "13px ui-monospace, monospace";
    ctx.fillStyle = P.meta;
    ctx.fillText("layers " + tf.model.formatLayers(b.layersBits), x - 20, Math.min(visTop, top) - 9);

    if (selectedId === entity.id) {
      ctx.save();
      ctx.strokeStyle = P.selected;
      ctx.lineWidth = 2.5;
      ctx.setLineDash([5, 4]);
      ctx.beginPath();
      ctx.arc(x, (Math.min(visTop, top) + Math.max(visFoot, foot)) / 2, 30, 0, Math.PI * 2);
      ctx.stroke();
      ctx.restore();
    }

    return {
      id: entity.id,
      x,
      y: (Math.min(visTop, top) + Math.max(visFoot, foot)) / 2,
    };
  }

  function draw(canvas, world, selectedId, t) {
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    P = tf.theme && tf.theme.isDark() ? DARK : LIGHT;
    const map = mapper(canvas);
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.fillStyle = P.bg;
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    drawBands(ctx, map, canvas);
    drawAreas(ctx, map, world, t);

    const screens = [];
    for (const entity of world.entities) {
      if (entity.StaticCollision && !entity.PhysicsBody) {
        const s = drawPrism(ctx, map, entity);
        if (s) screens.push(s);
      }
    }
    for (const entity of world.entities) {
      if (entity.PhysicsBody && entity.SurfaceState) {
        screens.push(drawEntity(ctx, map, world, entity, selectedId, t));
      }
    }
    canvas.__entityScreens = screens;
  }

  function hitTest(canvas, event) {
    const rect = canvas.getBoundingClientRect();
    const x = (event.clientX - rect.left) * (canvas.width / rect.width);
    const y = (event.clientY - rect.top) * (canvas.height / rect.height);
    const screens = canvas.__entityScreens || [];
    let best = null;
    for (const s of screens) {
      const d = Math.hypot(s.x - x, s.y - y);
      if (d <= 42 && (!best || d < best.d)) best = { d, id: s.id };
    }
    return best ? best.id : null;
  }

  window.TwoFive.world = window.TwoFive.world || {};
  window.TwoFive.world.canvas = { draw, hitTest };
})();
