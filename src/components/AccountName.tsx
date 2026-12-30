import { Logo } from '@/components/Logo';
import { useSettings } from '@/hooks/useSettings';
import { useText } from '@/i18n';
import { maskEmail } from '@/lib/format';
import { toolName } from '@/lib/tools';
import type { Account } from '@/lib/types';

const PLANS: Record<string, string> = {
  pro: 'Pro',
  max: 'Max',
  free: 'Free',
  plus: 'Plus',
  team: 'Team',
};

export function useEmail() {
  const { settings } = useSettings();
  return (email: string) => (settings.hideEmails ? maskEmail(email) : email);
}

export function AccountName({ account, heading }: { account: Account; heading?: boolean }) {
  const { t } = useText();
  const email = useEmail();
  const Email = heading ? 'h3' : 'p';
  const plan = account.plan && (PLANS[account.plan] ?? account.plan);
  const origin = account.origin !== 'detected' && t(`origin.${account.origin}`);
  return (
    <div className="flex min-w-0 items-center gap-3">
      <Logo name={account.tool === 'custom-api' ? account.email : account.tool} />
      <div className="min-w-0">
        <Email className="truncate font-medium" title={email(account.email)}>
          {email(account.email)}
        </Email>
        <p className="truncate text-xs text-muted">
          {[toolName(account.tool), plan, origin, account.active && t('connections.active')]
            .filter(Boolean)
            .join(' · ')}
        </p>
      </div>
    </div>
  );
}
