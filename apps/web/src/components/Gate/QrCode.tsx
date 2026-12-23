import type { FC } from "react";
import { encode } from "uqr";

/** `text` as a QR code, always dark on white so that every camera reads it. */
export const QrCode: FC<{ text: string; label: string; className: string }> = ({
  text,
  label,
  className,
}) => {
  const { data, size } = encode(text, { border: 4 });
  const cells = data.flatMap((row, y) =>
    row.flatMap((isDark, x) => (isDark ? [`M${x} ${y}h1v1h-1z`] : []))
  );
  return (
    <svg
      viewBox={`0 0 ${size} ${size}`}
      role="img"
      aria-label={label}
      shapeRendering="crispEdges"
      className={`rounded-lg bg-white ${className}`}
    >
      <path d={cells.join("")} fill="black" />
    </svg>
  );
};
