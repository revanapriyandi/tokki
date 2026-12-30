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
  'kimi-code-api': 'Kimi Code',
  'minimax-api': 'MiniMax',
  'custom-api': 'Custom API',
};

/** Satu AI di dialog Hubungkan akun, dengan semua cara yang tersedia untuknya. Sepadan dengan `parts.rs`. */
export type Brand = {
  name: string;
  /** Aplikasi atau langganan, bukan sekadar penyedia API. */
  isApp: boolean;
  /** `claude`, `codex`, atau `github`. */
  login?: string;
  /** Penyedia kunci API. */
  key?: string;
  /** Alat yang terbaca sendiri dari komputer ini. */
  local?: string;
  /** Alamat bawaan bila ini server di komputer sendiri. Kuncinya boleh kosong. */
  url?: string;
};
export const BRANDS: Brand[] = [
  { name: 'Claude', isApp: true, login: 'claude', key: 'anthropic-api' },
  { name: 'Codex', isApp: true, login: 'codex', key: 'openai-api' },
  { name: 'Gemini', isApp: true, key: 'gemini-api', local: 'gemini' },
  { name: 'GitHub Copilot', isApp: true, login: 'github' },
  { name: 'Antigravity', isApp: true, local: 'antigravity' },
  { name: 'Qwen', isApp: true, key: 'qwen-api', local: 'qwen' },
  { name: 'Kimi Code', isApp: true, key: 'kimi-code-api' },
  { name: 'OpenCode', isApp: true, local: 'opencode' },
  { name: 'Kilo Code', isApp: true, local: 'kilo' },
  { name: 'Hermes', isApp: true, local: 'hermes' },
  { name: 'Pi', isApp: true, local: 'pi' },
  { name: 'OpenRouter', isApp: false, key: 'openrouter-api' },
  { name: 'DeepSeek', isApp: false, key: 'deepseek-api' },
  { name: 'xAI (Grok)', isApp: false, key: 'xai-api' },
  { name: 'Mistral', isApp: false, key: 'mistral-api' },
  { name: 'Groq', isApp: false, key: 'groq-api' },
  { name: 'Kimi (Moonshot)', isApp: false, key: 'moonshot-api' },
  { name: 'Z.ai (GLM)', isApp: false, key: 'zai-api' },
  { name: 'MiniMax', isApp: false, key: 'minimax-api' },
  { name: 'Cohere', isApp: false, key: 'cohere-api' },
  { name: 'Together AI', isApp: false, key: 'together-api' },
  { name: 'Fireworks AI', isApp: false, key: 'fireworks-api' },
  { name: 'Cerebras', isApp: false, key: 'cerebras-api' },
  { name: 'Hugging Face', isApp: false, key: 'huggingface-api' },
  { name: 'Custom API', isApp: false, key: 'custom-api' },
  { name: 'OmniRoute', isApp: false, key: 'custom-api', url: 'http://localhost:20128/v1' },
  { name: '9router', isApp: false, key: 'custom-api', url: 'http://localhost:20128/v1' },
  { name: 'LiteLLM', isApp: false, key: 'custom-api', url: 'http://localhost:4000/v1' },
  { name: 'LM Studio', isApp: false, key: 'custom-api', url: 'http://localhost:1234/v1' },
  { name: 'Ollama', isApp: false, key: 'custom-api', url: 'http://localhost:11434/v1' },
  { name: 'Jan', isApp: false, key: 'custom-api', url: 'http://localhost:1337/v1' },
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
