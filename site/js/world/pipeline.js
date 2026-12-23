(function () {
  const tf = window.TwoFive;
  const model = tf.model;

  function esc(text) {
    return String(text).replace(/[&<>]/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" }[ch]));
  }

  function init(container, detail) {
    let selected = 0;
    let lastSystem = -1;

    function renderDetail() {
      const t = tf.i18n.t;
      const i = selected;
      detail.innerHTML = `
        <div class="detail-head">
          <strong>${esc(t("sys" + i + "Title"))}</strong>
          <span class="tag tag-muted">${esc(t("systemDetailTitle"))}</span>
        </div>
        <p>${esc(t("sys" + i + "Text"))}</p>
        <div class="detail-row"><span class="tag tag-read">${esc(t("tableReads"))}</span><span>${esc(t("sys" + i + "Reads"))}</span></div>
        <div class="detail-row"><span class="tag tag-write">${esc(t("tableWrites"))}</span><span>${esc(t("sys" + i + "Writes"))}</span></div>`;
    }

    function render() {
      container.textContent = "";
      const t = tf.i18n.t;
      for (let i = 0; i < model.SYSTEM_COUNT; i++) {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "sys-step";
        btn.dataset.system = String(i);
        const num = document.createElement("span");
        num.className = "sys-num";
        num.textContent = String(i + 1);
        const name = document.createElement("span");
        name.textContent = t("sys" + i + "Title");
        btn.append(num, name);
        if (i === selected) btn.classList.add("is-inspected");
        if (i === lastSystem) btn.classList.add("is-last");
        btn.addEventListener("click", () => {
          selected = i;
          render();
          renderDetail();
        });
        container.appendChild(btn);
      }
    }

    function setState(world) {
      lastSystem = typeof world.lastSystem === "number" ? world.lastSystem : -1;
      const next = world.systemCursor;
      container.querySelectorAll(".sys-step").forEach((btn, i) => {
        btn.classList.toggle("is-next", i === next);
        btn.classList.toggle("is-last", i === lastSystem);
        btn.classList.toggle("is-inspected", i === selected);
      });
    }

    function inspect(index) {
      selected = index;
      render();
      renderDetail();
    }

    function rebuild() {
      render();
      renderDetail();
    }

    return {
      rebuild,
      setState,
      inspect,
      renderDetail,
      getSelected: () => selected,
    };
  }

  window.TwoFive.world = window.TwoFive.world || {};
  window.TwoFive.world.pipeline = { init };
})();
