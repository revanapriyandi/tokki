import { useEffect, useMemo, useRef } from 'react';
import { useSettings } from '@/hooks/useSettings';
import { useWidth } from '@/hooks/useWidth';
import { useText } from '@/i18n';
import { folderName } from '@/lib/format';
import { apart, dots, GRID, LATITUDE, nearestTurn, project, type Dot } from '@/lib/globe';
import type { Project, Slice } from '@/lib/overview';

type Props = {
  slices: (Slice & { name: string; color: string })[];
  picked: number | null;
  height: number;
  onOpen: (project: Project) => void;
};

/** Jarak kursor terjauh ke titik yang ditunjuknya. */
const REACH = 12;
/** Geseran yang lebih pendek dari ini tetap dianggap klik. */
const CLICK = 4;

const PILL =
  'pointer-events-none absolute top-0 left-0 flex h-6 items-center gap-1.5 rounded-md border bg-raised px-2 text-xs whitespace-nowrap opacity-0';

/** Yang sedang tampil, mendekati tujuannya sedikit demi sedikit. */
type Motion = {
  turn: number | null;
  strengths: number[];
  /** Putaran pilihan pengguna. Kosong berarti bolanya mengikuti sorotan. */
  held: number | null;
  grab: { x: number; turn: number } | null;
  mouse: { x: number; y: number } | null;
};

