/** Kapan penggunanya paling giat, untuk julukannya. Sepadan dengan `persona` di `stage/story.rs`. */
const SPANS = { morning: [5, 11], day: [11, 17], evening: [17, 22], night: [22, 29] } as const;
export type Persona = keyof typeof SPANS;

export function persona(hours: number[]): Persona {
  const pace = ([from, to]: readonly [number, number]) => {
    let sum = 0;
    for (let hour = from; hour < to; hour++) sum += hours[hour % 24]!;
    return sum / (to - from);
  };
  const names = Object.keys(SPANS) as Persona[];
  return names.reduce((best, name) => (pace(SPANS[name]) > pace(SPANS[best]) ? name : best));
}
