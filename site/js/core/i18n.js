(function () {
  const dicts = { ru: {}, en: {} };
  let lang = "ru";
  const listeners = [];
  try {
    const saved = localStorage.getItem("2five-lang");
    if (saved === "ru" || saved === "en") lang = saved;
  } catch (_) {}

  function add(byLang) {
    for (const code of ["ru", "en"]) {
      if (!byLang[code]) continue;
      Object.assign(dicts[code], byLang[code]);
    }
  }

  function t(key, params) {
    let text = (dicts[lang] && dicts[lang][key]) || (dicts.ru && dicts.ru[key]) || key;
    if (params) {
      for (const [name, value] of Object.entries(params)) {
        text = text.replaceAll("{" + name + "}", String(value));
      }
    }
    return text;
  }

  function apply(root) {
    const scope = root || document;
    scope.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
    scope.querySelectorAll("[data-i18n-html]").forEach((el) => {
      el.innerHTML = t(el.dataset.i18nHtml);
    });
    scope.querySelectorAll("[data-i18n-title]").forEach((el) => {
      el.setAttribute("title", t(el.dataset.i18nTitle));
    });
    document.documentElement.lang = lang;
    document.querySelectorAll(".lang-btn").forEach((btn) => {
      const active = btn.dataset.lang === lang;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    });
  }

  function setLang(next) {
    if (!dicts[next]) return;
    lang = next;
    try { localStorage.setItem("2five-lang", lang); } catch (_) {}
    apply();
    listeners.forEach((fn) => fn(lang));
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.i18n = {
    add,
    t,
    apply,
    setLang,
    getLang: () => lang,
    onChange: (fn) => listeners.push(fn),
  };
  window.TwoFive.t = t;
})();
