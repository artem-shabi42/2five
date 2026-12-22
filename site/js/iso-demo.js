(function () {
  const CX = 480;
  const CY = 280;
  const SX = 36;
  const SY = 16;
  const ELEV = 56;
  const WALL = 0.6;

  function project(x, z, y) {
    return {
      x: CX + (x - z) * SX,
      y: CY + (x + z) * SY - y * ELEV
    };
  }

  function quad(ctx, points, fill, stroke, lineWidth) {
    ctx.beginPath();
    points.forEach((p, i) => {
      const s = project(p[0], p[1], p[2]);
      if (i === 0) ctx.moveTo(s.x, s.y);
      else ctx.lineTo(s.x, s.y);
    });
    ctx.closePath();
    if (fill) { ctx.fillStyle = fill; ctx.fill(); }
    if (stroke) { ctx.strokeStyle = stroke; ctx.lineWidth = lineWidth || 1.5; ctx.stroke(); }
  }

  function makeBody(id, layer, x, z, vx, vz) {
    return { id, layer, x, z, vx, vz, homeX: x, homeZ: z, homeVx: vx, homeVz: vz, flash: 0 };
  }

  function initialBodies() {
    return [
      makeBody(1, 0, 2.0, 0.0, 0.15, 0.02),
      makeBody(2, 0, -3.2, -2.2, -0.12, 0.16),
      makeBody(3, 0, 3.4, 2.4, 0.18, -0.10),
      makeBody(4, 0, -1.2, 2.8, 0.10, 0.12),
      makeBody(5, 1, 2.0, 0.0, -0.08, 0.10),
      makeBody(6, 1, 5.2, -1.4, 0.12, 0.06),
      makeBody(7, 1, 4.6, 2.1, -0.10, -0.08),
      makeBody(8, 1, 6.2, 1.0, -0.06, 0.10)
    ];
  }

  function bounds(layer) {
    return layer === 0
      ? { minX: -7.0, maxX: 7.0, minZ: -4.2, maxZ: 4.2 }
      : { minX: 1.6, maxX: 6.9, minZ: -3.5, maxZ: 3.5 };
  }

  function init() {
    const canvas = document.getElementById("iso-canvas");
    if (!canvas || !canvas.getContext) return;
    const ctx = canvas.getContext("2d");
    let bodies = initialBodies();
    let explosions = [];
    let mode = "0";
    let last = performance.now();

    const explodeBtn = document.getElementById("iso-explode");
    const resetBtn = document.getElementById("iso-reset");
    const modeButtons = Array.from(document.querySelectorAll("[data-explode-layers]"));

    modeButtons.forEach((btn) => {
      btn.addEventListener("click", () => {
        mode = btn.dataset.explodeLayers;
        modeButtons.forEach((b) => b.classList.toggle("is-active", b === btn));
      });
    });

    function triggerExplosion() {
      const radius = 5.6;
      const strength = 15;
      const layers = mode === "both" ? [0, 1] : [Number(mode)];
      explosions.push({ age: 0, ttl: 0.8, radius, layers, mode });
      for (const body of bodies) {
        if (!layers.includes(body.layer)) continue;
        const dx = body.x;
        const dz = body.z;
        const dist = Math.hypot(dx, dz);
        if (dist > radius) continue;
        const nx = dist > 1e-5 ? dx / dist : 1;
        const nz = dist > 1e-5 ? dz / dist : 0;
        const falloff = 1 - dist / radius;
        body.vx += nx * strength * falloff;
        body.vz += nz * strength * falloff;
        body.flash = 1;
      }
    }

    if (explodeBtn) explodeBtn.addEventListener("click", triggerExplosion);
    if (resetBtn) {
      resetBtn.addEventListener("click", () => {
        bodies = initialBodies();
        explosions = [];
      });
    }

    function update(dt) {
      const damp = Math.exp(-0.55 * dt);
      for (const body of bodies) {
        body.x += body.vx * dt;
        body.z += body.vz * dt;
        body.vx *= damp;
        body.vz *= damp;
        body.flash = Math.max(0, body.flash - dt * 2.4);
        const b = bounds(body.layer);
        const margin = body.layer === 0 ? 0.4 : 0.32;
        if (body.x < b.minX + margin) { body.x = b.minX + margin; body.vx = Math.abs(body.vx) * WALL; }
        if (body.x > b.maxX - margin) { body.x = b.maxX - margin; body.vx = -Math.abs(body.vx) * WALL; }
        if (body.z < b.minZ + margin) { body.z = b.minZ + margin; body.vz = Math.abs(body.vz) * WALL; }
        if (body.z > b.maxZ - margin) { body.z = b.maxZ - margin; body.vz = -Math.abs(body.vz) * WALL; }
      }
      for (const ex of explosions) ex.age += dt;
      explosions = explosions.filter((ex) => ex.age < ex.ttl);
    }

    function drawFloor(layer, y, x0, x1, z0, z1, fill, stroke) {
      quad(ctx, [
        [x0, z0, y], [x1, z0, y], [x1, z1, y], [x0, z1, y]
      ], fill, stroke, 2);
      ctx.save();
      ctx.strokeStyle = "rgba(154, 230, 190, 0.10)";
      ctx.lineWidth = 1;
      for (let x = Math.ceil(x0); x < x1; x += 1) {
        const a = project(x, z0, y);
        const b = project(x, z1, y);
        ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke();
      }
      for (let z = Math.ceil(z0); z < z1; z += 1) {
        const a = project(x0, z, y);
        const b = project(x1, z, y);
        ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke();
      }
      ctx.restore();
    }

    function drawStairs() {
      const steps = 5;
      const start = -2.0;
      const end = 2.0;
      const width = 1.0;
      const len = (end - start) / steps;
      for (let i = 0; i < steps; i++) {
        const x0 = start + i * len;
        const x1 = x0 + len;
        const y = (i + 1) * 0.4;
        quad(ctx, [
          [x0, -width, y], [x1, -width, y], [x1, width, y], [x0, width, y]
        ], "rgba(255, 214, 102, 0.20)", "rgba(255, 214, 102, 0.55)", 1.2);
      }
    }

    function drawExplosions() {
      for (const ex of explosions) {
        const progress = ex.age / ex.ttl;
        const radius = ex.radius * (0.2 + 0.8 * Math.sqrt(progress));
        const alpha = (1 - progress) * 0.8;
        for (const layer of ex.layers) {
          const y = layer * 2.0 + 0.05;
          const pts = [];
          for (let i = 0; i <= 48; i++) {
            const a = (i / 48) * Math.PI * 2;
            pts.push([Math.cos(a) * radius, Math.sin(a) * radius, y]);
          }
          const first = project(pts[0][0], pts[0][1], pts[0][2]);
          ctx.beginPath();
          ctx.moveTo(first.x, first.y);
          for (let i = 1; i < pts.length; i++) {
            const p = project(pts[i][0], pts[i][1], pts[i][2]);
            ctx.lineTo(p.x, p.y);
          }
          ctx.strokeStyle = layer === 0
            ? "rgba(255, 140, 107, " + alpha.toFixed(3) + ")"
            : "rgba(179, 148, 255, " + alpha.toFixed(3) + ")";
          ctx.lineWidth = 3;
          ctx.stroke();
        }
      }
    }

    function drawLabel(text, worldX, worldZ, y, color) {
      const p = project(worldX, worldZ, y);
      ctx.font = "600 13px Inter, system-ui, sans-serif";
      ctx.fillStyle = color;
      ctx.fillText(text, p.x, p.y);
    }

    function drawBodies() {
      const sorted = bodies.slice().sort((a, b) => {
        const pa = project(a.x, a.z, a.layer * 2.0);
        const pb = project(b.x, b.z, b.layer * 2.0);
        return pa.y - pb.y;
      });
      for (const body of sorted) {
        const y = body.layer * 2.0;
        const p = project(body.x, body.z, y);
        const color = body.layer === 0 ? "#ff8c6b" : "#b394ff";
        const glow = body.layer === 0 ? "rgba(255, 140, 107," : "rgba(179, 148, 255,";
        ctx.beginPath();
        ctx.ellipse(p.x, p.y, 12, 7, 0, 0, Math.PI * 2);
        ctx.fillStyle = "rgba(0,0,0,0.35)";
        ctx.fill();
        ctx.beginPath();
        ctx.arc(p.x, p.y - 5, body.layer === 0 ? 7.5 : 8.5, 0, Math.PI * 2);
        ctx.fillStyle = color;
        ctx.fill();
        if (body.flash > 0) {
          ctx.beginPath();
          ctx.arc(p.x, p.y - 5, 13 + (1 - body.flash) * 10, 0, Math.PI * 2);
          ctx.strokeStyle = glow + (body.flash * 0.85).toFixed(3) + ")";
          ctx.lineWidth = 2.5;
          ctx.stroke();
        }
        // Velocity arrow.
        const speed = Math.hypot(body.vx, body.vz);
        if (speed > 0.08) {
          const tip = project(body.x + body.vx * 0.16, body.z + body.vz * 0.16, y);
          ctx.beginPath();
          ctx.moveTo(p.x, p.y - 5);
          ctx.lineTo(tip.x, tip.y - 5);
          ctx.strokeStyle = glow + "0.75)";
          ctx.lineWidth = 2;
          ctx.stroke();
        }
      }
      // Show vertical overlap between the two bodies at (2, 0).
      const a = project(2.0, 0.0, 0.0);
      const b = project(2.0, 0.0, 2.0);
      ctx.save();
      ctx.setLineDash([4, 5]);
      ctx.beginPath();
      ctx.moveTo(a.x, a.y - 5);
      ctx.lineTo(b.x, b.y - 5);
      ctx.strokeStyle = "rgba(237, 248, 242, 0.35)";
      ctx.lineWidth = 1.5;
      ctx.stroke();
      ctx.restore();
    }

    function draw() {
      const t = window.TwoFive.t;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      const bg = ctx.createLinearGradient(0, 0, 0, canvas.height);
      bg.addColorStop(0, "#071512");
      bg.addColorStop(1, "#040c0a");
      ctx.fillStyle = bg;
      ctx.fillRect(0, 0, canvas.width, canvas.height);

      drawFloor(0, 0, -8, 8, -5, 5, "rgba(111, 242, 189, 0.075)", "rgba(111, 242, 189, 0.45)");
      drawFloor(1, 2, 1, 7.5, -4, 4, "rgba(179, 148, 255, 0.12)", "rgba(179, 148, 255, 0.65)");
      drawStairs();
      drawExplosions();
      drawBodies();

      drawLabel(t("isoCanvasLayer0"), -8.0, 5.0, 0, "rgba(111, 242, 189, 0.95)");
      drawLabel(t("isoCanvasLayer1"), 1.0, -4.0, 2, "rgba(179, 148, 255, 0.95)");
      ctx.font = "500 12px Inter, system-ui, sans-serif";
      ctx.fillStyle = "rgba(237, 248, 242, 0.62)";
      ctx.font = "500 12px Inter, system-ui, sans-serif";
      const modeLabel = mode === "both"
        ? t("isoCanvasLayers") + " 0 + 1"
        : t("isoCanvasLayers") + " " + mode;
      ctx.fillText(t("isoCanvasExplosion") + ": " + modeLabel, 20, canvas.height - 18);
    }

    function frame(now) {
      const dt = Math.min(0.05, Math.max(0, (now - last) / 1000));
      last = now;
      update(dt);
      draw();
      requestAnimationFrame(frame);
    }

    requestAnimationFrame(frame);
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.initIsoDemo = init;
})();
