import type { FC } from "react";

export const Keys: FC<{ keys: string[] }> = ({ keys }) => (
  <span className="flex gap-1">
    {keys.map((key, at) => (
      <kbd
        // biome-ignore lint/suspicious/noArrayIndexKey: some have the same key twice, and none move.
        key={at}
        className="min-w-5 rounded border border-line bg-surface px-1.5 text-center font-sans text-xs text-muted"
      >
        {key}
      </kbd>
    ))}
  </span>
);
