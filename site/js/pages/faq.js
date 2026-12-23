(function () {
  const tf = window.TwoFive;
  tf.shell.render();
  tf.i18n.apply();
  const list = document.getElementById("faq-list");
  if (!list) return;
  function render() {
    const t = tf.i18n.t;
    list.textContent = "";
    for (let i = 1; i <= 6; i++) {
      const details = document.createElement("details");
      if (i === 1) details.open = true;
      const summary = document.createElement("summary");
      summary.textContent = t("faq" + i + "Q");
      const p = document.createElement("p");
      p.innerHTML = t("faq" + i + "A");
      details.append(summary, p);
      list.appendChild(details);
    }
  }
  render();
  tf.i18n.onChange(render);
})();
