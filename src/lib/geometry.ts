// Angles are radians, 0 = 12 o'clock, positive = clockwise (same as the knob protocol).

export function polar(cx: number, cy: number, r: number, angle: number): [number, number] {
  return [cx + r * Math.sin(angle), cy - r * Math.cos(angle)];
}

export function arcPath(cx: number, cy: number, r: number, from: number, to: number): string {
  if (to - from >= 2 * Math.PI - 1e-6) {
    // full circle: two half arcs
    const [x1, y1] = polar(cx, cy, r, from);
    const [x2, y2] = polar(cx, cy, r, from + Math.PI);
    return `M ${x1} ${y1} A ${r} ${r} 0 1 1 ${x2} ${y2} A ${r} ${r} 0 1 1 ${x1} ${y1}`;
  }
  const [x1, y1] = polar(cx, cy, r, from);
  const [x2, y2] = polar(cx, cy, r, to);
  const large = to - from > Math.PI ? 1 : 0;
  return `M ${x1} ${y1} A ${r} ${r} 0 ${large} 1 ${x2} ${y2}`;
}

/** Display gauges use the same 270° sweep as the knob's range profiles. */
export const GAUGE_START = (-3 * Math.PI) / 4;
export const GAUGE_END = (3 * Math.PI) / 4;
