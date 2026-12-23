(function () {
  function init() {
    const canvas = document.getElementById("band-canvas");
    if (!canvas) return;
    const tf = window.TwoFive;
    const footInput = document.getElementById("band-foot");
    const heightInput = document.getElementById("band-height");
    const footOut = document.getElementById("band-foot-out");
    const heightOut = document.getElementById("band-height-out");
    const intervalOut = document.getElementById("band-interval");
    const maskOut = document.getElementById("band-mask");
    const explain = document.getElementById("band-explain");
    const ctx = canvas.getContext("2d");
    const LEFT = 64;
    const RIGHT = 876;
    const Y_MAX = 4.0;
    const BAND_Y0 = 46;
    const BAND_Y1 = 118;

    function palette() {
      const dark = tf.theme && tf.theme.isDark();
      return dark
        ? {
            bg: "#121a15", band0: "#17261d", band1: "#1e1c2d", boundary: "#7f70b5",
            l0: "#8fb49f", l1: "#b2a4e0", intervalFill: "rgba(227,122,85,0.28)",
            intervalStroke: "#e37a55", intervalText: "#ffb89e", tick: "#8fa398",
          }
        : {
            bg: "#fbf9f3", band0: "#e7f0e1", band1: "#ece7f8", boundary: "#9b8bc7",
            l0: "#4b6656", l1: "#655596", intervalFill: "rgba(199,83,44,0.28)",
            intervalStroke: "#c7532c", intervalText: "#8d3218", tick: "#4d5751",
          };
    }

    function mapY(y) {
      return LEFT + (Math.max(0, Math.min(Y_MAX, y)) / Y_MAX) * (RIGHT - LEFT);
    }

    function compute() {
      const foot = Number(footInput.value);
      const height = Number(heightInput.value);
      const bits = tf.model.field.layersForInterval(foot, height, 2.0, 2);
      return { foot, height, bits };
    }

    function draw() {
      const p = palette();
      const { foot, height, bits } = compute();
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.fillStyle = p.bg;
      ctx.fillRect(0, 0, canvas.width, canvas.height);

      ctx.fillStyle = p.band0;
      ctx.fillRect(mapY(0), BAND_Y0, mapY(2) - mapY(0), BAND_Y1 - BAND_Y0);
      ctx.fillStyle = p.band1;
      ctx.fillRect(mapY(2), BAND_Y0, mapY(Y_MAX) - mapY(2), BAND_Y1 - BAND_Y0);

      ctx.strokeStyle = p.boundary;
      ctx.lineWidth = 2;
      ctx.setLineDash([6, 5]);
      ctx.beginPath();
      ctx.moveTo(mapY(2), BAND_Y0 - 12);
      ctx.lineTo(mapY(2), BAND_Y1 + 12);
      ctx.stroke();
      ctx.setLineDash([]);

      ctx.font = "12px ui-monospace, monospace";
      ctx.fillStyle = p.l0;
      ctx.fillText("layer 0 · [0, 2)", mapY(0) + 8, BAND_Y0 - 10);
      ctx.fillStyle = p.l1;
      ctx.fillText("layer 1 · [2, ∞)", mapY(2) + 8, BAND_Y0 - 10);

      const x0 = mapY(foot);
      const x1 = mapY(foot + height);
      ctx.fillStyle = p.intervalFill;
      ctx.strokeStyle = p.intervalStroke;
      ctx.lineWidth = 2;
      ctx.fillRect(x0, 76, x1 - x0, 26);
      ctx.strokeRect(x0, 76, x1 - x0, 26);
      ctx.fillStyle = p.intervalText;
      ctx.font = "bold 12px ui-monospace, monospace";
      ctx.fillText("[" + foot.toFixed(2) + ", " + (foot + height).toFixed(2) + "]", x0 + 6, 94);

      ctx.font = "11px ui-monospace, monospace";
      ctx.fillStyle = p.tick;
      for (let v = 0; v <= Y_MAX; v += 1) {
        const x = mapY(v);
        ctx.fillRect(x, BAND_Y1, 1, 8);
        ctx.fillText(String(v), x - 3, BAND_Y1 + 24);
      }
      return { foot, height, bits };
    }

    function update() {
      const t = tf.i18n.t;
      const state = draw();
      footOut.textContent = state.foot.toFixed(2);
      heightOut.textContent = state.height.toFixed(2);
      intervalOut.textContent = "[" + state.foot.toFixed(2) + ", " + (state.foot + state.height).toFixed(2) + "]";
      maskOut.textContent = tf.model.field.formatLayers(state.bits);
      explain.textContent = t("bandExplain", {
        min: state.foot.toFixed(2),
        max: (state.foot + state.height).toFixed(2),
        mask: tf.model.field.formatLayers(state.bits),
      });
    }

    footInput.addEventListener("input", update);
    heightInput.addEventListener("input", update);
    tf.i18n.onChange(update);
    if (tf.theme) tf.theme.onChange(update);
    update();
  }

  window.TwoFive.widgets = window.TwoFive.widgets || {};
  window.TwoFive.widgets.layerBands = { init };
})();
