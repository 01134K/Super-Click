// Draws the ring, shared by the ring window and the settings preview.
// Slice 0 is centered at the top and the rest follow clockwise, matching
// `ring::slice_at` in the core crate.

// The view box leaves a margin around the disc so the selected slice has
// room to pop out past its edge.
const RING = { size: 320, inner: 54, outer: 146, iconRadius: 101, icon: 28, pop: 9 };

function polar(r, turn) {
  const a = turn * 2 * Math.PI;
  const c = RING.size / 2;
  return [c + r * Math.sin(a), c - r * Math.cos(a)];
}

/** SVG path of the wedge between `from` and `to` turns. */
function wedge(from, to) {
  const { inner, outer } = RING;
  const large = to - from > 0.5 ? 1 : 0;
  const p = (r, turn) => polar(r, turn).map((v) => v.toFixed(2)).join(" ");
  return `M${p(outer, from)}A${outer} ${outer} 0 ${large} 1 ${p(outer, to)}` +
    `L${p(inner, to)}A${inner} ${inner} 0 ${large} 0 ${p(inner, from)}Z`;
}

/** SVG markup of the ring for `items`, with slice `selected` popped out. */
function ringSvg(items, selected) {
  const n = items.length;
  const c = RING.size / 2;
  const parts = [`<circle class="disc" cx="${c}" cy="${c}" r="${RING.outer + 3}"/>`];
  for (let i = 0; i < n; i++) {
    const [x0, y0] = polar(RING.inner, (i - 0.5) / n), [x1, y1] = polar(RING.outer, (i - 0.5) / n);
    parts.push(`<line class="divider" x1="${x0.toFixed(2)}" y1="${y0.toFixed(2)}" x2="${x1.toFixed(2)}" y2="${y1.toFixed(2)}"/>`);
  }
  items.forEach((item, i) => {
    const from = (i - 0.5) / n, to = (i + 0.5) / n;
    const [x, y] = polar(RING.iconRadius, i / n);
    const [px, py] = polar(RING.pop, i / n).map((v) => v - c);
    const s = RING.icon;
    // The selected slice slides outward along its middle and its icon grows.
    parts.push(`<g class="item${i === selected ? " on" : ""}${item.type === "none" ? " empty" : ""}" ` +
      `style="--px:${px.toFixed(2)}px;--py:${py.toFixed(2)}px">` +
      `<path class="slice" d="${wedge(from, to)}"/>` +
      `<g transform="translate(${x.toFixed(2)} ${y.toFixed(2)})"><g class="slice-icon">` +
      `<g transform="translate(${-s / 2} ${-s / 2}) scale(${s / 24})">${ICON_PATHS[describeAction(item).icon]}</g></g></g></g>`);
  });
  parts.push(`<circle class="hub" cx="${c}" cy="${c}" r="${RING.inner - 6}"/>`);
  // Fixed, invisible hit areas, so a slice popping out never moves its target.
  items.forEach((_, i) => parts.push(`<path class="hit" data-index="${i}" d="${wedge((i - 0.5) / n, (i + 0.5) / n)}"/>`));
  return `<svg viewBox="0 0 ${RING.size} ${RING.size}" width="100%" height="100%">${parts.join("")}</svg>`;
}

/** Fills a `.ring` element; the center shows the selected slice's name.
    Only the selection changes while the items stay the same, so the pop-out
    animates instead of being redrawn. */
function drawRing(el, items, selected) {
  const key = JSON.stringify(items) + LANG;
  if (el.dataset.key !== key) {
    el.innerHTML = ringSvg(items, null) + `<div class="label"></div>`;
    el.dataset.key = key;
  }
  el.querySelectorAll(".item").forEach((g, i) => g.classList.toggle("on", i === selected));
  const label = el.querySelector(".label");
  if (selected == null) label.innerHTML = icon("mouse", 22);
  else label.textContent = describeAction(items[selected]).label;
}
