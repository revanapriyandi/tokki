import { Switch } from 'radix-ui';

type Props = {
  checked: boolean;
  onChange: (checked: boolean) => void;
  id?: string;
  label?: string;
  describedBy?: string;
  disabled?: boolean;
};

export function Toggle({ checked, onChange, id, label, describedBy, disabled }: Props) {
  return (
    <Switch.Root
      id={id}
      checked={checked}
      onCheckedChange={onChange}
      aria-label={label}
      aria-describedby={describedBy}
      disabled={disabled}
      className="relative h-6 w-10 shrink-0 rounded-full bg-edge transition-colors disabled:opacity-40 data-[state=checked]:bg-good-fill"
    >
      <Switch.Thumb className="block size-5 translate-x-0.5 rounded-full bg-white transition-transform data-[state=checked]:translate-x-[18px]" />
    </Switch.Root>
  );
}
