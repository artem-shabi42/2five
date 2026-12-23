(function () {
  let theme = "light";
  try {
    const params = new URLSearchParams(window.location.search);
    const query = params.get("theme");
    const saved = localStorage.getItem("2five-theme");
    if (query === "dark" || query === "light") theme = query;
    else if (saved === "dark" || saved === "light") theme = saved;
    else if (window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches) theme = "dark";
  } catch (_) {}
  const listeners = [];

  function apply() {
    document.documentElement.dataset.theme = theme;
    listeners.forEach((fn) => fn(theme));
  }

  function set(next) {
    theme = next === "dark" ? "dark" : "light";
    try { localStorage.setItem("2five-theme", theme); } catch (_) {}
    apply();
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.theme = {
    get: () => theme,
    isDark: () => theme === "dark",
    set,
    toggle: () => set(theme === "dark" ? "light" : "dark"),
    onChange: (fn) => listeners.push(fn),
  };
  apply();
})();
