import { existsSync } from 'node:fs';
import { Config } from '@remotion/cli/config';

// Edge sudah ada di Windows, jadi peramban lain tidak perlu diunduh.
const EDGE = process.env.EDGE ?? 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';
if (existsSync(EDGE)) {
  Config.setBrowserExecutable(EDGE);
  Config.setChromeMode('chrome-for-testing');
}
Config.setOverwriteOutput(true);
Config.setEntryPoint('src/index.ts');
