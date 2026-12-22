(function () {
  const LAYER_COUNT = 4;
  const state = {
    aMember: [true, false, false, false],
    aMask: [true, false, false, false],
    bMember: [false, true, false, false],
    bMask: [false, true, false, false]
  };

  const presets = {
    separate: {
      aMember: [true, false, false, false], aMask: [true, false, false, false],
      bMember: [false, true, false, false], bMask: [false, true, false, false]
    },
    sword: {
      aMember: [true, true, false, false], aMask: [true, true, false, false],
      bMember: [false, true, false, false], bMask: [false, true, false, false]
    },
    blocked: {
      aMember: [true, true, false, false], aMask: [true, false, false, false],
      bMember: [false, true, false, false], bMask: [false, true, false, false]
    }
  };

  let rowsRoot;
  let resultRoot;

  function toggle(object, kind, layer) {
    const memberKey = object === "a" ? "aMember" : "bMember";
    const maskKey = object === "a" ? "aMask" : "bMask";
    const arr = state[kind === "member" ? memberKey : maskKey];
    arr[layer] = !arr[layer];
  }

  function evaluate() {
    const commonMembership = [];
    const allowed = [];
    const blocked = [];
    for (let i = 0; i < LAYER_COUNT; i++) {
      if (state.aMember[i] && state.bMember[i]) {
        commonMembership.push(i);
        if (state.aMask[i] && state.bMask[i]) allowed.push(i);
        else blocked.push(i);
      }
    }
    return { commonMembership, allowed, blocked };
  }

  function makeToggle(object, kind, layer) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "bit-toggle";
    btn.dataset.object = object;
    btn.dataset.kind = kind;
    btn.dataset.layer = String(layer);
    const key = object === "a"
      ? (kind === "member" ? "layerMemberA" : "layerMaskA")
      : (kind === "member" ? "layerMemberB" : "layerMaskB");
    btn.textContent = window.TwoFive.t(key);
    const on = kind === "member"
      ? (object === "a" ? state.aMember[layer] : state.bMember[layer])
      : (object === "a" ? state.aMask[layer] : state.bMask[layer]);
    if (on) btn.classList.add("is-on");
    btn.setAttribute("aria-pressed", on ? "true" : "false");
    return btn;
  }

  function render() {
    if (!rowsRoot) return;
    const t = window.TwoFive.t;
    rowsRoot.textContent = "";
    for (let layer = 0; layer < LAYER_COUNT; layer++) {
      const row = document.createElement("div");
      row.className = "layer-row";
      const title = document.createElement("div");
      title.className = "layer-row-title";
      title.textContent = t("layerRow") + " " + layer;
      const toggles = document.createElement("div");
      toggles.className = "layer-toggles";
      toggles.append(
        makeToggle("a", "member", layer),
        makeToggle("a", "mask", layer),
        makeToggle("b", "member", layer),
        makeToggle("b", "mask", layer)
      );
      row.append(title, toggles);
      rowsRoot.append(row);
    }

    const result = evaluate();
    resultRoot.textContent = "";
    const yes = result.allowed.length > 0;
    resultRoot.className = "layer-result " + (yes ? "is-yes" : "is-no");
    const status = document.createElement("span");
    status.textContent = t(yes ? "layerYes" : "layerNo");
    const details = document.createElement("small");
    const commonText = result.allowed.length
      ? result.allowed.join(", ")
      : t("layerNone");
    const reason = yes
      ? t("layerReasonOk")
      : (result.commonMembership.length === 0
        ? t("layerReasonNoCommon")
        : t("layerReasonMask"));
    details.textContent = t("layerCommon") + " " + commonText + " · " + reason;
    resultRoot.append(status, details);
  }

  function init() {
    rowsRoot = document.getElementById("layer-rows");
    resultRoot = document.getElementById("layer-result");
    if (!rowsRoot || !resultRoot) return;

    rowsRoot.addEventListener("click", (event) => {
      const btn = event.target.closest(".bit-toggle");
      if (!btn) return;
      toggle(btn.dataset.object, btn.dataset.kind, Number(btn.dataset.layer));
      render();
    });

    document.querySelectorAll("[data-layer-preset]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const preset = presets[btn.dataset.layerPreset];
        if (!preset) return;
        Object.assign(state, JSON.parse(JSON.stringify(preset)));
        render();
      });
    });

    window.TwoFive.onLangChange(render);
    render();
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.initLayerDemo = init;
})();
