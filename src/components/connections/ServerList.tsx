import { Circle, CircleCheck } from 'lucide-react';
import { useText } from '@/i18n';
import type { Server } from '@/lib/types';

export function ServerList({ servers }: { servers: Server[] }) {
  const { t } = useText();
  return (
    <section>
      <h2 className="text-[15px] font-semibold">{t('connections.servers')}</h2>
      <p className="mb-3 text-muted">{t('connections.serversHint')}</p>
      <ul className="flex flex-wrap gap-x-8 gap-y-3">
        {servers.map((server) => {
          const Icon = server.online ? CircleCheck : Circle;
          return (
            <li key={server.port} className="flex items-center gap-2.5">
              <Icon
                aria-hidden
                className={server.online ? 'size-4 text-good' : 'size-4 text-muted'}
              />
              <div>
                <p className="font-medium">{server.name}</p>
                <p className="text-xs text-muted">
                  {t(server.online ? 'connections.online' : 'connections.offline')}
                  {' · '}
                  {t('connections.port', { port: server.port })}
                </p>
              </div>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
