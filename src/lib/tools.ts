const NAMES: Record<string, string> = {
  claude: 'Claude Code',
  codex: 'Codex',
  opencode: 'OpenCode',
  copilot: 'Copilot',
  gemini: 'Gemini CLI',
  qwen: 'Qwen Code',
  kilo: 'Kilo Code',
  hermes: 'Hermes',
  pi: 'Pi',
  antigravity: 'Antigravity',
  'openai-api': 'OpenAI API',
  'anthropic-api': 'Anthropic API',
  'gemini-api': 'Gemini API',
  'openrouter-api': 'OpenRouter',
  'deepseek-api': 'DeepSeek',
  'xai-api': 'xAI (Grok)',
  'mistral-api': 'Mistral',
  'groq-api': 'Groq',
  'moonshot-api': 'Kimi (Moonshot)',
  'zai-api': 'Z.ai (GLM)',
  'qwen-api': 'Qwen (Alibaba Cloud)',
  'cohere-api': 'Cohere',
  'together-api': 'Together AI',
  'fireworks-api': 'Fireworks AI',
  'cerebras-api': 'Cerebras',
  'huggingface-api': 'Hugging Face',
};

/** Alat yang loginnya bisa dihubungkan lewat Tokki. */
export const LOGIN_TOOLS = ['codex', 'claude'];
export const KEY_PROVIDERS = [
  'openai-api',
  'anthropic-api',
  'gemini-api',
  'openrouter-api',
  'deepseek-api',
  'xai-api',
  'mistral-api',
  'groq-api',
  'moonshot-api',
  'zai-api',
  'qwen-api',
  'cohere-api',
  'together-api',
  'fireworks-api',
  'cerebras-api',
  'huggingface-api',
];

/** Urutan tetap, supaya warna mengikuti alat dan bukan peringkatnya. */
export const USAGE_TOOLS = [
  'claude',
  'codex',
  'opencode',
  'copilot',
  'gemini',
  'qwen',
  'kilo',
  'hermes',
  'pi',
];

export const toolName = (tool: string) => NAMES[tool] ?? tool;
export const toolColor = (tool: string) => `var(--tool-${tool}, var(--edge))`;
