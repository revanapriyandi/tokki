/** Skala sumbu dengan angka bulat, misalnya 0, 2, 4, 6. */
export function ticks(max: number, count = 4) {
  if (max <= 0) return [0, 1];
  const rough = max / count;
  const power = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 2.5, 5, 10].find((size) => size * power >= rough)! * power;
  return Array.from({ length: Math.ceil(max / step) + 1 }, (_, index) => index * step);
}
