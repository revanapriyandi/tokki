import { useShortList } from '@/components/ui/Expand';
import { Logo } from '@/components/Logo';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { nth } from '@/lib/motion';
import type { Tool } from '@/lib/types';
import { SourceButton } from './SourceButton';

const VISIBLE = 6;

export function ToolGrid({ tools }: { tools: Tool[] }) {
  const { t, f } = useText();
  const { settings } = useSettings();
  const isOff = (tool: Tool) => settings.disabledSources.includes(tool.key);
  const [visible, showAll] = useShortList(tools, VISIBLE);
  return (
    <section>
      <h2 className="mb-3 text-[15px] font-semibold">
        {t('connections.tools')}{' '}
        <span className="font-normal text-muted">{f.number(tools.length)}</span>
      </h2>
      <ul className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,260px),1fr))] gap-x-8 border-t">
        {visible.map((tool, index) => (
          <li
            key={tool.name}
            className="rise flex min-w-0 items-center gap-2 border-b py-3"
            style={nth(index)}
          >
            <Logo name={tool.key} className="mr-1.5" />
            <div className="min-w-0 flex-1">
              <p className="flex items-baseline justify-between gap-3">
                <span className="font-medium">{tool.name}</span>
                <span
                  className={
                    tool.installed && !isOff(tool) ? 'text-xs text-good' : 'text-xs text-muted'
                  }
                >
                  {t(
                    isOff(tool)
                      ? 'connections.offTool'
                      : tool.installed
                        ? 'connections.installed'
                        : 'connections.leftover',
                  )}
                </span>
              </p>
              <p className="truncate text-xs text-muted" title={tool.location}>
                {[
                  tool.tracked && t(isOff(tool) ? 'connections.untracked' : 'connections.tracked'),
                  tool.lastUsed && t('connections.lastUsed', { time: f.relative(tool.lastUsed) }),
                ]
                  .filter(Boolean)
                  .join(' · ') || tool.location}
              </p>
            </div>
            <SourceButton source={tool.key} name={tool.name} />
          </li>
        ))}
      </ul>
      {showAll}
    </section>
  );
}
