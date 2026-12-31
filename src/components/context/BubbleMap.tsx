import { useEffect, useRef } from 'react';
import { useSettings } from '@/hooks/useSettings';
import { useWidth } from '@/hooks/useWidth';
import { useText } from '@/i18n';
import { layout, links, type Circle, type Cluster, type Item } from '@/lib/bubbles';

type Props = {
  clusters: (Cluster & { name: string; color: string })[];
  picked: number | null;
  height: number;
  onOpen: (item: Item) => void;
};

/** Geseran yang lebih pendek dari ini tetap dianggap klik. */
const CLICK = 4;
/** Kekuatan pegas dan redamannya saat gelembung kembali ke tempatnya. */
const SPRING = 150;
const DAMPING = 13;
/** Lebar pudarnya di tepi peta saat didekati. */
const EDGE = 44;

type Point = { x: number; y: number };
type Body = Point & {
  vx: number;
  vy: number;
  glow: number;
  lit: number;
  size: number;
  busy: number;
};
type Motion = {
  bodies: Map<string, Body>;
  strengths: number[];
  named: number[];
  view: { zoom: number; x: number; y: number } | null;
  grab: { key: string; from: Point; offset: Point; moved: boolean } | null;
  mouse: Point | null;
};

const clamp = (value: number, least: number, most: number) =>
  Math.min(most, Math.max(least, value));

