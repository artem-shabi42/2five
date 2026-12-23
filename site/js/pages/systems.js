(function () {
  const tf = window.TwoFive;
  tf.shell.render();
  tf.i18n.apply();
  const body = document.getElementById("systems-table-body");
  if (!body) return;
  const t = tf.i18n.t;
  function esc(text) {
    return String(text).replace(/[&<>]/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" }[ch]));
  }
  function renderRows() {
    body.textContent = "";
    for (let i = 0; i < 8; i++) {
      const tr = document.createElement("tr");
      tr.innerHTML = `
        <td><strong>${esc(t("sys" + i + "Title"))}</strong></td>
        <td><code>${esc(t("sys" + i + "Reads"))}</code></td>
        <td><code>${esc(t("sys" + i + "Writes"))}</code></td>
        <td>${esc(t("sys" + i + "Text"))}</td>`;
      body.appendChild(tr);
    }
  }
  renderRows();
  tf.i18n.onChange(renderRows);
})();
