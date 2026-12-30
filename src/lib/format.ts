import type { Settings } from './types';

type Language = Settings['language'];

const LOCALES: Record<Language, string> = { id: 'id-ID', en: 'en-US' };

/** Satuan yang lazim untuk token, sama di semua bahasa. */
const UNITS: [number, string][] = [
  [1e9, 'B'],
  [1e6, 'M'],
  [1e3, 'K'],
];

export type Formatter = ReturnType<typeof createFormatter>;

export function createFormatter(language: Language) {
  const locale = LOCALES[language];
  const number = new Intl.NumberFormat(locale);
  const short = new Intl.NumberFormat(locale, { maximumSignificantDigits: 3 });
  const percent = new Intl.NumberFormat(locale, { style: 'percent', maximumFractionDigits: 1 });
  const wholePercent = new Intl.NumberFormat(locale, {
    style: 'percent',
    maximumFractionDigits: 0,
  });
  const money = new Intl.NumberFormat(locale, { style: 'currency', currency: 'USD' });
  const moneyShort = new Intl.NumberFormat(locale, {
    style: 'currency',
    currency: 'USD',
    maximumFractionDigits: 0,
  });
  const rate = new Intl.NumberFormat(locale, { maximumFractionDigits: 4 });
  const relative = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' });
  const date = (options: Intl.DateTimeFormatOptions) => {
    const format = new Intl.DateTimeFormat(locale, options);
    return (time: number) => format.format(time);
  };

  return {
    number: (value: number) => number.format(value),
    compact(value: number) {
      const unit = UNITS.find(([size]) => Math.abs(value) >= size * 0.9995);
      return unit ? short.format(value / unit[0]) + unit[1] : number.format(value);
    },
    percent: (ratio: number) =>
      ratio > 0 && ratio < 0.0005 ? `<${percent.format(0.001)}` : percent.format(ratio),
    wholePercent: (ratio: number) => wholePercent.format(ratio),
    money: (value: number) => money.format(value),
    /** Harga per satu juta token, tanpa membuang pecahan kecilnya. */
    rate: (value: number) => `$${rate.format(value)}`,
    moneyAxis: (value: number) => (value > 0 && value < 5 ? money : moneyShort).format(value),
    day: date({ day: 'numeric', month: 'short' }),
    weekday: date({ weekday: 'long', day: 'numeric', month: 'long' }),
    weekdayShort: date({ weekday: 'short' }),
    hourOfWeek: date({ weekday: 'long', hour: '2-digit', minute: '2-digit' }),
    time: date({ hour: '2-digit', minute: '2-digit' }),
    dateTime: date({
      weekday: 'short',
      day: 'numeric',
      month: 'short',
      hour: '2-digit',
      minute: '2-digit',
    }),
    relative(time: number, now = Date.now()) {
      const minutes = Math.round((time - now) / 60_000);
      if (Math.abs(minutes) < 60) return relative.format(minutes, 'minute');
      if (Math.abs(minutes) < 48 * 60) return relative.format(Math.round(minutes / 60), 'hour');
      return relative.format(Math.round(minutes / 1440), 'day');
    },
    bytes(value: number) {
      const gigabytes = value / 1e9;
      return gigabytes >= 1
        ? `${short.format(gigabytes)} GB`
        : `${number.format(Math.round(value / 1e6))} MB`;
    },
  };
}

/** Tanggal setempat dalam bentuk `YYYY-MM-DD`. */
export function isoDay(time: number) {
  const day = new Date(time);
  const pad = (value: number) => String(value).padStart(2, '0');
  return `${day.getFullYear()}-${pad(day.getMonth() + 1)}-${pad(day.getDate())}`;
}

export const folderName = (path: string) => path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;

export function maskEmail(email: string) {
  const [name = '', domain] = email.split('@');
  // Nama kunci API ditulis pengguna sendiri, bukan alamat email.
  if (!domain) return email;
  // Dua huruf di kedua ujung cukup untuk membedakan akun yang mirip.
  return name.length > 5
    ? `${name.slice(0, 2)}•••${name.slice(-2)}@${domain}`
    : `${name.slice(0, 1)}•••@${domain}`;
}
