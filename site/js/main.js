(function () {
  const tf = window.TwoFive;
  if (!tf) return;

  document.querySelectorAll(".lang-btn").forEach((btn) => {
    btn.addEventListener("click", () => tf.setLang(btn.dataset.lang));
  });

  if (tf.initLayerDemo) tf.initLayerDemo();
  if (tf.initIsoDemo) tf.initIsoDemo();
  if (tf.initSweptDemo) tf.initSweptDemo();
  if (tf.initHeightDemo) tf.initHeightDemo();

  tf.setLang(tf.getLang());
})();
