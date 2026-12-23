import type { FC } from "react";
import { Link } from "react-router-dom";

type TileProps = {
  label: string;
  /** Absent while it loads. */
  value?: string;
  detail?: string;
  isAlarming?: boolean;
  /** Where the records behind the number are, when they are on another page. */
  to?: string;
};

/** One number at the top of a page. */
export const Tile: FC<TileProps> = ({ label, value, detail, isAlarming = false, to }) => {
  const content = (
    <>
      <span className="block text-[13px] text-muted">{label}</span>
      <span
        className={`block text-xl font-semibold break-words sm:text-2xl ${isAlarming ? "text-danger" : ""}`}
      >
        {value ?? "…"}
      </span>
      {detail && <span className="block text-xs text-muted">{detail}</span>}
    </>
  );
  return to ? (
    <Link to={to} className="card min-w-0 hover:border-muted">
      {content}
    </Link>
  ) : (
    <div className="card min-w-0">{content}</div>
  );
};
