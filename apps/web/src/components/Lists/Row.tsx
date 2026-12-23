import type { FC, ReactNode } from "react";
import { Link } from "react-router-dom";

type RowProps = {
  title: ReactNode;
  detail?: ReactNode;
  /** In front of the text, such as an avatar. */
  start?: ReactNode;
  /** A pill, an amount or buttons. */
  end?: ReactNode;
  /** Makes the text a link. */
  to?: string;
  isSelected?: boolean;
  /** Called when the link is followed. */
  onOpen?: () => void;
};

/** One record of a list. */
export const Row: FC<RowProps> = ({
  title,
  detail,
  start,
  end,
  to,
  isSelected = false,
  onOpen,
}) => {
  const text = (
    <>
      <span className="block font-medium break-words">{title}</span>
      {detail && <span className="block text-xs break-words text-muted">{detail}</span>}
    </>
  );
  return (
    <li
      className={`flex min-h-14 flex-wrap items-center gap-x-3 gap-y-2 py-2.5 ${
        to ? "relative -mx-2 rounded-md px-2 hover:bg-hover" : ""
      } ${isSelected ? "bg-accent-soft" : ""}`}
    >
      {start}
      <div className="min-w-0 flex-1 basis-40">
        {to ? (
          <Link
            to={to}
            onClick={onOpen}
            data-row
            aria-current={isSelected ? "page" : undefined}
            className="block after:absolute after:inset-0 after:rounded-md"
          >
            {text}
          </Link>
        ) : (
          text
        )}
      </div>
      {end && <div className="relative flex items-center gap-2">{end}</div>}
    </li>
  );
};
