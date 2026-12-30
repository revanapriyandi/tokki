import { Circle, CircleCheck } from 'lucide-react';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import type { Server } from '@/lib/types';
import { SourceButton } from './SourceButton';

export function ServerList({ servers }: { servers: Server[] }) {
  const { t } = useText();
  const { settings } = useSettings();
  return (
    <section>
      <h2 className="text-[15px] font-semibold">{t('connections.servers')}</h2>
      <p className="mb-3 text-muted">{t('connections.serversHint')}</p>
      <ul className="flex flex-wrap gap-x-8 gap-y-3">
        {servers.map((server) => {
          const source = `port:${server.port}`;
          const isOff = settings.disabledSources.includes(source);
          const online = server.online && !isOff;
          const Icon = online ? CircleCheck : Circle;
          return (
            <li key={server.port} className="flex items-center gap-2.5">
              <Icon aria-hidden className={online ? 'size-4 text-good' : 'size-4 text-muted'} />
              <div>
                <p className="font-medium">{server.name}</p>
                <p className="text-xs text-muted">
                  {t(
                    isOff
                      ? 'connections.offTool'
                      : online
                        ? 'connections.online'
                        : 'connections.offline',
                  )}
                  {' · '}
                  {t('connections.port', { port: server.port })}
                </p>
              </div>
              <SourceButton source={source} name={server.name} />
            </li>
          );
        })}
      </ul>
    </section>
  );
}
