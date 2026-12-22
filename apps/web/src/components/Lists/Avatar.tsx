import { initials } from "@web/format";
import type { FC } from "react";

const COLORS = ["#8a6d3b", "#3f6b8a", "#3f7556", "#2f7575", "#6b5a4a", "#50607f", "#7a5478"];

/** Always the same color for the same person. */
const colorOf = (name: string) =>
  COLORS[[...name].reduce((sum, letter) => sum + letter.charCodeAt(0), 0) % COLORS.length];

/** Decorative: the name stands next to it. */
export const Avatar: FC<{ name: string; className?: string }> = ({
  name,
  className = "size-8 text-xs",
}) => (
  <span
    aria-hidden="true"
    className={`inline-flex shrink-0 items-center justify-center rounded-full font-semibold text-white ${className}`}
    style={{ backgroundColor: colorOf(name) }}
  >
    {initials(name)}
  </span>
);
