(function () {
  const STEP_UP = 0.5;
  const SMOOTH_RATE = 12;
  const AUTO_SPEED = 1.8;
  const X_MIN = -3.5;
  const X_MAX = 6.5;
  const LEFT = 70;
  const RIGHT = 890;
  const BASELINE = 270;
  const Y_SCALE = 85;

  function init() {
    const canvas = document.getElementById("height-canvas");
    if (!canvas || !canvas.getContext) return;
    const ctx = canvas.getContext("2d");
    const slider = document.getElementById("height-x");
    const sliderOut = document.getElementById("height-x-out");
    const playBtn = document.getElementById("height-play");
    const layerOut = document.getElementById("height-layer-out");
    const targetOut = document.getElementById("height-target-out");
    const currentOut = document.getElementById("height-current-out");
    const stateOut = document.getElementById("height-state-out");

    let x = slider ? Number(slider.value) : -2.8;
    let currentY = 0;
    let layer = 0;
    let playing = false;
    let transitionFlash = 0;
    let blocked = false;
    let last = performance.now();

    function updatePlayLabel() {
      if (playBtn) playBtn.textContent = window.TwoFive.t(playing ? "heightPause" : "heightPlay");
    }

    function stairsHeight(px) {
      if (px < -2.0) return 0;
      if (px > 2.0) return 0;
      const step = Math.floor((px + 2.0) / 0.8);
      return Math.min(2.0, (Math.min(step, 4) + 1) * 0.4);
    }

    function targetHeight() {
      if (layer === 1) return 2.0;
      return stairsHeight(x);
    }

    function resetIfLeft() {
      if (x <= -2.75) {
        layer = 0;
        currentY = 0;
        transitionFlash = 0;
        blocked = false;
      }
    }

    if (slider) {
      slider.addEventListener("input", () => {
        playing = false;
        updatePlayLabel();
        x = Number(slider.value);
        resetIfLeft();
      });
    }

    if (playBtn) {
      playBtn.addEventListener("click", () => {
        playing = !playing;
        if (playing && x >= 6.2) {
          x = -2.8;
          layer = 0;
          currentY = 0;
        }
        updatePlayLabel();
      });
    }

    window.TwoFive.onLangChange(updatePlayLabel);

    function step(dt) {
      if (playing) {
        x = Math.min(6.4, x + AUTO_SPEED * dt);
        if (x >= 6.4) {
          playing = false;
          updatePlayLabel();
        }
        if (slider) slider.value = String(x);
      }
      if (sliderOut) sliderOut.textContent = x.toFixed(2);
      resetIfLeft();

      const target = targetHeight();
      blocked = false;
      if (target - currentY > STEP_UP + 1e-4) {
        blocked = true;
      } else {
        const factor = Math.min(1, Math.max(0, SMOOTH_RATE * dt));
        currentY += (target - currentY) * factor;
        if (layer === 0 && x >= 1.2 && x <= 2.05 && target >= 1.999) {
          layer = 1;
          transitionFlash = 1;
        }
      }
      transitionFlash = Math.max(0, transitionFlash - dt * 1.6);
      if (layerOut) layerOut.textContent = String(layer);
      if (targetOut) targetOut.textContent = target.toFixed(2) + " м";
      if (currentOut) currentOut.textContent = currentY.toFixed(2) + " м";
      if (stateOut) {
        const t = window.TwoFive.t;
        let key = "heightStateGrounded";
        if (blocked) key = "heightStateBlocked";
        else if (transitionFlash > 0.05) key = "heightStateTransition";
        else if (target > currentY + 0.02) key = "heightStateClimbing";
        else if (target < currentY - 0.02) key = "heightStateFalling";
        stateOut.textContent = t(key);
      }
    }

    function mx(px) { return LEFT + ((px - X_MIN) / (X_MAX - X_MIN)) * (RIGHT - LEFT); }
    function my(y) { return BASELINE - y * Y_SCALE; }

    function drawPlatform() {
      ctx.fillStyle = "rgba(111, 242, 189, 0.08)";
      ctx.fillRect(mx(X_MIN), my(0), mx(X_MAX) - mx(X_MIN), 14);
      ctx.strokeStyle = "rgba(111, 242, 189, 0.55)";
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(mx(X_MIN), my(0));
      ctx.lineTo(mx(X_MAX), my(0));
      ctx.stroke();

      // Layer 1 platform from the top stair onward.
      ctx.fillStyle = "rgba(179, 148, 255, 0.12)";
      ctx.fillRect(mx(1.2), my(2.0), mx(X_MAX) - mx(1.2), 16);
      ctx.strokeStyle = "rgba(179, 148, 255, 0.75)";
      ctx.beginPath();
      ctx.moveTo(mx(1.2), my(2.0));
      ctx.lineTo(mx(X_MAX), my(2.0));
      ctx.stroke();
      ctx.setLineDash([5, 7]);
      ctx.strokeStyle = "rgba(179, 148, 255, 0.28)";
      ctx.beginPath();
      ctx.moveTo(mx(X_MIN), my(2.0));
      ctx.lineTo(mx(X_MAX), my(2.0));
      ctx.stroke();
      ctx.setLineDash([]);

      // Stair steps.
      for (let i = 0; i < 5; i++) {
        const x0 = -2.0 + i * 0.8;
        const x1 = x0 + 0.8;
        const h = (i + 1) * 0.4;
        ctx.fillStyle = "rgba(255, 214, 102, 0.16)";
        ctx.strokeStyle = "rgba(255, 214, 102, 0.75)";
        ctx.lineWidth = 1.6;
        ctx.beginPath();
        ctx.rect(mx(x0), my(h), mx(x1) - mx(x0), my(0) - my(h));
        ctx.fill();
        ctx.stroke();
      }
    }

    function draw() {
      const t = window.TwoFive.t;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      const bg = ctx.createLinearGradient(0, 0, 0, canvas.height);
      bg.addColorStop(0, "#071512");
      bg.addColorStop(1, "#040b09");
      ctx.fillStyle = bg;
      ctx.fillRect(0, 0, canvas.width, canvas.height);

      drawPlatform();

      // Labels.
      ctx.font = "600 13px Inter, system-ui, sans-serif";
      ctx.fillStyle = "rgba(111, 242, 189, 0.92)";
      ctx.fillText(t("heightCanvasGround"), mx(-3.35), my(0.22));
      ctx.fillStyle = "rgba(179, 148, 255, 0.95)";
      ctx.fillText(t("heightCanvasUpper"), mx(3.35), my(2.28));
      ctx.fillStyle = "rgba(255, 214, 102, 0.9)";
      ctx.fillText(t("heightCanvasStairs"), mx(-1.95), my(2.28));

      // Target marker line.
      const target = targetHeight();
      const px = mx(x);
      const targetPy = my(target);
      const currentPy = my(currentY);
      ctx.setLineDash([4, 5]);
      ctx.strokeStyle = "rgba(237, 248, 242, 0.35)";
      ctx.beginPath();
      ctx.moveTo(px, my(0));
      ctx.lineTo(px, targetPy);
      ctx.stroke();
      ctx.setLineDash([]);

      ctx.beginPath();
      ctx.arc(px, targetPy, 5, 0, Math.PI * 2);
      ctx.fillStyle = "rgba(237, 248, 242, 0.6)";
      ctx.fill();

      // Layer transition flash.
      if (transitionFlash > 0) {
        ctx.beginPath();
        ctx.arc(px, currentPy, 16 + (1 - transitionFlash) * 22, 0, Math.PI * 2);
        ctx.strokeStyle = "rgba(179, 148, 255, " + (transitionFlash * 0.85).toFixed(3) + ")";
        ctx.lineWidth = 3;
        ctx.stroke();
      }

      // Current body marker.
      const bodyColor = layer === 1 ? "#b394ff" : "#6ff2bd";
      ctx.beginPath();
      ctx.arc(px, currentPy, 11, 0, Math.PI * 2);
      ctx.fillStyle = bodyColor;
      ctx.shadowColor = bodyColor;
      ctx.shadowBlur = 22;
      ctx.fill();
      ctx.shadowBlur = 0;
      ctx.beginPath();
      ctx.arc(px - 3, currentPy - 3, 3, 0, Math.PI * 2);
      ctx.fillStyle = "rgba(255,255,255,0.5)";
      ctx.fill();

      // Step-up threshold band.
      ctx.fillStyle = "rgba(237, 248, 242, 0.55)";
      ctx.font = "500 11px JetBrains Mono, monospace";
      ctx.fillText("step_up = 0.50 m · L" + layer, 20, 24);
      ctx.fillText("x = " + x.toFixed(2) + " m · y = " + currentY.toFixed(2) + " m", 20, canvas.height - 18);
    }

    function frame(now) {
      const dt = Math.min(0.05, Math.max(0, (now - last) / 1000));
      last = now;
      step(dt);
      draw();
      requestAnimationFrame(frame);
    }

    updatePlayLabel();
    requestAnimationFrame(frame);
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.initHeightDemo = init;
})();
