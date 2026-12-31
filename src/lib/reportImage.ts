import logo from '@/assets/icon.svg';
import type { Bar } from './overview';
import { toolName } from './tools';

const [WIDTH, HEIGHT, SCALE] = [1200, 372, 2];
/** Alat terbesar yang dijelaskan warnanya. */
const LEGEND = 4;
const FONT = "'Hanken Grotesk Variable', sans-serif";
const [INK, MUTED, LINE, TRACK, ACCENT] = ['#171717', '#5c5c59', '#e2e2e0', '#f3f3f2', '#1f6fe0'];

/** Warna alat di tema terang, sama dengan `styles.css`. */
const TOOLS: Record<string, string> = {
  claude: '#d9591c',
  codex: '#191919',
  opencode: '#008f83',
  copilot: '#6a4ce2',
  gemini: '#1f6fe0',
  qwen: '#c2337f',
  kilo: '#8a7000',
  hermes: '#a05a2c',
  pi: '#5f6b7a',
};

export type Ranked = { name: string; tokens: string; share: number };

export type ReportImage = {
  title: string;
  dates: string;
  tokens: string;
  change: string;
  facts: [string, string][];
  days: { bar: Bar; name: string; tokens: string }[];
  /** Urut seperti `Bar.tokens`. */
  tools: string[];
  rankings: { title: string; items: Ranked[] }[];
};

async function loadLogo() {
  const image = new Image();
  image.src = logo;
  await image.decode();
  return image;
}

/** Laporan sebagai PNG base64. Selalu bertema terang, sepadan dengan `overview/report.rs`. */
export async function drawReport(report: ReportImage): Promise<string> {
  const [image] = await Promise.all([loadLogo(), document.fonts.load(`600 28px ${FONT}`)]);
  const canvas = document.createElement('canvas');
  canvas.width = WIDTH * SCALE;
  canvas.height = HEIGHT * SCALE;
  const context = canvas.getContext('2d')!;
  context.scale(SCALE, SCALE);
  context.textBaseline = 'middle';

  type Style = { size?: number; weight?: number; color?: string; align?: CanvasTextAlign };
  const text = (value: string, x: number, y: number, style: Style = {}, room?: number) => {
    const { size = 14, weight = 400, color = INK, align = 'left' } = style;
    context.font = `${weight} ${size}px ${FONT}`;
    context.fillStyle = color;
    context.textAlign = align;
    let shown = value;
    while (room && shown.length > 1 && context.measureText(shown).width > room)
      shown = `${shown.replace(/…$/, '').slice(0, -1)}…`;
    context.fillText(shown, x, y);
  };
  const box = (x: number, y: number, w: number, h: number, radius: number, color: string) => {
    context.fillStyle = color;
    context.beginPath();
    context.roundRect(x, y, w, h, radius);
    context.fill();
  };

  box(0, 0, WIDTH, HEIGHT, 0, '#ffffff');
  context.drawImage(image, 40, 36, 28, 28);
  text(report.title, 80, 50, { size: 28, weight: 600 });
  text(report.dates, WIDTH - 40, 50, { color: MUTED, align: 'right' });
  let right = WIDTH - 40 - context.measureText(report.dates).width - 28;
  for (const tool of report.tools.slice(0, LEGEND).toReversed()) {
    text(toolName(tool), right, 50, { color: MUTED, align: 'right' });
    const size = context.measureText(toolName(tool)).width;
    box(right - size - 14, 46, 8, 8, 4, TOOLS[tool] ?? '#8a8a86');
    right -= size + 34;
  }

  const top = 104;
  const bottom = HEIGHT - 36;
  const wide = (WIDTH - 80 - 3 * 32) / 4;
  const column = (index: number) => 40 + index * (wide + 32);

  text(report.tokens, column(0), top + 12, { size: 28, weight: 600 });
  text(report.change, column(0), top + 43, { size: 12, color: MUTED }, wide);
  report.facts.forEach(([name, value], index) => {
    const y = top + 76 + index * 32;
    box(column(0), y, wide, 1, 0, LINE);
    text(name, column(0), y + 17, { color: MUTED });
    text(value, column(0) + wide, y + 17, { weight: 500, align: 'right' });
  });

  const base = bottom - 26;
  const high = base - top - 18;
  const step = wide / report.days.length;
  const sum = (bar: Bar) => bar.tokens.reduce((all, tokens) => all + tokens, 0);
  const most = Math.max(1, ...report.days.map((day) => sum(day.bar)));
  report.days.forEach(({ bar, name, tokens }, index) => {
    const middle = column(1) + (index + 0.5) * step;
    let y = base;
    bar.tokens.forEach((part, order) => {
      if (part <= 0) return;
      const size = (part / most) * high;
      y -= size;
      const shown = Math.max(0.75, size - 1);
      const radius = Math.min(2.5, shown / 2);
      box(
        middle - step * 0.37,
        y,
        step * 0.74,
        shown,
        radius,
        TOOLS[report.tools[order]!] ?? '#8a8a86',
      );
    });
    const small = { size: 12, color: MUTED, align: 'center' } as const;
    if (sum(bar) > 0) text(tokens, middle, y - 11, small);
    text(name, middle, base + 17, small);
  });
  box(column(1), base, wide, 1, 0, LINE);

  report.rankings.forEach(({ title, items }, order) => {
    const x = column(2 + order);
    text(title, x, top + 7, { weight: 500 });
    items.forEach(({ name, tokens, share }, index) => {
      const y = top + 26 + index * 36;
      text(name, x, y + 11, {}, wide - 60);
      text(tokens, x + wide, y + 11, { color: MUTED, align: 'right' });
      box(x, y + 24, wide, 4, 2, TRACK);
      box(x, y + 24, Math.max(4, share * wide), 4, 2, ACCENT);
    });
  });
  return canvas.toDataURL('image/png').split(',')[1]!;
}
