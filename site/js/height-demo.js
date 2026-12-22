(function () {
  // Demo game rules. The library itself has no such defaults.
  const STEP_UP = 0.5;
  const STEP_DOWN = 0.5;
  const RATE = 12.0;
  const GRAVITY = 20.0;
  const AUTO_SPEED = 1.9;

  const X_MIN = -3.5;
  const X_MAX = 6.5;
  const LEFT = 64;
  const RIGHT = 884;
  const BASELINE = 228;
  const PIXELS_PER_METER = 78;

  function init() {
    const canvas = document.getElementById("height-canvas");
    if (!canvas || !canvas.getContext) return;
    const ctx = canvas.getContext("2d");
    const slider = document.getElementById("height-x");
    const sliderOut = document.getElementById("height-x-out");
    const playBtn = document.getElementById("height-play");
    const readLayer = document.getElementById("read-layer");
    const readSurface = document.getElementById("read-surface");
    const readSupport = document.getElementById("read-support");
    const readDecision = document.getElementById("read-decision");

    let x = slider ? Number(slider.value) : -2.8;
    let layer = 0;
    let footY = 0;
    let velocityY = 0;
    let grounded = true;
    let auto = false;
    let decisionKey = "decisionGrounded";
    let supportInfo = null;
    let transitioned = false;
    let last = performance.now();

    function stairsHeight(px) {
      if (px < -2 || px > 2) return null;
      const step = Math.min(4, Math.floor((px + 2) / 0.8));
      return (step + 1) * 0.4;
    }

    function surfaceAt(activeLayer, px) {
      const stair = stairsHeight(px);
      if (stair !== null) return stair;
      return activeLayer === 1 ? 2.0 : 0.0;
    }

    function gameTransition(activeLayer, px, surface) {
      const onStairs = px >= -2 && px <= 2;
      if (!onStairs) return null;
      if (activeLayer === 0 && surface >= 2.0 - 0.01) return 1;
      if (activeLayer === 1 && surface <= 0.4 + 0.01) return 0;
      return null;
    }

    function updatePlayLabel() {
      if (!playBtn) return;
      playBtn.textContent = window.TwoFive.t(auto ? "heightPause" : "heightAuto");
    }

    if (slider) {
      slider.addEventListener("input", () => {
        auto = false;
        updatePlayLabel();
        x = Number(slider.value);
      });
    }
    if (playBtn) {
      playBtn.addEventListener("click", () => {
        auto = !auto;
        if (auto && x >= 6.0) {
          x = -2.8;
          layer = 0;
          footY = 0;
          velocityY = 0;
          grounded = true;
        }
        updatePlayLabel();
      });
    }
    window.TwoFive.onLangChange(updatePlayLabel);

    function step(dt) {
      if (auto) {
        x = Math.min(6.3, x + AUTO_SPEED * dt);
        if (x >= 6.3) {
          auto = false;
          updatePlayLabel();
        }
        if (slider) slider.value = String(x);
      }
      if (x <= -2.8) {
        layer = 0;
        footY = 0;
        velocityY = 0;
        grounded = true;
      }

      transitioned = false;
      let surface = surfaceAt(layer, x);
      const nextLayer = gameTransition(layer, x, surface);
      if (nextLayer !== null) {
        layer = nextLayer;
        transitioned = true;
        surface = surfaceAt(layer, x);
      }

      supportInfo = null;
      if (grounded && surface > footY + STEP_UP + 1e-4) {
        decisionKey = "decisionBlocked";
        velocityY = 0;
        grounded = true;
      } else if (grounded) {
        const origin = footY + STEP_UP;
        const minHeight = footY - STEP_DOWN;
        if (surface <= origin && surface >= minHeight) {
          supportInfo = { height: surface, layer };
        }
        if (supportInfo) {
          if (surface > footY + 0.01) decisionKey = "decisionClimb";
          else if (surface < footY - 0.01) decisionKey = "decisionDescend";
          else decisionKey = "decisionGrounded";
          const factor = Math.min(1, Math.max(0, RATE * dt));
          footY += (surface - footY) * factor;
          velocityY = 0;
          grounded = true;
        } else {
          decisionKey = "decisionFall";
          grounded = false;
          velocityY -= GRAVITY * dt;
          const nextY = footY + velocityY * dt;
          if (nextY <= surface) {
            footY = surface;
            velocityY = 0;
            grounded = true;
            supportInfo = { height: surface, layer };
          } else {
            footY = nextY;
          }
        }
      } else {
        decisionKey = "decisionFall";
        velocityY -= GRAVITY * dt;
        const nextY = footY + velocityY * dt;
        if (nextY <= surface) {
          footY = surface;
          velocityY = 0;
          grounded = true;
          supportInfo = { height: surface, layer };
          decisionKey = "decisionGrounded";
        } else {
          footY = nextY;
        }
      }
      if (transitioned) decisionKey = "decisionTransition";
    }

    function updateReadout() {
      const t = window.TwoFive.t;
      if (sliderOut) sliderOut.textContent = x.toFixed(2);
      if (readLayer) readLayer.textContent = String(layer);
      if (readSurface) readSurface.textContent = surfaceAt(layer, x).toFixed(2) + " м";
      if (readSupport) {
        if (supportInfo) {
          readSupport.textContent = t("supportFound", {
            h: supportInfo.height.toFixed(2),
            l: supportInfo.layer
          });
        } else {
          readSupport.textContent = t("supportNone");
        }
      }
      if (readDecision) readDecision.textContent = t(decisionKey);
    }

    function mx(worldX) {
      return LEFT + ((worldX - X_MIN) / (X_MAX - X_MIN)) * (RIGHT - LEFT);
    }
    function my(worldY) {
      return BASELINE - worldY * PIXELS_PER_METER;
    }

    function draw() {
      const t = window.TwoFive.t;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.fillStyle = "#fbf9f3";
      ctx.fillRect(0, 0, canvas.width, canvas.height);

      // Ground and upper platform edges.
      ctx.strokeStyle = "#3b443e";
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(mx(X_MIN), my(0));
      ctx.lineTo(mx(X_MAX), my(0));
      ctx.stroke();

      ctx.strokeStyle = "#6c5aa0";
      ctx.setLineDash([6, 5]);
      ctx.beginPath();
      ctx.moveTo(mx(X_MIN), my(2));
      ctx.lineTo(mx(X_MAX), my(2));
      ctx.stroke();
      ctx.setLineDash([]);

      // Stair steps.
      for (let i = 0; i < 5; i++) {
        const x0 = -2 + i * 0.8;
        const x1 = x0 + 0.8;
        const h = (i + 1) * 0.4;
        ctx.fillStyle = "#f1e4c2";
        ctx.strokeStyle = "#a7863d";
        ctx.lineWidth = 1.5;
        ctx.fillRect(mx(x0), my(h), mx(x1) - mx(x0), my(0) - my(h));
        ctx.strokeRect(mx(x0), my(h), mx(x1) - mx(x0), my(0) - my(h));
      }

      // Labels.
      ctx.font = "13px system-ui, sans-serif";
      ctx.fillStyle = "#2f6b4f";
      ctx.fillText(t("heightGround"), mx(-3.35), my(0.25));
      ctx.fillStyle = "#6c5aa0";
      ctx.fillText(t("heightUpper"), mx(3.7), my(2.28));
      ctx.fillStyle = "#8a651b";
      ctx.fillText(t("heightStairs"), mx(-1.95), my(2.28));

      const px = mx(x);
      const surface = surfaceAt(layer, x);
      const surfacePy = my(surface);
      const footPy = my(footY);

      // Vertical probe line.
      ctx.strokeStyle = "#b7b1a2";
      ctx.setLineDash([3, 4]);
      ctx.beginPath();
      ctx.moveTo(px, my(0));
      ctx.lineTo(px, Math.min(surfacePy, footPy) - 6);
      ctx.stroke();
      ctx.setLineDash([]);

      // Surface marker.
      ctx.fillStyle = "#3b443e";
      ctx.beginPath();
      ctx.arc(px, surfacePy, 4, 0, Math.PI * 2);
      ctx.fill();

      // Body marker.
      ctx.fillStyle = layer === 0 ? "#1d5b86" : "#7b4a96";
      ctx.beginPath();
      ctx.arc(px, footPy - 8, 12, 0, Math.PI * 2);
      ctx.fill();
      ctx.fillStyle = "#fffdf7";
      ctx.font = "11px ui-monospace, monospace";
      ctx.fillText("L" + layer, px - 7, footPy - 4);

      // Bottom info.
      ctx.fillStyle = "#5c665f";
      ctx.font = "12px ui-monospace, monospace";
      ctx.fillText(
        "step_up=" + STEP_UP + "  step_down=" + STEP_DOWN +
        "  gravity=" + GRAVITY + "  x=" + x.toFixed(2) + "  y=" + footY.toFixed(2),
        16,
        canvas.height - 12
      );
    }

    function frame(now) {
      const dt = Math.min(0.05, Math.max(0, (now - last) / 1000));
      last = now;
      step(dt);
      updateReadout();
      draw();
      requestAnimationFrame(frame);
    }

    updatePlayLabel();
    requestAnimationFrame(frame);
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.initHeightDemo = init;
})();
