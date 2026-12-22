import type { FC, ReactNode } from "react";

export const Page: FC<{ children: ReactNode }> = ({ children }) => (
  <div className="w-full max-w-6xl p-4 md:px-8 md:py-6">{children}</div>
);
