/** Merapikan nama model supaya ejaan yang berbeda dikenali sama. Sepadan dengan `normalize` di `pricing.rs`. */
export function normalizeModel(model: string) {
  let name = model
    .split('/')
    .at(-1)!
    .toLowerCase()
    .replace(/(\[1m\])+$/, '');
  if (name.startsWith('claude-')) name = name.replaceAll('.', '-');
  return name.replace(/-\d{8}$/, '');
}
