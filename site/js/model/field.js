(function () {
  const DEFAULT_MATERIAL = { friction: 1.0, viscosity: 0.0 };

  function cloneMaterial(m) {
    return { friction: m.friction, viscosity: m.viscosity };
  }

  function firstLayer(bits) {
    for (let i = 0; i < 32; i++) {
      if (bits & (1 << i)) return i;
    }
    return 0;
  }

  function formatLayers(bits) {
    const out = [];
    for (let i = 0; i < 32; i++) {
      if (bits & (1 << i)) out.push(i);
    }
    return "{" + out.join(", ") + "}";
  }

  function layersForInterval(footY, height, layerHeight, layerCount) {
    const minY = footY;
    const maxY = footY + height;
    let bits = 0;
    for (let i = 0; i < layerCount; i++) {
      const bandMin = i * layerHeight;
      const bandMax = i + 1 >= layerCount ? Infinity : (i + 1) * layerHeight;
      if (Math.max(minY, bandMin) < Math.min(maxY, bandMax)) bits |= 1 << i;
    }
    if (bits === 0) {
      const idx = Math.max(0, Math.min(layerCount - 1, Math.floor(Math.max(0, footY) / layerHeight)));
      bits = 1 << idx;
    }
    return bits;
  }

  function buildAreas() {
    const areas = [];
    for (let i = 0; i < 5; i++) {
      const xMin = -2 + i * 0.8;
      areas.push({
        id: "stairs" + i,
        layer: 0,
        xMin,
        xMax: xMin + 0.8,
        height: (i + 1) * 0.4,
        priority: 10,
        role: "collision",
        material: cloneMaterial(DEFAULT_MATERIAL),
        label: "stairs " + ((i + 1) * 0.4).toFixed(1),
      });
    }
    areas.push({
      id: "platform", layer: 1, xMin: 2, xMax: 7, height: 2.0, priority: 1,
      role: "collision", material: cloneMaterial(DEFAULT_MATERIAL), label: "platform 2.0",
    });
    areas.push({
      id: "bump", layer: 0, xMin: -5.0, xMax: -4.0, height: 0.3, priority: 5,
      role: "visual", material: cloneMaterial(DEFAULT_MATERIAL), label: "visual bump 0.3",
    });
    areas.push({
      id: "ice", layer: 0, xMin: -7.5, xMax: -6.2, height: 0.0, priority: 2,
      role: "collision", material: { friction: 0.05, viscosity: 0.0 }, label: "ice",
    });
    areas.push({
      id: "bush", layer: 0, xMin: -3.5, xMax: -2.5, height: 0.0, priority: 2,
      role: "collision", material: { friction: 0.8, viscosity: 6.0 }, label: "bush",
    });
    return areas;
  }

  function sampleLayer(world, layer, x, includeVisual) {
    let best = null;
    for (const area of world.areas) {
      if (area.layer !== layer) continue;
      if (!includeVisual && area.role === "visual") continue;
      if (x < area.xMin || x > area.xMax) continue;
      if (!best || area.priority > best.priority) best = area;
    }
    if (!best) {
      return {
        layer,
        height: world.layerBases[layer] || 0,
        priority: 0,
        areaId: null,
        role: "base",
        material: cloneMaterial(DEFAULT_MATERIAL),
      };
    }
    return {
      layer,
      height: best.height,
      priority: best.priority,
      areaId: best.id,
      role: best.role,
      material: cloneMaterial(best.material),
    };
  }

  function supportBelow(world, maskBits, x, originY, maxDistance) {
    let best = null;
    for (let layer = 0; layer < world.settings.layerCount; layer++) {
      if (!(maskBits & (1 << layer))) continue;
      const sample = sampleLayer(world, layer, x, false);
      const distance = originY - sample.height;
      if (distance < -1e-4 || distance > maxDistance + 1e-4) continue;
      const better = !best
        || sample.height > best.height + 1e-5
        || (Math.abs(sample.height - best.height) <= 1e-5 && layer < best.layer);
      if (better) best = Object.assign({}, sample, { distance });
    }
    return best;
  }

  function visualHeightAt(world, layer, x) {
    return sampleLayer(world, layer, x, true).height;
  }

  function collisionHeightAt(world, layer, x) {
    return sampleLayer(world, layer, x, false).height;
  }

  function makeField(world) {
    return {
      sampleLayer: (layer, x, includeVisual) => sampleLayer(world, layer, x, includeVisual),
      supportBelow: (maskBits, x, originY, maxDistance) =>
        supportBelow(world, maskBits, x, originY, maxDistance),
      visualHeightAt: (layer, x) => visualHeightAt(world, layer, x),
      collisionHeightAt: (layer, x) => collisionHeightAt(world, layer, x),
      layersForInterval: (footY, height) =>
        layersForInterval(footY, height, world.settings.layerHeight, world.settings.layerCount),
    };
  }

  window.TwoFive = window.TwoFive || {};
  window.TwoFive.model = window.TwoFive.model || {};
  window.TwoFive.model.field = {
    defaultMaterial: DEFAULT_MATERIAL,
    cloneMaterial,
    firstLayer,
    formatLayers,
    layersForInterval,
    buildAreas,
    sampleLayer,
    supportBelow,
    visualHeightAt,
    collisionHeightAt,
    makeField,
  };
})();
