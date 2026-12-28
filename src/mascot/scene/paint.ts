import type { Expression } from './expressions';

export const FACE_PIXELS = 512;

export type FaceStyle = {
  /** Jarak mata dari tengah dan tinggi mata, dalam piksel kanvas wajah. */
  eyeX: number;
  eyeY: number;
  line: string;
  nose: string;
  whiskers: string | null;
  /** Bulat berkilau, tajam menyala, malas di balik kacamata, atau hitam seperti kancing. */
  eye: 'round' | 'sharp' | 'lounge' | 'button';
};

type Pen = CanvasRenderingContext2D;
type Look = { x: number; y: number };

/** Melukis wajah. `open` adalah bukaan mata saat berkedip, 0 sampai 1. */
export function paintFace(
  pen: Pen,
  style: FaceStyle,
  expression: Expression,
  iris: string,
  look: Look,
  open: number,
  time: number,
) {
  pen.clearRect(0, 0, FACE_PIXELS, FACE_PIXELS);
  pen.lineCap = 'round';
  pen.lineJoin = 'round';
  const middle = FACE_PIXELS / 2;
  for (const side of [-1, 1]) {
    const x = middle + side * style.eyeX;
    blush(pen, x + side * 34, style.eyeY + 78, expression.blush);
    if (style.whiskers) whiskers(pen, middle + side * 148, style.eyeY + 74, side, style.whiskers);
    eye(pen, x, style.eyeY, side, style, expression, iris, look, open);
    if (expression.brow !== 0)
      brow(
        pen,
        x,
        style.eyeY - (expression.brow < 0 ? 66 : 82) * expression.size,
        side,
        expression.brow,
        style.line,
      );
    if (expression.tear) tear(pen, x + side * 26, style.eyeY + 48, time + side * 0.4);
  }
  nose(pen, middle, style.eyeY + 58, style.nose);
  mouth(pen, middle, style.eyeY + 74, expression.mouth, style.line);
}

function eye(
  pen: Pen,
  x: number,
  y: number,
  side: number,
  style: FaceStyle,
  { eyes, size, pupil }: Expression,
  iris: string,
  look: Look,
  open: number,
) {
  pen.save();
  pen.translate(x, y);
  pen.strokeStyle = style.line;
  pen.lineWidth = 11;
  if (eyes === 'arc' || eyes === 'shut') {
    pen.beginPath();
    if (eyes === 'arc') pen.arc(0, 20, 40, Math.PI * 1.13, Math.PI * 1.87);
    else pen.arc(0, -14, 40, Math.PI * 0.14, Math.PI * 0.86);
    pen.stroke();
  } else if (eyes === 'cross') {
    for (const lean of [-1, 1]) {
      pen.beginPath();
      pen.moveTo(-27, -27 * lean);
      pen.lineTo(27, 27 * lean);
      pen.stroke();
    }
  } else if (eyes === 'heart') {
    heart(pen, 58, '#ff5d86');
  } else {
    pen.scale(size, size * Math.max(0.05, open));
    if (style.eye === 'sharp') sharpEye(pen, side, iris, pupil, look);
    else if (style.eye === 'lounge') loungeEye(pen, side, iris, pupil, look, eyes === 'half');
    else {
      if (style.eye === 'button') pen.scale(0.82, 0.66);
      openEye(pen, side, iris, pupil, look);
    }
    if (eyes === 'half' && style.eye !== 'lounge') {
      pen.globalCompositeOperation = 'destination-out';
      pen.fillStyle = '#000000';
      pen.fillRect(-70, -80, 140, 76);
      pen.globalCompositeOperation = 'source-over';
      pen.lineWidth = 10;
      pen.beginPath();
      pen.moveTo(-47, -3);
      pen.lineTo(47, -3);
      pen.stroke();
    }
  }
  pen.restore();
}

/** Mata besar berkilau: iris terang di bawah, pupil bulat, dan dua pantulan cahaya. */
function openEye(pen: Pen, side: number, iris: string, pupil: number, look: Look) {
  const [wide, high] = [50, 58];
  const oval = (x: number, y: number, a: number, b: number, color: string | CanvasGradient) => {
    pen.fillStyle = color;
    pen.beginPath();
    pen.ellipse(x, y, a, b, 0, 0, Math.PI * 2);
    pen.fill();
  };
  oval(0, 0, wide + 5, high + 5, '#120d14');
  const shade = pen.createLinearGradient(0, -high, 0, high);
  shade.addColorStop(0, `color-mix(in oklab, ${iris} 52%, #2a1420)`);
  shade.addColorStop(0.5, iris);
  shade.addColorStop(1, `color-mix(in oklab, ${iris} 45%, white)`);
  oval(0, 0, wide, high, shade);
  pen.save();
  pen.beginPath();
  pen.ellipse(0, 0, wide, high, 0, 0, Math.PI * 2);
  pen.clip();
  const [x, y] = [look.x * 13, look.y * 11];
  oval(x, y, wide * pupil, high * pupil, '#0d090f');
  // Pendar di bagian bawah membuat mata terlihat basah.
  const glow = pen.createRadialGradient(x, high * 0.72, 4, x, high * 0.72, 44);
  glow.addColorStop(0, 'rgba(255,255,255,0.5)');
  glow.addColorStop(1, 'rgba(255,255,255,0)');
  oval(x, high * 0.72, 44, 30, glow);
  pen.restore();
  oval(-15 + x * 0.35, -23 + y * 0.35, 17, 20, '#ffffff');
  oval(19 + x * 0.35, 21 + y * 0.35, 8, 9, 'rgba(255,255,255,0.9)');
  oval(-side * 4 + 22, -14, 4.5, 5, 'rgba(255,255,255,0.75)');
}

