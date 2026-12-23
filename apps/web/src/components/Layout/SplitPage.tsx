import { BackLink } from "@web/components/Layout/BackLink";
import type { FC, ReactNode } from "react";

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
        <BackLink to={back}>Back</BackLink>
        {panel}
      </aside>
    )}
  </div>
);
