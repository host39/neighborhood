import type { FC } from "react";

const LINES = ["w-2/3", "w-1/2", "w-3/5"];

/** Holds the place of records that are on their way. */
export const Loading: FC = () => (
  <div role="status" aria-label="Loading" className="flex flex-col gap-4 py-3">
    {LINES.map((width) => (
      <div key={width} className={`h-4 rounded bg-hover motion-safe:animate-pulse ${width}`} />
    ))}
  </div>
);