/** Gelembung yang bisa digeser dan diklik. Berhenti menggambar begitu semuanya diam. */
export function BubbleMap({ clusters, picked, height, onOpen }: Props) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const [box, width] = useWidth<HTMLDivElement>();
  const canvas = useRef<HTMLCanvasElement>(null);
  const motion = useRef<Motion>({
    bodies: new Map(),
    strengths: [],
    named: [],
    view: null,
    grab: null,
    mouse: null,
  });

  useEffect(() => {
    const surface = canvas.current!;
    const context = surface.getContext('2d');
    if (!context || width === 0 || clusters.length === 0) return;
    const ratio = devicePixelRatio * settings.zoom;
    surface.width = width * ratio;
    surface.height = height * ratio;
    const still = settings.reduceMotion || matchMedia('(prefers-reduced-motion: reduce)').matches;
    const now = motion.current;
    const room = { x: 16, y: 14, w: width - 32, h: height - 28 };
    const { halos, homes } = layout(
      clusters.map(({ items }) => items.map((item) => item.total)),
      room.w,
      room.h,
    );
    const bubbles = clusters.flatMap(({ items }, cluster) =>
      items.map((item, index) => ({
        key: `${cluster}/${item.tool}/${item.name}/${item.merged}`,
        cluster,
        item,
        home: homes[cluster]![index]!,
      })),
    );
    const lines = links(bubbles);
    const known = new Set(bubbles.map((one) => one.key));
    for (const key of now.bodies.keys()) if (!known.has(key)) now.bodies.delete(key);
    for (const { key, home } of bubbles) {
      if (!now.bodies.has(key))
        now.bodies.set(key, {
          ...{ x: home.x, y: home.y, vx: 0, vy: 0 },
          ...{ glow: 0, lit: 1, size: 1, busy: 0 },
        });
    }
    const body = (index: number) => now.bodies.get(bubbles[index]!.key)!;
    const isLinked = (a: number, b: number) =>
      a !== b && bubbles[a]!.item.link !== '' && bubbles[a]!.item.link === bubbles[b]!.item.link;

    const middle = { x: room.x + room.w / 2, y: room.y + room.h / 2 };
    const halo = picked !== null && clusters.length > 1 ? halos[picked] : undefined;
    // Alat yang disorot didekati, dan yang lain menyingkir.
    const goal = halo
      ? { zoom: clamp(Math.min(room.w, room.h) / (2 * halo.r), 1, 2.2), x: halo.x, y: halo.y }
      : { zoom: 1, x: room.w / 2, y: room.h / 2 };
    now.view ??= { ...goal };
    const view = now.view;
    const place = (x: number, y: number) => ({
      x: middle.x + (x - view.x) * view.zoom,
      y: middle.y + (y - view.y) * view.zoom,
    });
    const inside = ({ x, y }: Point) => ({
      x: (x - middle.x) / view.zoom + view.x,
      y: (y - middle.y) / view.zoom + view.y,
    });
    const hovered = () => {
      if (now.grab) return bubbles.findIndex((one) => one.key === now.grab!.key);
      if (!now.mouse) return -1;
      const hand = inside(now.mouse);
      return bubbles.findIndex(({ home }, index) => {
        const { x, y, size } = body(index);
        return Math.hypot(x - hand.x, y - hand.y) < Math.max(home.r * size, 5 / view.zoom);
      });
    };

    /** Mengembalikan benar bila masih ada yang bergerak. */
    const advance = (passed: number) => {
      const near = (value: number, target: number, speed: number) => {
        const next = still ? target : target + (value - target) * Math.exp(-passed * speed);
        if (Math.abs(next - target) < 0.002 * Math.max(1, Math.abs(target))) return target;
        moving = true;
        return next;
      };
      let moving = false;
      view.zoom = near(view.zoom, goal.zoom, 7);
      view.x = near(view.x, goal.x, 7);
      view.y = near(view.y, goal.y, 7);
      const under = hovered();
      const held = now.grab && now.mouse ? under : -1;
      const hand = now.mouse && inside(now.mouse);
      clusters.forEach((_, index) => {
        const isPicked = picked === null || picked === index;
        now.strengths[index] = near(now.strengths[index] ?? 1, isPicked ? 1 : 0.28, 10);
        // Kelompok kecil cukup dikenali dari warnanya.
        const isNamed = picked === null ? halos[index]!.r * view.zoom > 52 : picked === index;
        now.named[index] = near(now.named[index] ?? 0, isNamed && under < 0 ? 1 : 0, 14);
      });
      bubbles.forEach(({ cluster, home, item }, index) => {
        const one = body(index);
        // Luasnya mengikuti token sampai langkah yang sedang tampil.
        one.size = near(one.size, Math.sqrt(item.tokens / Math.max(1, item.total)), 12);
        one.busy = near(one.busy, item.busy, 14);
        const isLit = under < 0 || under === index || isLinked(under, index);
        one.glow = near(one.glow, under === index ? 1 : 0, 16);
        one.lit = near(one.lit, isLit ? 1 : 0.3, 14);
        if (index === held) {
          one.x = hand!.x + now.grab!.offset.x;
          one.y = hand!.y + now.grab!.offset.y;
          one.vx = one.vy = 0;
          return;
        }
        // Yang digenggam menarik kelompok dan pasangannya.
        const target = { x: home.x, y: home.y };
        if (held >= 0) {
          const other = bubbles[held]!;
          const part = isLinked(held, index) ? 0.4 : other.cluster === cluster ? 0.14 : 0;
          target.x += (body(held).x - other.home.x) * part;
          target.y += (body(held).y - other.home.y) * part;
        }
        // Langkahnya dipecah supaya pegasnya tetap tenang saat gambarnya tersendat.
        const step = passed / 4;
        const slowed = Math.exp(-DAMPING * step);
        for (let turn = 0; turn < 4; turn++) {
          one.vx = (one.vx + (target.x - one.x) * SPRING * step) * slowed;
          one.vy = (one.vy + (target.y - one.y) * SPRING * step) * slowed;
          one.x += one.vx * step;
          one.y += one.vy * step;
        }
        const isNear =
          Math.hypot(one.x - target.x, one.y - target.y) < 0.1 && Math.hypot(one.vx, one.vy) < 2;
        if (isNear || still) Object.assign(one, target, { vx: 0, vy: 0 });
        else moving = true;
      });
      if (held < 0) return moving;
      // Selama ada yang digeser, semuanya saling mendorong.
      for (let a = 0; a < bubbles.length; a++) {
        for (let b = a + 1; b < bubbles.length; b++) {
          const [one, two] = [body(a), body(b)];
          const [dx, dy] = [two.x - one.x, two.y - one.y];
          const far = Math.max(0.01, Math.hypot(dx, dy));
          const over = bubbles[a]!.home.r + bubbles[b]!.home.r + 2 - far;
          if (over <= 0) continue;
          const share = a === held ? 0 : b === held ? 1 : 0.5;
          one.x -= (dx / far) * over * share;
          one.y -= (dy / far) * over * share;
          two.x += (dx / far) * over * (1 - share);
          two.y += (dy / far) * over * (1 - share);
        }
      }
      return true;
    };

    const draw = () => {
      const style = getComputedStyle(document.documentElement);
      const paint = (name: string) => style.getPropertyValue(name).trim();
      const [ink, muted, raised, line] = ['--ink', '--muted', '--raised', '--line'].map(paint);
      const colors = clusters.map(
        ({ tool }) => (tool && paint(`--tool-${tool}`)) || paint('--edge'),
      );
      const family = getComputedStyle(document.body).fontFamily;
      const font = (weight: number) => (context.font = `${weight} 12px ${family}`);
      const disc = (at: Point, r: number) => {
        context.beginPath();
        context.arc(at.x, at.y, Math.max(0, r), 0, 2 * Math.PI);
      };
      const wash = (alpha: number, color: string) => {
        context.globalAlpha = alpha;
        context.fillStyle = color;
        context.fill();
      };
      const edge = (alpha: number, color: string, wide = 1) => {
        context.globalAlpha = alpha;
        context.strokeStyle = color;
        context.lineWidth = wide;
        context.stroke();
      };
      const fitted = (text: string, room: number) => {
        if (context.measureText(text).width <= room) return text;
        let end = text.length;
        while (end > 0 && context.measureText(`${text.slice(0, end)}…`).width > room) end--;
        return `${text.slice(0, end)}…`;
      };
      const pill = (name: string, tokens: number, color: string, at: Point, shown: number) => {
        if (shown <= 0) return;
        const count = f.compact(tokens);
        font(600);
        const wideCount = context.measureText(count).width;
        font(400);
        const title = fitted(name, width - wideCount - 60);
        const wideTitle = context.measureText(title).width;
        const wide = wideTitle + wideCount + 36;
        const left = clamp(at.x - wide / 2, 8, Math.max(8, width - wide - 8));
        const top = Math.max(2, at.y - 12);
        context.beginPath();
        context.roundRect(left, top, wide, 24, 6);
        wash(shown, raised!);
        edge(shown, line!);
        disc({ x: left + 12, y: top + 12 }, 3);
        wash(shown, color);
        context.textAlign = 'left';
        context.fillStyle = muted!;
        context.fillText(title, left + 20, top + 12.5);
        font(600);
        context.fillStyle = ink!;
        context.fillText(count, left + 26 + wideTitle, top + 12.5);
      };

      context.setTransform(ratio, 0, 0, ratio, 0, 0);
      context.clearRect(0, 0, width, height);
      context.textBaseline = 'middle';
      const under = hovered();
      halos.forEach((one, index) => {
        disc(place(one.x, one.y), one.r * view.zoom);
        wash(0.05 * now.strengths[index]!, colors[index]!);
        edge(0.3 * now.strengths[index]!, colors[index]!);
      });
      for (const [a, b] of lines) {
        const isNear = under === a || under === b || (under >= 0 && isLinked(under, a));
        const seat = (index: number): Circle => ({
          ...body(index),
          r: bubbles[index]!.home.r * body(index).size,
        });
        const [from, to] = [seat(a), seat(b)];
        const far = Math.max(0.01, Math.hypot(to.x - from.x, to.y - from.y));
        const [x, y] = [(to.x - from.x) / far, (to.y - from.y) / far];
        const start = place(from.x + x * from.r, from.y + y * from.r);
        const end = place(to.x - x * to.r, to.y - y * to.r);
        context.beginPath();
        context.moveTo(start.x, start.y);
        context.lineTo(end.x, end.y);
        edge(isNear ? 1 : under >= 0 ? 0.15 : 0.55, isNear ? ink! : muted!, isNear ? 2 : 1.2);
      }
      bubbles.forEach(({ cluster, home, item }, index) => {
        const one = body(index);
        const at = place(one.x, one.y);
        if (home.r * one.size < 0.2) return;
        const r = home.r * one.size * view.zoom + 1.5 * one.glow;
        const lit = one.lit * now.strengths[cluster]!;
        disc(at, r);
        wash(1, raised!);
        wash(Math.min(1, 0.26 + 0.18 * one.glow + 0.5 * one.busy) * lit, colors[cluster]!);
        edge(lit, colors[cluster]!);
        if (r < 24) return;
        context.textAlign = 'center';
        context.fillStyle = ink!;
        font(600);
        context.fillText(fitted(item.title, r * 1.7), at.x, at.y - (r >= 32 ? 8 : 0));
        if (r < 32) return;
        font(400);
        context.fillStyle = muted!;
        context.fillText(f.compact(item.tokens), at.x, at.y + 9);
      });
      if (view.zoom > 1.01) {
        // Gelembung di tepi memudar ke warna dialognya, bukan terpotong.
        context.globalAlpha = 1;
        const shade = (x0: number, y0: number, x1: number, y1: number) => {
          const fade = context.createLinearGradient(x0, y0, x1, y1);
          fade.addColorStop(0, raised!);
          // Warna yang sama tanpa kepekatan. `transparent` akan memudar lewat hitam.
          fade.addColorStop(1, `${raised}00`);
          context.fillStyle = fade;
          context.fillRect(0, 0, width, height);
        };
        shade(0, 0, EDGE, 0);
        shade(width, 0, width - EDGE, 0);
        shade(0, 0, 0, EDGE);
      }
      clusters.forEach(({ name, tokens }, index) => {
        const one = halos[index]!;
        pill(name, tokens, colors[index]!, place(one.x, one.y - one.r), now.named[index]!);
      });
      const one = bubbles[under];
      if (one) {
        const others = new Set(
          bubbles
            .filter((two, index) => two.cluster !== one.cluster && isLinked(under, index))
            .map((two) => clusters[two.cluster]!.name),
        );
        const { title: name, tokens } = one.item;
        const tools = [...others].join(', ');
        const text = tools ? t('bubbles.alsoIn', { name, tools }) : name;
        const { x, y, size } = body(under);
        const at = place(x, y - one.home.r * size);
        pill(text, tokens, colors[one.cluster]!, { x: at.x, y: at.y - 16 }, 1);
      }
      surface.style.cursor = now.grab?.moved ? 'grabbing' : one ? 'pointer' : '';
      context.globalAlpha = 1;
    };

    let frame = 0;
    let before = 0;
    const tick = (time: number) => {
      const moving = advance(clamp((time - before) / 1000, 0, 0.05));
      before = time;
      draw();
      frame = moving ? requestAnimationFrame(tick) : 0;
    };
    const wake = () => {
      if (frame) return;
      before = performance.now();
      frame = requestAnimationFrame(tick);
    };
    wake();

    const at = (event: PointerEvent) => {
      const area = surface.getBoundingClientRect();
      const scale = width / area.width;
      return { x: (event.clientX - area.x) * scale, y: (event.clientY - area.y) * scale };
    };
    const onMove = (event: PointerEvent) => {
      now.mouse = at(event);
      const { grab } = now;
      if (grab)
        grab.moved ||= Math.hypot(now.mouse.x - grab.from.x, now.mouse.y - grab.from.y) >= CLICK;
      wake();
    };
    const onDown = (event: PointerEvent) => {
      if (event.button !== 0) return;
      now.mouse = at(event);
      const index = hovered();
      if (index < 0) return;
      const hand = inside(now.mouse);
      const { x, y } = body(index);
      now.grab = {
        key: bubbles[index]!.key,
        from: now.mouse,
        offset: { x: x - hand.x, y: y - hand.y },
        moved: false,
      };
      surface.setPointerCapture(event.pointerId);
      wake();
    };
    const onUp = () => {
      const { grab } = now;
      now.grab = null;
      wake();
      const item = grab && !grab.moved && bubbles.find((one) => one.key === grab.key)?.item;
      if (item && item.merged === 0) onOpen(item);
    };
    const onLeave = () => {
      if (!now.grab) now.mouse = null;
      wake();
    };
    const onCancel = () => {
      now.grab = null;
      onLeave();
    };
    surface.addEventListener('pointermove', onMove);
    surface.addEventListener('pointerdown', onDown);
    surface.addEventListener('pointerup', onUp);
    surface.addEventListener('pointercancel', onCancel);
    surface.addEventListener('pointerleave', onLeave);
    // Warnanya dibaca dari CSS, jadi pergantian tema perlu digambar ulang.
    const theme = new MutationObserver(wake);
    theme.observe(document.documentElement, { attributeFilter: ['data-theme'] });
    return () => {
      cancelAnimationFrame(frame);
      theme.disconnect();
      surface.removeEventListener('pointermove', onMove);
      surface.removeEventListener('pointerdown', onDown);
      surface.removeEventListener('pointerup', onUp);
      surface.removeEventListener('pointercancel', onCancel);
      surface.removeEventListener('pointerleave', onLeave);
    };
  }, [clusters, picked, width, height, settings.zoom, settings.reduceMotion, onOpen, t, f]);

  return (
    <div ref={box} aria-hidden className="relative overflow-hidden" style={{ height }}>
      <canvas ref={canvas} data-mark className="absolute inset-0 size-full touch-none" />
    </div>
  );
}
