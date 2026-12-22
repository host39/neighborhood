import type { FC, ReactNode } from "react";
import { Link } from "react-router-dom";

type CardProps = {
  title: string;
  /** Where the whole list is. */
  to?: string;
  children: ReactNode;
};

export const Card: FC<CardProps> = ({ title, to, children }) => (
  <section className="card min-w-0">
    <div className="flex items-center justify-between border-b border-line pb-2">
      <h2 className="section-heading">{title}</h2>
      {to && (
        <Link
          to={to}
          aria-label={`All of ${title}`}
          className="text-[13px] font-medium text-accent"
        >
          Show All
        </Link>
      )}
    </div>
    {children}
  </section>
);
