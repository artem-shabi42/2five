window.TwoFive.i18n.add({
  ru: {
    compStableIdText: "Детерминированный id сущности для стабильного порядка обхода и сортировки. Не меняется во время симуляции.",
    compPhysicsBodyText: "Состояние физического тела: позиция XZ, скорость, foot_y, вертикальная скорость, радиус, высота, масса, kinematic, grounded, слой и маски.",
    compGravityText: "Компонент-маркер без полей. Он ничего не делает сам по себе, но именно его наличие в Query выбирает сущность системой Gravity. Убрал Gravity — сущность стала летающей.",
    compSurfaceStateText: "Выход системы Support: collision_y, visual_y, layer, layers, grounded, material. Его читает игровая система, которая ставит модель в visual_y.",
    compStaticCollisionText: "Статическая призма: XZ footprint (rect/OBB), вертикальный интервал [min_y, max_y] и LayerFilter. Используется как препятствие в Movement и Finalize.",
  },
  en: {
    compStableIdText: "Deterministic entity id for stable iteration and sorting. It does not change during simulation.",
    compPhysicsBodyText: "Physics body state: XZ position, velocity, foot_y, vertical velocity, radius, height, mass, kinematic, grounded, layer and masks.",
    compGravityText: "Marker component with no fields. It does nothing by itself, but its presence in a Query makes the Gravity system select this entity. Remove Gravity and the entity becomes a flying object.",
    compSurfaceStateText: "Output of the Support system: collision_y, visual_y, layer, layers, grounded, material. The game system reads visual_y and places the model.",
    compStaticCollisionText: "Static prism: XZ footprint (rect/OBB), vertical interval [min_y, max_y] and LayerFilter. Used as an obstacle in Movement and Finalize.",
  },
});
