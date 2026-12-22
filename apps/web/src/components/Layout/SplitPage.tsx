import { LineIcon } from "@web/components/Icon/LineIcon";
import type { FC, ReactNode } from "react";
import { Link } from "react-router-dom";

type SplitPageProps = {
  children: ReactNode;
  /** The opened record. It takes the whole screen of a phone. */
  panel?: ReactNode;
  /** The address of the list. */
  back: string;
};

/** A list with the opened record next to it. */
export const SplitPage: FC<SplitPageProps> = ({ children, panel, back }) => (
  <div className="flex min-h-full flex-1">
    <div className={`min-w-0 flex-1 p-4 md:px-8 md:py-6 ${panel ? "max-lg:hidden" : ""}`}>
      {children}
    </div>
    {panel && (
      <aside className="flex w-full min-w-0 flex-col border-line p-4 md:px-6 md:py-6 lg:sticky lg:top-0 lg:h-dvh lg:w-[400px] lg:shrink-0 lg:overflow-y-auto lg:border-l">
        <Link
          to={back}
          className="-ml-2 mb-2 inline-flex h-10 items-center gap-1.5 self-start rounded-md px-2 font-medium text-muted hover:bg-hover lg:h-8"
        >
          <LineIcon name="back" className="size-4" />
          Back
        </Link>
        {panel}
      </aside>
    )}
  </div>
);
