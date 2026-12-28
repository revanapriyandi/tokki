const NAMES: Record<string, string> = {
  claude: 'Claude Code',
  codex: 'Codex',
  opencode: 'OpenCode',
  copilot: 'Copilot CLI',
  antigravity: 'Antigravity',
  'openai-api': 'OpenAI API',
  'anthropic-api': 'Anthropic API',
  'gemini-api': 'Gemini API',
  'openrouter-api': 'OpenRouter',
  'deepseek-api': 'DeepSeek',
};

/** Alat yang loginnya bisa dihubungkan lewat Meteran. */
export const LOGIN_TOOLS = ['codex', 'claude'];
export const KEY_PROVIDERS = [
  'openai-api',
  'anthropic-api',
  'gemini-api',
  'openrouter-api',
  'deepseek-api',
];

/** Urutan tetap, supaya warna mengikuti alat dan bukan peringkatnya. */
export const USAGE_TOOLS = ['claude', 'codex', 'opencode', 'copilot'];

export const toolName = (tool: string) => NAMES[tool] ?? tool;
export const toolColor = (tool: string) => `var(--tool-${tool}, var(--edge))`;
