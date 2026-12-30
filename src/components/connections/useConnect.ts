import { useState } from 'react';
import { useText, type Key } from '@/i18n';
import { toolName } from '@/lib/tools';

const KNOWN = [
  'addressInvalid',
  'cliMissing',
  'loginIncomplete',
  'fileUnreadable',
  'keyInvalid',
  'otherAccount',
  'loginBusy',
  'loginMissing',
  'currentUnknown',
  'systemStore',
  'writeFailed',
  'githubDenied',
  'githubUnreachable',
  'vaultFailed',
];

type State = { busy: boolean; message: string; failed: boolean };

/** Menjalankan satu cara menghubungkan akun dan menerjemahkan hasilnya. */
export function useConnect() {
  const { t } = useText();
  const [state, setState] = useState<State>({ busy: false, message: '', failed: false });

  /** `action` mengembalikan `false` bila pengguna membatalkan. */
  const run = async (tool: string, action: () => Promise<boolean | void>, waiting = '') => {
    setState({ busy: true, message: waiting, failed: false });
    try {
      const cancelled = (await action()) === false;
      setState({ busy: false, message: cancelled ? '' : t('connect.done'), failed: false });
      return !cancelled;
    } catch (reason) {
      const error = String(reason);
      if (error === 'cancelled') {
        setState({ busy: false, message: '', failed: false });
        return false;
      }
      const key = KNOWN.includes(error) ? (`connectError.${error}` as Key) : 'connectError.other';
      setState({ busy: false, message: t(key, { tool: toolName(tool), error }), failed: true });
      return false;
    }
  };

  const clear = () => setState({ busy: false, message: '', failed: false });
  return { ...state, run, clear };
}