/** Bola titik yang berputar ke alat yang disorot. Berhenti menggambar begitu putarannya selesai. */
export function Globe({ slices, picked, height, onOpen }: Props) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const [box, width] = useWidth<HTMLDivElement>();
  const canvas = useRef<HTMLCanvasElement>(null);
  const labels = useRef<(HTMLSpanElement | null)[]>([]);
  const motion = useRef<Motion>({
    turn: null,
    strengths: [],
    held: null,
    grab: null,
    mouse: null,
  });
  const tip = useRef<HTMLSpanElement>(null);
  const points = useMemo(
    () => dots(slices.map((slice) => slice.projects.map((project) => project.tokens))),
    [slices],
  );

  useEffect(() => {
    const context = canvas.current?.getContext('2d');
    if (!context || width === 0) return;
    const ratio = devicePixelRatio * settings.zoom;
    canvas.current!.width = width * ratio;
    canvas.current!.height = height * ratio;

    const radius = Math.min(width * 0.48, height * 0.86);
    const [cx, cy] = [width / 2, 16 + radius];
    const step = apart(slices.length);
    // Tanpa sorotan, dua alat terbesar terlihat bersama.
    const rest = slices.length > 1 ? step / 2 : 0;
    const still = settings.reduceMotion || matchMedia('(prefers-reduced-motion: reduce)').matches;
    const now = motion.current;
    now.turn ??= rest - 0.9;
    let pointed: Dot | null = null;
    const goals = slices.map((_, index) => (picked === null || picked === index ? 1 : 0.28));

    const draw = () => {
      const style = getComputedStyle(document.documentElement);
      const paint = (name: string) => style.getPropertyValue(name).trim();
      const colors = slices.map((slice) => paint(`--tool-${slice.tool}`) || paint('--edge'));
      const place = (latitude: number, longitude: number) => {
        const { x, y, z } = project(latitude, longitude - now.turn!);
        return { x: cx + x * radius, y: cy - y * radius, z };
      };
      const disc = (x: number, y: number, size: number) => {
        context.beginPath();
        context.arc(x, y, size, 0, 2 * Math.PI);
      };
      context.setTransform(ratio, 0, 0, ratio, 0, 0);
      context.clearRect(0, 0, width, height);
      disc(cx, cy, radius);
      context.globalAlpha = 0.5;
      context.fillStyle = paint('--sunken');
      context.fill();
      context.globalAlpha = 1;
      context.strokeStyle = paint('--line');
      context.stroke();

      context.fillStyle = paint('--edge');
      for (const { latitude, longitude } of GRID) {
        const { x, y, z } = place(latitude, longitude);
        if (z <= 0) continue;
        context.globalAlpha = 0.8 * z;
        context.fillRect(x - 0.5, y - 0.5, 1, 1);
      }
      const placed = points.map((dot) => ({ dot, ...place(dot.latitude, dot.longitude) }));
      pointed = null;
      if (now.mouse && !now.grab) {
        let nearest = REACH;
        for (const { dot, x, y, z } of placed) {
          const away = Math.hypot(x - now.mouse.x, y - now.mouse.y);
          if (z > 0.1 && away < nearest) [nearest, pointed] = [away, dot];
        }
      }
      for (const { dot, x, y, z } of placed) {
        if (z <= 0) continue;
        const same = !pointed || (pointed.slice === dot.slice && pointed.order === dot.order);
        context.globalAlpha = Math.min(1, z * 3) * (same ? (now.strengths[dot.slice] ?? 1) : 0.28);
        context.fillStyle = colors[dot.slice]!;
        disc(x, y, dot.size * (0.6 + 0.4 * z));
        context.fill();
      }
      slices.forEach((_, index) => {
        const label = labels.current[index];
        if (!label) return;
        const { x, y, z } = place(LATITUDE + 0.42, index * step);
        const half = label.offsetWidth / 2;
        const left = Math.min(width - half - 12, Math.max(half + 8, x));
        const named = !pointed && (picked === null || picked === index);
        const shown = named ? (z - 0.35) * 4 : 0;
        label.style.opacity = String(Math.min(1, Math.max(0, shown)));
        label.style.transform = `translate(${left}px, ${Math.max(22, y)}px) translate(-50%, -50%)`;
      });
      showTip(colors);
    };

    const showTip = (colors: string[]) => {
      const node = tip.current;
      if (!node) return;
      node.style.opacity = pointed && now.mouse ? '1' : '0';
      if (!pointed || !now.mouse) return;
      const project = slices[pointed.slice]!.projects[pointed.order]!;
      const [mark, name, tokens] = node.children as unknown as HTMLElement[];
      mark!.style.background = colors[pointed.slice]!;
      name!.textContent = folderName(project.name) || t('breakdown.noProject');
      tokens!.textContent = f.compact(project.tokens);
      const half = node.offsetWidth / 2;
      const left = Math.min(width - half - 12, Math.max(half + 8, now.mouse.x));
      const top = Math.max(22, now.mouse.y - 24);
      node.style.transform = `translate(${left}px, ${top}px) translate(-50%, -50%)`;
    };

    let frame = 0;
    let before = performance.now();
    const advance = (time: number) => {
      const passed = still ? Infinity : Math.min(0.05, (time - before) / 1000);
      before = time;
      const near = (value: number, target: number, speed: number) => {
        const next = target + (value - target) * Math.exp(-passed * speed);
        return Math.abs(next - target) < 0.002 ? target : next;
      };
      const goal = now.held ?? nearestTurn(now.turn!, picked === null ? rest : picked * step);
      // Selama digeser, bolanya menempel pada kursor.
      now.turn = near(now.turn!, goal, now.held === null ? 4.5 : 40);
      now.strengths = goals.map((target, index) => near(now.strengths[index] ?? 1, target, 10));
      draw();
      const moving = now.turn !== goal || now.strengths.some((one, index) => one !== goals[index]);
      frame = moving ? requestAnimationFrame(advance) : 0;
    };
    const wake = () => {
      if (frame) return;
      before = performance.now();
      frame = requestAnimationFrame(advance);
    };
    wake();

    const surface = canvas.current!;
    const at = (event: PointerEvent) => {
      const bounds = surface.getBoundingClientRect();
      const scale = width / bounds.width;
      return { x: (event.clientX - bounds.x) * scale, y: (event.clientY - bounds.y) * scale };
    };
    const inside = ({ x, y }: { x: number; y: number }) => Math.hypot(x - cx, y - cy) < radius;
    const onMove = (event: PointerEvent) => {
      now.mouse = at(event);
      const over = inside(now.mouse);
      surface.style.cursor = now.grab ? 'grabbing' : pointed ? 'pointer' : over ? 'grab' : '';
      if (now.grab) {
        const moved = now.mouse.x - now.grab.x;
        if (Math.abs(moved) >= CLICK || now.held !== null)
          now.held = now.grab.turn - moved / (radius * Math.cos(LATITUDE));
      } else if (!over) {
        // Dibiarkan di tempatnya selama kursor masih di bola, lalu kembali mengikuti sorotan.
        now.held = null;
      }
      wake();
    };
    const onDown = (event: PointerEvent) => {
      const mouse = at(event);
      if (event.button !== 0 || !inside(mouse)) return;
      now.mouse = mouse;
      now.grab = { x: mouse.x, turn: now.turn! };
      surface.setPointerCapture(event.pointerId);
    };
    const onUp = (event: PointerEvent) => {
      const { grab } = now;
      if (!grab) return;
      now.grab = null;
      now.mouse = at(event);
      draw();
      if (pointed && Math.abs(now.mouse.x - grab.x) < CLICK)
        onOpen(slices[pointed.slice]!.projects[pointed.order]!);
      else wake();
    };
    const onLeave = () => {
      if (now.grab) return;
      now.mouse = null;
      now.held = null;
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
    const theme = new MutationObserver(draw);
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
  }, [slices, points, picked, width, height, settings.zoom, settings.reduceMotion, onOpen, t, f]);

  return (
    <div ref={box} aria-hidden className="relative overflow-hidden" style={{ height }}>
      <canvas ref={canvas} data-mark className="absolute inset-0 size-full" />
      {slices.map((slice, index) => (
        <span
          key={slice.name}
          ref={(node) => {
            labels.current[index] = node;
          }}
          className={PILL}
        >
          <span className="size-1.5 rounded-full" style={{ background: slice.color }} />
          <span className="text-muted">{slice.name}</span>
          <strong className="font-medium tabular-nums">{f.compact(slice.tokens)}</strong>
        </span>
      ))}
      <span ref={tip} className={PILL}>
        <span className="size-1.5 rounded-full" />
        <span className="text-muted" />
        <strong className="font-medium tabular-nums" />
      </span>
    </div>
  );
}
