type ChoicesProps<T extends string> = {
  label: string;
  value: T;
  options: { value: T; label: string }[];
  onChange: (value: T) => void;
};

/** A few choices side by side, one of them on. */
export function Choices<T extends string>({ label, value, options, onChange }: ChoicesProps<T>) {
  return (
    <fieldset aria-label={label} className="flex overflow-hidden rounded-md border border-line">
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-pressed={option.value === value}
          className={`flex h-11 flex-1 items-center justify-center border-line px-2.5 text-[13px] font-medium whitespace-nowrap not-first:border-l focus-visible:-outline-offset-2 sm:h-8 ${
            option.value === value ? "bg-accent-soft text-accent-ink" : "text-muted hover:bg-hover"
          }`}
          onClick={() => onChange(option.value)}
        >
          {option.label}
        </button>
      ))}
    </fieldset>
  );
}
