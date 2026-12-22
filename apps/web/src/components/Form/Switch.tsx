import { type FC, useId } from "react";

type SwitchProps = {
  label: string;
  detail?: string;
  isOn: boolean;
  disabled?: boolean;
  onChange: (isOn: boolean) => void;
};

/** A setting that is on or off, across the width of a list. */
export const Switch: FC<SwitchProps> = ({ label, detail, isOn, disabled, onChange }) => {
  const id = useId();
  return (
    <div className="flex min-h-14 items-center justify-between gap-4 py-2.5">
      <div>
        <label htmlFor={id} className="font-medium">
          {label}
        </label>
        {detail && <p className="text-xs text-muted">{detail}</p>}
      </div>
      <button
        id={id}
        type="button"
        role="switch"
        aria-checked={isOn}
        disabled={disabled}
        className={`relative h-6 w-10 shrink-0 rounded-full transition-colors after:absolute after:top-0.5 after:left-0.5 after:size-5 after:rounded-full after:bg-white after:shadow after:transition-transform ${
          isOn ? "bg-accent after:translate-x-4" : "bg-muted/40"
        }`}
        onClick={() => onChange(!isOn)}
      />
    </div>
  );
};
