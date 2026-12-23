(function () {
  function initTabs(root) {
    const tabs = (root || document).querySelectorAll(".tabs");
    tabs.forEach((box) => {
      if (box.dataset.tabsReady) return;
      box.dataset.tabsReady = "1";
      const buttons = box.querySelectorAll("[data-tab]");
      const panels = box.querySelectorAll("[data-panel]");
      buttons.forEach((btn) => {
        btn.addEventListener("click", () => {
          const target = btn.dataset.tab;
          buttons.forEach((b) => b.classList.toggle("is-active", b === btn));
          panels.forEach((p) => p.classList.toggle("is-active", p.dataset.panel === target));
        });
      });
    });
  }
  window.TwoFive = window.TwoFive || {};
  window.TwoFive.widgets = window.TwoFive.widgets || {};
  window.TwoFive.widgets.initTabs = initTabs;
})();
