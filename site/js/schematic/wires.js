(function () {
  const NS = "http://www.w3.org/2000/svg";

  function clear(svg) {
    while (svg.firstChild) svg.removeChild(svg.firstChild);
  }

  function resize(svg, board) {
    svg.setAttribute("width", String(board.clientWidth));
    svg.setAttribute("height", String(board.clientHeight));
  }

  function center(el, boardRect) {
    const r = el.getBoundingClientRect();
    return {
      x: r.left + r.width / 2 - boardRect.left,
      y: r.top + r.height / 2 - boardRect.top,
    };
  }

  function connection(svg, boardRect, fromEl, toEl, cls, offset) {
    if (!fromEl || !toEl) return;
    const a = center(fromEl, boardRect);
    const b = center(toEl, boardRect);
    const shift = offset || 0;
    const x1 = a.x + shift;
    const y1 = a.y;
    const x2 = b.x + shift;
    const y2 = b.y;
    const midY = (y1 + y2) / 2;
    const path = document.createElementNS(NS, "path");
    path.setAttribute(
      "d",
      "M " + x1.toFixed(1) + " " + y1.toFixed(1)
        + " C " + x1.toFixed(1) + " " + midY.toFixed(1)
        + ", " + x2.toFixed(1) + " " + midY.toFixed(1)
        + ", " + x2.toFixed(1) + " " + y2.toFixed(1)
    );
    path.setAttribute("class", "wire " + cls);
    svg.appendChild(path);
  }

  window.TwoFive.schematic = window.TwoFive.schematic || {};
  window.TwoFive.schematic.wires = { clear, resize, connection };
})();