/** Mata almon yang sudut luarnya naik, dengan kelopak tebal dan pendar di sekelilingnya. */
function sharpEye(pen: Pen, side: number, iris: string, pupil: number, look: Look) {
  const outline = () => {
    pen.beginPath();
    pen.moveTo(-side * 50, 17);
    pen.quadraticCurveTo(-side * 14, -29, side * 58, -33);
    pen.quadraticCurveTo(side * 56, 26, side * 6, 34);
    pen.quadraticCurveTo(-side * 28, 36, -side * 50, 17);
    pen.closePath();
  };
  pen.save();
  pen.shadowColor = iris;
  pen.shadowBlur = 26;
  pen.fillStyle = iris;
  outline();
  pen.fill();
  pen.restore();

  pen.save();
  outline();
  pen.clip();
  const shade = pen.createLinearGradient(0, -34, 0, 36);
  shade.addColorStop(0, `color-mix(in oklab, ${iris} 58%, #2a0f10)`);
  shade.addColorStop(0.45, iris);
  shade.addColorStop(1, `color-mix(in oklab, ${iris} 40%, white)`);
  pen.fillStyle = shade;
  pen.fillRect(-70, -50, 140, 100);
  pen.fillStyle = '#0b070c';
  pen.beginPath();
  pen.ellipse(side * 5 + look.x * 15, 2 + look.y * 7, 34 * pupil, 36, 0, 0, Math.PI * 2);
  pen.fill();
  pen.restore();

  pen.fillStyle = 'rgba(255,255,255,0.95)';
  pen.beginPath();
  pen.ellipse(-8 + look.x * 5, -7, 8, 9, 0, 0, Math.PI * 2);
  pen.fill();
  pen.strokeStyle = '#08060a';
  pen.lineWidth = 11;
  pen.beginPath();
  pen.moveTo(-side * 53, 17);
  pen.quadraticCurveTo(-side * 14, -32, side * 64, -38);
  pen.stroke();
}

/** Tatapan malas: iris pucat, celah pupil tipis, dan kelopak yang memotong separuh mata. */
function loungeEye(
  pen: Pen,
  side: number,
  iris: string,
  pupil: number,
  look: Look,
  sleepy: boolean,
) {
  const lid = sleepy ? 6 : -14;
  const outline = () => {
    pen.beginPath();
    pen.moveTo(-side * 50, lid + 9);
    pen.quadraticCurveTo(0, lid - 5, side * 54, lid - 3);
    pen.quadraticCurveTo(side * 50, 38, side * 4, 40);
    pen.quadraticCurveTo(-side * 42, 38, -side * 50, lid + 9);
    pen.closePath();
  };
  pen.save();
  outline();
  pen.clip();
  const shade = pen.createLinearGradient(0, lid, 0, 40);
  shade.addColorStop(0, `color-mix(in oklab, ${iris} 62%, #3a2530)`);
  shade.addColorStop(0.35, iris);
  shade.addColorStop(1, `color-mix(in oklab, ${iris} 70%, white)`);
  pen.fillStyle = shade;
  pen.fillRect(-70, -60, 140, 120);
  pen.fillStyle = '#1b1218';
  pen.beginPath();
  pen.ellipse(look.x * 17, 10 + look.y * 6, 40 * pupil, 34, 0, 0, Math.PI * 2);
  pen.fill();
  pen.fillStyle = 'rgba(255,255,255,0.95)';
  pen.beginPath();
  pen.ellipse(look.x * 10 + 19, lid + 17, 10, 6, 0, 0, Math.PI * 2);
  pen.fill();
  pen.restore();
  pen.strokeStyle = '#08060a';
  pen.lineWidth = 9;
  pen.beginPath();
  pen.moveTo(-side * 55, lid + 11);
  pen.quadraticCurveTo(0, lid - 7, side * 60, lid - 5);
  pen.stroke();
}

function heart(pen: Pen, size: number, color: string) {
  pen.fillStyle = color;
  pen.beginPath();
  pen.moveTo(0, size * 0.72);
  pen.bezierCurveTo(-size * 1.35, -size * 0.12, -size * 0.62, -size * 1.02, 0, -size * 0.34);
  pen.bezierCurveTo(size * 0.62, -size * 1.02, size * 1.35, -size * 0.12, 0, size * 0.72);
  pen.fill();
  pen.fillStyle = 'rgba(255,255,255,0.85)';
  pen.beginPath();
  pen.ellipse(-size * 0.36, -size * 0.32, size * 0.15, size * 0.2, 0.5, 0, Math.PI * 2);
  pen.fill();
}

