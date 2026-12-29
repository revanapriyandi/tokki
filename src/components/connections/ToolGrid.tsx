import { useShortList } from '@/components/ui/Expand';
import { useText } from '@/i18n';
import { nth } from '@/lib/motion';
import type { Tool } from '@/lib/types';

const VISIBLE = 6;

export function ToolGrid({ tools }: { tools: Tool[] }) {
  const { t, f } = useText();
  const [visible, showAll] = useShortList(tools, VISIBLE);
  return (
    <section>
      <h2 className="mb-3 text-[15px] font-semibold">
        {t('connections.tools')}{' '}
        <span className="font-normal text-muted">{f.number(tools.length)}</span>
      </h2>
      <ul className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,260px),1fr))] gap-x-8 border-t">
        {visible.map((tool, index) => (
          <li key={tool.name} className="rise min-w-0 border-b py-3" style={nth(index)}>
            <p className="flex items-baseline justify-between gap-3">
              <span className="font-medium">{tool.name}</span>
              <span className={tool.installed ? 'text-xs text-good' : 'text-xs text-muted'}>
                {t(tool.installed ? 'connections.installed' : 'connections.leftover')}
              </span>
            </p>
            <p className="truncate text-xs text-muted" title={tool.location}>
              {[
                tool.tracked && t('connections.tracked'),
                tool.lastUsed && t('connections.lastUsed', { time: f.relative(tool.lastUsed) }),
              ]
                .filter(Boolean)
                .join(' · ') || tool.location}
            </p>
          </li>
        ))}
      </ul>
      {showAll}
    </section>
  );
}
