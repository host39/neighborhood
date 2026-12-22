import type { FC, ReactNode } from "react";

type PageHeaderProps = {
  title: string;
  detail?: ReactNode;
  actions?: ReactNode;
};

export const PageHeader: FC<PageHeaderProps> = ({ title, detail, actions }) => (
  <header className="mb-4 flex flex-wrap items-center justify-between gap-3">
    <div className="min-w-0">
      <h1 className="page-heading break-words">{title}</h1>
      {detail && <p className="text-[13px] text-muted">{detail}</p>}
    </div>
    {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
  </header>
);