function brow(pen: Pen, x: number, y: number, side: number, lean: number, color: string) {
  pen.save();
  pen.translate(x, y);
  pen.rotate(side * lean);
  pen.strokeStyle = color;
  pen.lineWidth = 9;
  pen.beginPath();
  pen.moveTo(-20, 0);
  pen.quadraticCurveTo(0, -7, 20, 0);
  pen.stroke();
  pen.restore();
}

function blush(pen: Pen, x: number, y: number, strength: number) {
  const pink = pen.createRadialGradient(x, y, 2, x, y, 40);
  pink.addColorStop(0, `rgba(255,120,150,${0.62 * strength})`);
  pink.addColorStop(1, 'rgba(255,120,150,0)');
  pen.fillStyle = pink;
  pen.fillRect(x - 40, y - 40, 80, 80);
}

function whiskers(pen: Pen, x: number, y: number, side: number, color: string) {
  pen.strokeStyle = color;
  pen.lineWidth = 5;
  for (const [offset, rise] of [
    [-12, -5],
    [12, 6],
  ] as const) {
    pen.beginPath();
    pen.moveTo(x, y + offset);
    pen.quadraticCurveTo(x + side * 24, y + offset + rise * 0.2, x + side * 48, y + offset + rise);
    pen.stroke();
  }
}

function nose(pen: Pen, x: number, y: number, color: string) {
  pen.fillStyle = color;
  pen.beginPath();
  pen.moveTo(x - 11, y - 6);
  pen.quadraticCurveTo(x, y - 11, x + 11, y - 6);
  pen.quadraticCurveTo(x + 7, y + 7, x, y + 8);
  pen.quadraticCurveTo(x - 7, y + 7, x - 11, y - 6);
  pen.fill();
}

function mouth(pen: Pen, x: number, y: number, shape: Expression['mouth'], line: string) {
  pen.save();
  pen.translate(x, y);
  pen.strokeStyle = line;
  pen.lineWidth = 7;
  pen.beginPath();
  switch (shape) {
    case 'cat':
      pen.moveTo(-26, -1);
      pen.quadraticCurveTo(-14, 17, 0, 0);
      pen.quadraticCurveTo(14, 17, 26, -1);
      break;
    case 'grin':
      pen.fillStyle = '#8e2a45';
      pen.moveTo(-25, 0);
      pen.quadraticCurveTo(0, 9, 25, 0);
      pen.quadraticCurveTo(21, 36, 0, 37);
      pen.quadraticCurveTo(-21, 36, -25, 0);
      pen.fill();
      pen.fillStyle = '#ff8fa3';
      pen.beginPath();
      pen.ellipse(0, 28, 13, 8, 0, 0, Math.PI * 2);
      pen.fill();
      // Gigi taring kecil.
      pen.fillStyle = '#ffffff';
      pen.beginPath();
      pen.moveTo(9, 4);
      pen.lineTo(20, 2);
      pen.lineTo(14, 14);
      pen.fill();
      break;
    case 'open':
      pen.fillStyle = '#8e2a45';
      pen.ellipse(0, 16, 12, 16, 0, 0, Math.PI * 2);
      pen.fill();
      break;
    case 'deadpan':
      pen.lineWidth = 5.5;
      pen.moveTo(0, -4);
      pen.lineTo(0, 7);
      pen.moveTo(-27, 15);
      pen.quadraticCurveTo(-9, 15, 0, 7);
      pen.quadraticCurveTo(9, 15, 25, 12);
      break;
    case 'smirk':
      pen.moveTo(-20, 7);
      pen.quadraticCurveTo(2, 17, 28, -5);
      pen.stroke();
      pen.fillStyle = '#ffffff';
      pen.beginPath();
      pen.moveTo(8, 11);
      pen.lineTo(18, 7);
      pen.lineTo(15, 21);
      pen.fill();
      pen.beginPath();
      break;
    case 'small':
      pen.moveTo(-9, 6);
      pen.quadraticCurveTo(0, 14, 9, 6);
      break;
    case 'wave':
      pen.moveTo(-24, 10);
      pen.quadraticCurveTo(-12, 0, 0, 9);
      pen.quadraticCurveTo(12, 18, 24, 8);
      break;
    case 'frown':
      pen.moveTo(-17, 18);
      pen.quadraticCurveTo(0, 0, 17, 18);
      break;
    case 'pout':
      pen.moveTo(-13, 14);
      pen.quadraticCurveTo(0, 4, 13, 14);
      break;
  }
  pen.stroke();
  pen.restore();
}

function tear(pen: Pen, x: number, y: number, time: number) {
  const fall = (((time * 0.55) % 1) + 1) % 1;
  const size = 11 * Math.min(1, fall * 4) * Math.min(1, (1 - fall) * 5);
  const top = y + fall * 66;
  pen.fillStyle = '#9adcff';
  pen.beginPath();
  pen.moveTo(x, top - size * 1.9);
  pen.quadraticCurveTo(x + size * 1.3, top, x, top + size);
  pen.quadraticCurveTo(x - size * 1.3, top, x, top - size * 1.9);
  pen.fill();
}
