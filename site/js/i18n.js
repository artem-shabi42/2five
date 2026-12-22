(function () {
  const dict = {
    ru: {
      navWorld: "Мир", navArchitecture: "Архитектура", navLayers: "Слои", navCollision: "Коллизии", navHeight: "Высота", navTick: "FixedUpdate", navCommands: "Запуск",
      heroEyebrow: "2.5D collision & physics engine for Bevy",
      heroTitle: "Физика, которая понимает высоту",
      heroLead: "Детерминированный 2.5D-движок: XZ-плоскость, высота по Y, явные слои и непрерывные столкновения. Вся математика реализована в этом workspace, без Rapier, Parry и Avian.",
      heroCtaLayers: "Разобрать слои", heroCtaCollision: "Посмотреть swept-коллизии",
      factFixedTitle: "60 Гц", factFixedText: "фиксированный шаг",
      factUnitsTitle: "1 = 1 м", factUnitsText: "XZ-плоскость, Y — высота",
      factLayersTitle: "32", factLayersText: "слоя в битовой маске",
      factDepsTitle: "0", factDepsText: "внешних physics-движков",
      heroCardUpper: "верхний слой", heroCardGround: "нижний слой",
      worldEyebrow: "Живая модель", worldTitle: "Два уровня, одна XZ-плоскость",
      worldLead: "Слои могут перекрываться в XZ. Столкновение считается только на общем слое, разрешённом обеими масками, и только при перекрытии вертикальных интервалов. Нажмите «Взрыв» и выберите слои — импульс получит только тот слой, который попал в фильтр.",
      isoLayer0: "Слой 0", isoLayer1: "Слой 1", isoLayerBoth: "Слои 0 + 1", isoExplode: "Взрыв", isoReset: "Сброс",
      isoCaption: "Красные тела — слой 0, фиолетовые — слой 1. Взрыв на слое 0 не задевает тела слоя 1, даже когда они стоят в той же XZ-точке. Режим «0 + 1» — тот самый многослойный удар вверх.",
      isoCanvasLayer0: "Слой 0 · земля", isoCanvasLayer1: "Слой 1 · платформа", isoCanvasExplosion: "Взрыв", isoCanvasLayers: "слои",
      archEyebrow: "Архитектура", archTitle: "Шесть маленьких крейтов",
      archLead: "Ядро не зависит от Bevy и тестируется отдельно. Bevy используется только как ECS/runtime в интеграционном крейте и демо.",
      archLoggingTitle: "Логи", archLoggingText: "Макросы debug!, info!, warn!, error!. debug! компилируется в no-op в release.",
      archCollisionTitle: "Чистая геометрия", archCollisionText: "Круги, Rect, OBB, Ray, swept circle vs OBB, скольжение, маски слоёв и spatial hash по слоям.",
      archHeightTitle: "2.5D высота", archHeightText: "HeightField, плоские и наклонные области с приоритетом, ступени, рампы, телепорт, step-up и гравитация.",
      archDynamicsTitle: "Динамика", archDynamicsText: "StaticPrism, DynamicBody, масса и inv_mass, damping, разделение кругов, импульсы и взрывы.",
      archEngineTitle: "Bevy-интеграция", archEngineText: "EnginePlugin, компоненты и очереди сообщений: SpawnBody, SpawnPrism, TeleportBody, TransitionLayer, ApplyImpulse, Explode.",
      archDemoTitle: "Демо и smoke", archDemoText: "Два перекрывающихся слоя, игрок, враги, лестница, взрыв и headless-проверка сценария через --smoke.",
      layersEyebrow: "Слои и маски", layersTitle: "Membership + mask = взаимодействие",
      layersLead: "<code>layers</code> — на каких слоях существует объект. <code>mask</code> — какие слои он готов задевать. Контакт возможен, только если есть общий слой из <code>layers</code>, который разрешён обеими масками.",
      presetSeparate: "Разные слои", presetSword: "Удар мечом вверх", presetBlocked: "Маска запрещает",
      legendMember: "L = membership", legendMask: "M = mask",
      layerRow: "Слой", layerMemberA: "A · L", layerMaskA: "A · M", layerMemberB: "B · L", layerMaskB: "B · M",
      layerYes: "Да — взаимодействие на общем слое разрешено", layerNo: "Нет — взаимодействия не будет",
      layerCommon: "Общие слои:", layerNone: "нет",
      layerReasonNoCommon: "membership не пересекается", layerReasonMask: "общий слой запрещён маской",
      layerReasonOk: "общий слой разрешён обеими масками",
      collisionEyebrow: "Swept collision", collisionTitle: "Без туннелирования и с скольжением",
      collisionLead: "Движок не двигает круг «на шаг и потом проверяет». Он ищет первый момент касания вдоль всего вектора перемещения, ставит тело в точку контакта и убирает нормальную компоненту скорости — тело скользит вдоль стены.",
      sweptSpeed: "Скорость", sweptRestart: "Заново",
      sweptCaption: "Слева — наивный шаг position += velocity * dt: на большой скорости круг перепрыгивает стену. Справа — тот же шаг через swept-проверку: контакт находится до стены, нормальная скорость гасится, остаётся скольжение по касательной.",
      sweptNaive: "Наивный шаг", sweptSwept: "Swept + slide", sweptWall: "Стена", sweptTunneled: "туннелирование", sweptBlocked: "остановлен", sweptSliding: "скользит",
      heightEyebrow: "HeightField", heightTitle: "Лестница, порог шага и переход слоя",
      heightLead: "Высота хранится как площади с приоритетом. Ступени поднимают поверхность на 0.4 м — это меньше <code>step_up = 0.5 м</code>. По достижении верха область переключает активный <code>layer</code>, а высота сглаживается пропорционально: <code>factor = min(1, rate * dt)</code>.",
      heightPosition: "Позиция X", heightPlay: "Автоподъём", heightPause: "Пауза",
      heightReadoutLayer: "Активный слой", heightReadoutTarget: "Цель высоты", heightReadoutCurrent: "Сглаженная высота", heightReadoutState: "Состояние",
      heightCanvasGround: "Слой 0 · 0.0 м", heightCanvasUpper: "Слой 1 · 2.0 м", heightCanvasStairs: "ступени 0.4 м",
      heightStateGrounded: "на поверхности", heightStateClimbing: "сглаживание вверх", heightStateTransition: "переход слоя", heightStateFalling: "падение", heightStateBlocked: "порог шага превышен",
      tickEyebrow: "FixedUpdate", tickTitle: "Детерминированный порядок каждого тика",
      tickLead: "Симуляция идёт в Bevy FixedUpdate с фиксированным dt. Все тела собираются в стабильном порядке по StableId, а команды применяются системами в явной цепочке PhysicsSet.",
      tick1Title: "Commands", tick1Text: "Spawn, teleport, transition, impulse и explosion применяются из очередей сообщений.",
      tick2Title: "Input", tick2Text: "MoveIntent превращается в скорость кинематического тела.",
      tick3Title: "Movement", tick3Text: "Swept circle vs OBB, скольжение и депенетрация статических призм.",
      tick4Title: "Overlap", tick4Text: "Разделение кругов и импульсный отклик в порядке возрастания BodyId.",
      tick5Title: "Height", tick5Text: "Сглаживание высоты, step-up проверка и явный переход между слоями.",
      tick6Title: "Finalize", tick6Text: "Статистика тика, счётчики тел и призм.",
      commandsEyebrow: "Запуск", commandsTitle: "Команды и управление демо",
      commandsLead: "Проект собирается Cargo, dev-команды описаны в Justfile. Для интерактивного демо нужны окно и ввод, а smoke-режим проходит полностью headless и возвращает код 0.",
      commandsJustTitle: "Justfile", commandsControlsTitle: "Управление демо",
      keyMove: "двигать кинематического игрока", keyExplode: "взрыв на текущем слое игрока", keyStrike: "многослойный удар вверх (слои 0 + 1)", keyImpulse: "импульс ближайшему врагу на том же слое", keyReset: "телепорт игрока на слой 0",
      footerNote: "Одна страница, без внешних зависимостей. Перевод переключается на лету."
    },
    en: {
      navWorld: "World", navArchitecture: "Architecture", navLayers: "Layers", navCollision: "Collision", navHeight: "Height", navTick: "FixedUpdate", navCommands: "Run",
      heroEyebrow: "2.5D collision & physics engine for Bevy",
      heroTitle: "Physics that understands height",
      heroLead: "A deterministic 2.5D engine: XZ plane, vertical Y height, explicit layers and continuous collisions. All the math lives in this workspace — no Rapier, Parry or Avian.",
      heroCtaLayers: "Explore layers", heroCtaCollision: "See swept collision",
      factFixedTitle: "60 Hz", factFixedText: "fixed timestep",
      factUnitsTitle: "1 = 1 m", factUnitsText: "XZ plane, Y is height",
      factLayersTitle: "32", factLayersText: "layers in a bit mask",
      factDepsTitle: "0", factDepsText: "external physics engines",
      heroCardUpper: "upper layer", heroCardGround: "ground layer",
      worldEyebrow: "Live model", worldTitle: "Two levels, one XZ plane",
      worldLead: "Layers may overlap in XZ. A contact is computed only on a shared layer allowed by both masks, and only when vertical intervals overlap. Press Explosion and choose the layers — only bodies covered by the filter receive an impulse.",
      isoLayer0: "Layer 0", isoLayer1: "Layer 1", isoLayerBoth: "Layers 0 + 1", isoExplode: "Explosion", isoReset: "Reset",
      isoCaption: "Red bodies live on layer 0, purple ones on layer 1. A layer 0 explosion never touches layer 1 bodies, even at the same XZ point. The 0 + 1 mode is the multi-layer upward strike.",
      isoCanvasLayer0: "Layer 0 · ground", isoCanvasLayer1: "Layer 1 · platform", isoCanvasExplosion: "Explosion", isoCanvasLayers: "layers",
      archEyebrow: "Architecture", archTitle: "Six small crates",
      archLead: "The core does not depend on Bevy and is tested standalone. Bevy is only the ECS/runtime in the integration crate and demo.",
      archLoggingTitle: "Logging", archLoggingText: "debug!, info!, warn!, error! macros. debug! compiles to a no-op in release builds.",
      archCollisionTitle: "Pure geometry", archCollisionText: "Circles, Rect, OBB, Ray, swept circle vs OBB, sliding, layer masks and a layer-partitioned spatial hash.",
      archHeightTitle: "2.5D height", archHeightText: "HeightField, prioritized flat and ramp areas, stairs, teleports, step-up threshold and gravity.",
      archDynamicsTitle: "Dynamics", archDynamicsText: "StaticPrism, DynamicBody, mass and inv_mass, damping, circle separation, impulses and explosions.",
      archEngineTitle: "Bevy integration", archEngineText: "EnginePlugin, components and queued messages: SpawnBody, SpawnPrism, TeleportBody, TransitionLayer, ApplyImpulse, Explode.",
      archDemoTitle: "Demo and smoke", archDemoText: "Two overlapping layers, a player, enemies, stairs, explosions and a headless scenario check via --smoke.",
      layersEyebrow: "Layers & masks", layersTitle: "Membership + mask = interaction",
      layersLead: "<code>layers</code> is the set of layers an object exists on. <code>mask</code> is the set of layers it is willing to hit. A contact is possible only when there is a shared layer from <code>layers</code> allowed by both masks.",
      presetSeparate: "Different layers", presetSword: "Upward sword strike", presetBlocked: "Mask blocks it",
      legendMember: "L = membership", legendMask: "M = mask",
      layerRow: "Layer", layerMemberA: "A · L", layerMaskA: "A · M", layerMemberB: "B · L", layerMaskB: "B · M",
      layerYes: "Yes — interaction on a shared layer is allowed", layerNo: "No — no interaction will happen",
      layerCommon: "Common layers:", layerNone: "none",
      layerReasonNoCommon: "membership does not overlap", layerReasonMask: "the shared layer is blocked by a mask",
      layerReasonOk: "shared layer is allowed by both masks",
      collisionEyebrow: "Swept collision", collisionTitle: "No tunneling, with sliding",
      collisionLead: "The engine does not move the circle first and check afterwards. It finds the first time of impact along the whole displacement, places the body at the contact and removes the normal velocity component so the body slides along the wall.",
      sweptSpeed: "Speed", sweptRestart: "Restart",
      sweptCaption: "Left: naive position += velocity * dt — at high speed the circle jumps over the wall. Right: the same step through a swept test — impact is found before the wall, normal velocity is removed and the circle slides tangentially.",
      sweptNaive: "Naive step", sweptSwept: "Swept + slide", sweptWall: "Wall", sweptTunneled: "tunneled", sweptBlocked: "blocked", sweptSliding: "sliding",
      heightEyebrow: "HeightField", heightTitle: "Stairs, step threshold and layer transition",
      heightLead: "Height is stored as prioritized areas. Each stair step rises 0.4 m — below <code>step_up = 0.5 m</code>. At the top the area switches the active <code>layer</code>, while height smoothing is proportional: <code>factor = min(1, rate * dt)</code>.",
      heightPosition: "Position X", heightPlay: "Auto climb", heightPause: "Pause",
      heightReadoutLayer: "Active layer", heightReadoutTarget: "Target height", heightReadoutCurrent: "Smoothed height", heightReadoutState: "State",
      heightCanvasGround: "Layer 0 · 0.0 m", heightCanvasUpper: "Layer 1 · 2.0 m", heightCanvasStairs: "stairs · 0.4 m",
      heightStateGrounded: "on surface", heightStateClimbing: "smoothing upward", heightStateTransition: "layer transition", heightStateFalling: "falling", heightStateBlocked: "step-up threshold exceeded",
      tickEyebrow: "FixedUpdate", tickTitle: "Deterministic order of every tick",
      tickLead: "Simulation runs in Bevy FixedUpdate with a fixed dt. Bodies are gathered in stable StableId order and commands are applied by systems in an explicit PhysicsSet chain.",
      tick1Title: "Commands", tick1Text: "Spawn, teleport, transition, impulse and explosion are applied from message queues.",
      tick2Title: "Input", tick2Text: "MoveIntent becomes the kinematic body velocity.",
      tick3Title: "Movement", tick3Text: "Swept circle vs OBB, sliding and static prism depenetration.",
      tick4Title: "Overlap", tick4Text: "Circle separation and impulse response in ascending BodyId order.",
      tick5Title: "Height", tick5Text: "Height smoothing, step-up validation and explicit layer transitions.",
      tick6Title: "Finalize", tick6Text: "Tick stats, body and prism counters.",
      commandsEyebrow: "Run", commandsTitle: "Commands and demo controls",
      commandsLead: "The project builds with Cargo and developer commands live in the Justfile. The interactive demo needs a window and input, while smoke mode runs fully headless and exits 0.",
      commandsJustTitle: "Justfile", commandsControlsTitle: "Demo controls",
      keyMove: "move the kinematic player", keyExplode: "explosion on the player's current layer", keyStrike: "multi-layer upward strike (layers 0 + 1)", keyImpulse: "impulse to the nearest same-layer enemy", keyReset: "teleport the player back to layer 0",
      footerNote: "Single page, zero external dependencies. Language switches live."
    }
  };

  let lang = "ru";
  const listeners = [];
  try {
    const saved = localStorage.getItem("2five-lang");
    if (saved === "ru" || saved === "en") lang = saved;
  } catch (_) {}

  function t(key, params) {
    let text = (dict[lang] && dict[lang][key]) || dict.ru[key] || key;
    if (params) {
      for (const [name, value] of Object.entries(params)) {
        text = text.replaceAll("{" + name + "}", String(value));
      }
    }
    return text;
  }

  function apply(next) {
    if (!dict[next]) return;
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
    window.dispatchEvent(new CustomEvent("2five:langchange", { detail: { lang } }));
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.t = t;
  window.TwoFive.getLang = () => lang;
  window.TwoFive.setLang = apply;
  window.TwoFive.onLangChange = (fn) => listeners.push(fn);
})();
