import type { FC, ReactNode } from "react";
import { Link } from "react-router-dom";

/** A link that stands among buttons. */
export const ButtonLink: FC<{ to: string; children: ReactNode }> = ({ to, children }) => (
  <Link
    to={to}
    className="inline-flex h-11 items-center rounded-md border border-line px-3.5 font-medium hover:border-muted sm:h-8 sm:text-[13px]"
  >
    {children}
  </Link>
);
