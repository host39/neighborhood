import type { FC } from "react";
import { Link } from "react-router-dom";

type TileProps = {
  label: string;
  /** Absent while it loads. */
  value?: string;
  detail?: string;
  isAlarming?: boolean;
  to: string;
};

/** One number of the home page. */
export const Tile: FC<TileProps> = ({ label, value, detail, isAlarming = false, to }) => (
  <Link to={to} className="card min-w-0 hover:border-muted">
    <span className="block text-[13px] text-muted">{label}</span>
    <span
      className={`block text-xl font-semibold break-words sm:text-2xl ${isAlarming ? "text-danger" : ""}`}
    >
      {value ?? "…"}
    </span>
    {detail && <span className="block text-xs text-muted">{detail}</span>}
  </Link>
);
