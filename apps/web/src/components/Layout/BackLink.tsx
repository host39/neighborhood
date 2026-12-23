import { LineIcon } from "@web/components/Icon/LineIcon";
import type { FC, ReactNode } from "react";
import { Link } from "react-router-dom";

/** The way back to the page above this one. */
export const BackLink: FC<{ to: string; children: ReactNode }> = ({ to, children }) => (
  <Link
    to={to}
    className="-ml-2 mb-2 inline-flex h-10 items-center gap-1.5 self-start rounded-md px-2 font-medium text-muted hover:bg-hover lg:h-8"
  >
    <LineIcon name="back" className="size-4" />
    {children}
  </Link>
);
