(function () {
  const DT = 1 / 60;
  const WALL_X0 = 5.2;
  const WALL_X1 = 5.8;
  const RADIUS = 0.22;
  const X_MIN = 0.8;
  const X_MAX = 9.8;
  const Z_LIMIT = 0.92;
  const CYCLE = 2.4;

  function init() {
    const canvas = document.getElementById("swept-canvas");
    if (!canvas || !canvas.getContext) return;
    const ctx = canvas.getContext("2d");
    const speedInput = document.getElementById("swept-speed");
    const speedOut = document.getElementById("swept-speed-out");
    const restartBtn = document.getElementById("swept-restart");

    let speed = speedInput ? Number(speedInput.value) : 70;
    let time = 0;
    let naiveX = X_MIN;
    let sweptX = X_MIN;
    let sweptZ = -0.72;
    let sweptVz = speed * 0.14;
    let naiveTrail = [];
    let sweptTrail = [];
    let naiveTunneled = false;
    let sweptSliding = false;
    let last = performance.now();
    let trailTimer = 0;

    function reset() {
      time = 0;
      naiveX = X_MIN;
      sweptX = X_MIN;
      sweptZ = -0.72;
      sweptVz = speed * 0.14;
      naiveTrail = [];
      sweptTrail = [];
      naiveTunneled = false;
      sweptSliding = false;
      trailTimer = 0;
    }

    if (speedInput) {
      speedInput.addEventListener("input", () => {
        speed = Number(speedInput.value);
        if (speedOut) speedOut.textContent = String(speed);
        reset();
      });
      if (speedOut) speedOut.textContent = String(speed);
    }
    if (restartBtn) restartBtn.addEventListener("click", reset);

    function update(dt) {
      time += dt;
      if (time > CYCLE) reset();
      const subSteps = 2;
      const sdt = dt / subSteps;
      for (let i = 0; i < subSteps; i++) {
        // Naive step: no sweep, just integrate.
        naiveX += speed * sdt;
        if (naiveX > X_MAX) naiveX = X_MAX;
        if (naiveX > WALL_X1 + RADIUS) naiveTunneled = true;

        // Swept + slide step against a vertical wall.
        const leftContact = WALL_X0 - RADIUS;
        sweptVz = speed * 0.14;
        if (sweptX < leftContact) {
          const nextX = sweptX + speed * sdt;
          if (nextX >= leftContact) {
            sweptX = leftContact;
            sweptSliding = true;
          } else {
            sweptX = nextX;
            sweptZ += sweptVz * sdt;
          }
        } else {
          sweptSliding = true;
          sweptZ += sweptVz * sdt;
          if (sweptZ > Z_LIMIT) sweptZ = Z_LIMIT;
        }
      }
      if (sweptZ > Z_LIMIT) sweptZ = Z_LIMIT;
      trailTimer += dt;
      if (trailTimer > 0.03) {
        trailTimer = 0;
        naiveTrail.push(naiveX);
        sweptTrail.push([sweptX, sweptZ]);
        if (naiveTrail.length > 52) naiveTrail.shift();
        if (sweptTrail.length > 52) sweptTrail.shift();
      }
    }

    function laneGeometry(centerY) {
      const left = 58;
      const right = 902;
      const scaleX = (right - left) / 10.0;
      const scaleZ = 44;
      return { left, right, scaleX, scaleZ, centerY };
    }

    function worldX(x, geo) { return geo.left + x * geo.scaleX; }
    function worldZ(z, geo) { return geo.centerY + z * geo.scaleZ; }

    function drawLane(centerY, title, status, color, isSwept) {
      const t = window.TwoFive.t;
      const geo = laneGeometry(centerY);
      const top = centerY - 58;
      const height = 116;
      ctx.save();
      ctx.fillStyle = "rgba(13, 31, 26, 0.72)";
      ctx.strokeStyle = "rgba(154, 230, 190, 0.16)";
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.roundRect(34, top, 892, height, 18);
      ctx.fill();
      ctx.stroke();

      // Lane center line.
      ctx.beginPath();
      ctx.setLineDash([6, 8]);
      ctx.moveTo(geo.left, centerY);
      ctx.lineTo(geo.right, centerY);
      ctx.strokeStyle = "rgba(154, 230, 190, 0.09)";
      ctx.lineWidth = 1;
      ctx.stroke();
      ctx.setLineDash([]);

      // Wall.
      const wallL = worldX(WALL_X0, geo);
      const wallR = worldX(WALL_X1, geo);
      ctx.fillStyle = "rgba(255, 140, 107, 0.22)";
      ctx.strokeStyle = "rgba(255, 140, 107, 0.8)";
      ctx.lineWidth = 1.5;
      ctx.beginPath();
      ctx.roundRect(wallL, top + 13, wallR - wallL, height - 26, 8);
      ctx.fill();
      ctx.stroke();
      ctx.font = "600 11px Inter, system-ui, sans-serif";
      ctx.fillStyle = "rgba(255, 180, 157, 0.9)";
      ctx.fillText(t("sweptWall"), wallL + 4, top + 28);

      // Trail.
      if (!isSwept) {
        ctx.beginPath();
        naiveTrail.forEach((x, i) => {
          const px = Math.min(worldX(x, geo), worldX(9.85, geo));
          const py = centerY + 22;
          if (i === 0) ctx.moveTo(px, py);
          else ctx.lineTo(px, py);
        });
        ctx.strokeStyle = "rgba(255, 140, 107, 0.35)";
        ctx.lineWidth = 2;
        ctx.stroke();
      } else {
        ctx.beginPath();
        sweptTrail.forEach((p, i) => {
          const px = worldX(p[0], geo);
          const py = worldZ(p[1], geo);
          if (i === 0) ctx.moveTo(px, py);
          else ctx.lineTo(px, py);
        });
        ctx.strokeStyle = "rgba(111, 242, 189, 0.4)";
        ctx.lineWidth = 2;
        ctx.stroke();
      }

      // Circle.
      const cx = worldX(isSwept ? sweptX : naiveX, geo);
      const cy = isSwept ? worldZ(sweptZ, geo) : centerY + 22;
      const rpx = RADIUS * geo.scaleX;
      ctx.beginPath();
      ctx.arc(cx, cy, rpx, 0, Math.PI * 2);
      ctx.fillStyle = color;
      ctx.shadowColor = color;
      ctx.shadowBlur = 18;
      ctx.fill();
      ctx.shadowBlur = 0;

      // Labels.
      ctx.font = "700 13px Inter, system-ui, sans-serif";
      ctx.fillStyle = "rgba(237, 248, 242, 0.92)";
      ctx.fillText(title, 50, top + 22);
      ctx.font = "600 12px Inter, system-ui, sans-serif";
      ctx.fillStyle = isSwept ? "rgba(111, 242, 189, 0.95)" : "rgba(255, 180, 157, 0.95)";
      ctx.fillText(status, 50, top + 40);

      ctx.font = "500 11px JetBrains Mono, monospace";
      ctx.fillStyle = "rgba(154, 181, 169, 0.9)";
      ctx.fillText("dt = 1/60 s · Δx = " + (speed * DT).toFixed(2) + " m", 660, top + 22);
      ctx.restore();
    }

    function draw() {
      const t = window.TwoFive.t;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      const bg = ctx.createLinearGradient(0, 0, 0, canvas.height);
      bg.addColorStop(0, "#061310");
      bg.addColorStop(1, "#040b09");
      ctx.fillStyle = bg;
      ctx.fillRect(0, 0, canvas.width, canvas.height);

      const naiveStatus = naiveTunneled ? t("sweptTunneled") : "…";
      const sweptStatus = sweptSliding ? t("sweptSliding") : "…";
      drawLane(84, t("sweptNaive"), naiveStatus, "#ff8c6b", false);
      drawLane(216, t("sweptSwept"), sweptStatus, "#6ff2bd", true);
    }

    function frame(now) {
      const dt = Math.min(0.05, Math.max(0, (now - last) / 1000));
      last = now;
      update(dt);
      draw();
      requestAnimationFrame(frame);
    }

    reset();
    requestAnimationFrame(frame);
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.initSweptDemo = init;
})();
