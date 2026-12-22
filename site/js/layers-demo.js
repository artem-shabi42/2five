(function () {
  const COUNT = 4;
  const state = {
    aL: [true, false, false, false],
    aM: [true, false, false, false],
    bL: [false, true, false, false],
    bM: [false, true, false, false]
  };
  const presets = {
    separate: {
      aL: [true, false, false, false], aM: [true, false, false, false],
      bL: [false, true, false, false], bM: [false, true, false, false]
    },
    sword: {
      aL: [true, true, false, false], aM: [true, true, false, false],
      bL: [false, true, false, false], bM: [false, true, false, false]
    },
    blocked: {
      aL: [true, true, false, false], aM: [true, false, false, false],
      bL: [false, true, false, false], bM: [false, true, false, false]
    }
  };

  let rows;
  let result;

  function makeButton(object, kind, index) {
    const t = window.TwoFive.t;
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "bit-btn";
    btn.dataset.object = object;
    btn.dataset.kind = kind;
    btn.dataset.index = String(index);
    const key = kind === "L"
      ? (object === "a" ? "aL" : "bL")
      : (object === "a" ? "aM" : "bM");
    btn.textContent = t(key);
    const on = object === "a"
      ? (kind === "L" ? state.aL[index] : state.aM[index])
      : (kind === "L" ? state.bL[index] : state.bM[index]);
    if (on) btn.classList.add("is-on");
    btn.setAttribute("aria-pressed", on ? "true" : "false");
    return btn;
  }

  function render() {
    if (!rows || !result) return;
    const t = window.TwoFive.t;
    rows.textContent = "";
    for (let i = 0; i < COUNT; i++) {
      const row = document.createElement("div");
      row.className = "layer-row";
      const name = document.createElement("span");
      name.className = "layer-name";
      name.textContent = t("layerRow") + " " + i;
      const group = document.createElement("div");
      group.className = "toggle-group";
      group.append(
        makeButton("a", "L", i),
        makeButton("a", "M", i),
        makeButton("b", "L", i),
        makeButton("b", "M", i)
      );
      row.append(name, group);
      rows.append(row);
    }

    const commonMembership = [];
    const allowed = [];
    for (let i = 0; i < COUNT; i++) {
      if (state.aL[i] && state.bL[i]) {
        commonMembership.push(i);
        if (state.aM[i] && state.bM[i]) allowed.push(i);
      }
    }
    const yes = allowed.length > 0;
    result.className = "result-line " + (yes ? "yes" : "no");
    const main = document.createElement("strong");
    main.textContent = t(yes ? "resultYes" : "resultNo");
    const small = document.createElement("small");
    const common = allowed.length ? allowed.join(", ") : t("none");
    const reason = yes
      ? t("reasonOk")
      : (commonMembership.length === 0 ? t("reasonNoCommon") : t("reasonMask"));
    small.textContent = t("commonLayers") + " " + common + " · " + reason;
    result.textContent = "";
    result.append(main, small);
  }

  function init() {
    rows = document.getElementById("layer-rows");
    result = document.getElementById("layer-result");
    if (!rows || !result) return;

    rows.addEventListener("click", (event) => {
      const btn = event.target.closest(".bit-btn");
      if (!btn) return;
      const object = btn.dataset.object;
      const kind = btn.dataset.kind;
      const index = Number(btn.dataset.index);
      const key = object === "a"
        ? (kind === "L" ? "aL" : "aM")
        : (kind === "L" ? "bL" : "bM");
      state[key][index] = !state[key][index];
      render();
    });

    document.querySelectorAll("[data-preset]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const preset = presets[btn.dataset.preset];
        if (!preset) return;
        const copy = JSON.parse(JSON.stringify(preset));
        Object.keys(state).forEach((key) => { state[key] = copy[key].slice(); });
        render();
      });
    });

    window.TwoFive.onLangChange(render);
    render();
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.initLayersDemo = init;
})();
