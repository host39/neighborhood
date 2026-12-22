import type { FC, ReactNode } from "react";

/** What is known about a record. Facts without a value are left out. */
export const Facts: FC<{ facts: Record<string, ReactNode> }> = ({ facts }) => (
  <dl className="max-w-md divide-y divide-line">
    {Object.entries(facts)
      .filter(([, value]) => value)
      .map(([name, value]) => (
        <div key={name} className="flex justify-between gap-6 py-2.5">
          <dt className="shrink-0 text-muted">{name}</dt>
          <dd className="min-w-0 text-right font-medium break-words">{value}</dd>
        </div>
      ))}
  </dl>
);
