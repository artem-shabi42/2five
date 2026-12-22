(function () {
  const tf = window.TwoFive;
  if (!tf) return;

  document.querySelectorAll(".lang-btn").forEach((btn) => {
    btn.addEventListener("click", () => tf.setLang(btn.dataset.lang));
  });

  if (tf.initLayersDemo) tf.initLayersDemo();
  if (tf.initHeightDemo) tf.initHeightDemo();
  tf.setLang(tf.getLang());
})();
