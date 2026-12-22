import type { FC, ReactNode } from "react";

export const Section: FC<{ title: string; children: ReactNode }> = ({ title, children }) => (
  <section className="flex flex-col gap-3">
    <h2 className="section-heading border-b border-line pb-2">{title}</h2>
    {children}
  </section>
);
