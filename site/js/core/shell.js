(function () {
  const tf = window.TwoFive;

  function render() {
    const header = document.getElementById("site-header");
    if (header) {
      header.className = "site-header";
      header.innerHTML = `
        <div class="header-inner">
          <a class="logo" href="#top">2five</a>
          <span class="header-sub" data-i18n="headerSub"></span>
          <button type="button" class="theme-btn" id="theme-toggle"></button>
          <div class="lang-switch" role="group" aria-label="Language">
            <button type="button" class="lang-btn" data-lang="ru">RU</button>
            <button type="button" class="lang-btn" data-lang="en">EN</button>
          </div>
        </div>`;
    }

    const footer = document.getElementById("site-footer");
    if (footer) {
      footer.className = "site-footer";
      footer.innerHTML = `<span>2five</span><span data-i18n="footerText"></span>`;
    }

    header?.querySelectorAll(".lang-btn").forEach((btn) => {
      btn.addEventListener("click", () => tf.i18n.setLang(btn.dataset.lang));
    });

    const themeBtn = header?.querySelector("#theme-toggle");
    function updateThemeButton() {
      if (!themeBtn) return;
      const dark = tf.theme.isDark();
      themeBtn.textContent = dark ? "☀" : "☾";
      const label = tf.i18n.t(dark ? "themeToLight" : "themeToDark");
      themeBtn.title = label;
      themeBtn.setAttribute("aria-label", label);
    }
    if (themeBtn) themeBtn.addEventListener("click", () => tf.theme.toggle());
    tf.theme.onChange(updateThemeButton);
    tf.i18n.onChange(updateThemeButton);
    updateThemeButton();

    const titleKey = document.body.dataset.titleKey;
    if (titleKey) document.title = tf.i18n.t(titleKey);
    tf.i18n.onChange(() => {
      if (titleKey) document.title = tf.i18n.t(titleKey);
    });
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.shell = { render };
})();
