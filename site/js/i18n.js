(function () {
  const dicts = window.TwoFiveDicts || {};
  let lang = "ru";
  const listeners = [];
  try {
    const saved = localStorage.getItem("2five-lang");
    if (saved === "ru" || saved === "en") lang = saved;
  } catch (_) {}

  function t(key, params) {
    let text = (dicts[lang] && dicts[lang][key]) || (dicts.ru && dicts.ru[key]) || key;
    if (params) {
      for (const [name, value] of Object.entries(params)) {
        text = text.replaceAll("{" + name + "}", String(value));
      }
    }
    return text;
  }

  function apply(next) {
    if (!dicts[next]) return;
    lang = next;
    document.documentElement.lang = lang;
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
    document.querySelectorAll("[data-i18n-html]").forEach((el) => {
      el.innerHTML = t(el.dataset.i18nHtml);
    });
    document.querySelectorAll(".lang-btn").forEach((btn) => {
      const active = btn.dataset.lang === lang;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-pressed", active ? "true" : "false");
    });
    try { localStorage.setItem("2five-lang", lang); } catch (_) {}
    listeners.forEach((fn) => fn(lang));
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.t = t;
  window.TwoFive.getLang = () => lang;
  window.TwoFive.setLang = apply;
  window.TwoFive.onLangChange = (fn) => listeners.push(fn);
})();
