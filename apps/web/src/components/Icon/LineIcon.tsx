import type { FC } from "react";

const PATHS = {
  alert: ["M12 4 2.5 20h19z", "M12 10v4M12 17h.01"],
  archive: ["M4 4h16v5H4zM5.5 9v11h13V9M10 13h4"],
  back: ["M19 12H5M11 6l-6 6 6 6"],
  bell: ["M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15z", "M10 21h4"],
  bill: ["M6 3h12v18l-3-2-3 2-3-2-3 2z", "M9 8h6M9 12h6"],
  calendar: ["M4 5h16v15H4zM4 10h16M8 3v4M16 3v4"],
  camera: ["M4 8h3l2-3h6l2 3h3v11H4z", "M8.5 13a3.5 3.5 0 1 0 7 0 3.5 3.5 0 1 0-7 0"],
  check: ["M5 12.5 10 17 19 7"],
  chevronDown: ["M6 9l6 6 6-6"],
  close: ["M6 6l12 12M18 6 6 18"],
  copy: ["M9 9h11v11H9z", "M5 15H4V4h11v1"],
  download: ["M12 4v12M7 11l5 5 5-5M4 16v3a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-3"],
  gate: ["M5 11h14v10H5z", "M8 11V7a4 4 0 0 1 8 0v4"],
  help: [
    "M3 12a9 9 0 1 0 18 0 9 9 0 1 0-18 0",
    "M9.5 9.5a2.5 2.5 0 0 1 4.9.8c0 1.7-2.4 2.2-2.4 3.7M12 17h.01",
  ],
  home: ["M3 11 12 4l9 7v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z"],
  homes: ["M3 20V9l5-4 5 4v11zM13 11h8v9h-8M7 20v-5h2v5M17 14.5h.01M17 17h.01"],
  inbox: ["M4 13 6 5h12l2 8v6H4zM4 13h5l1 2h4l1-2h5"],
  info: ["M3 12a9 9 0 1 0 18 0 9 9 0 1 0-18 0", "M12 11v5M12 8h.01"],
  keypad: ["M3 6h18v12H3zM7 10h.01M11 10h.01M15 10h.01M8 14h8"],
  lock: ["M5 11h14v10H5z", "M8 11V7a4 4 0 0 1 8 0v4M12 15v2"],
  log: ["M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01"],
  message: ["M4 5h16v11H9l-5 4z"],
  more: ["M5 12h.01M12 12h.01M19 12h.01"],
  people: [
    "M5 8.5a3.5 3.5 0 1 0 7 0 3.5 3.5 0 1 0-7 0M2 20a6.5 6.5 0 0 1 13 0",
    "M15.5 5.3a3.5 3.5 0 0 1 0 6.4M18 14.5a6.5 6.5 0 0 1 4 5.5",
  ],
  person: ["M8 8a4 4 0 1 0 8 0 4 4 0 1 0-8 0", "M4 21a8 8 0 0 1 16 0"],
  phone: [
    "M5 4h4l1.5 5L8 10.5a12 12 0 0 0 5.5 5.5L15 13.5l5 1.5v4a1 1 0 0 1-1 1A15 15 0 0 1 4 5a1 1 0 0 1 1-1z",
  ],
  plus: ["M12 5v14M5 12h14"],
  post: ["M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z", "M14 3v5h5M9 13h6M9 17h6"],
  refresh: ["M20 11a8 8 0 0 0-14.5-4.5L4 8M4 4v4h4M4 13a8 8 0 0 0 14.5 4.5L20 16M20 20v-4h-4"],
  search: ["M4.5 11a6.5 6.5 0 1 0 13 0 6.5 6.5 0 1 0-13 0", "M16 16l4 4"],
  send: ["M5 12h14M13 6l6 6-6 6"],
  settings: [
    "M4 7h9M17 7h3M4 17h3M11 17h9",
    "M13 7a2 2 0 1 0 4 0 2 2 0 1 0-4 0M7 17a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
  ],
  signOut: ["M15 4h4a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1h-4M10 17l5-5-5-5M15 12H4"],
  sparkle: ["M11 4l1.8 5.2L18 11l-5.2 1.8L11 18l-1.8-5.2L4 11l5.2-1.8z", "M18.5 16v4M16.5 18h4"],
  trash: ["M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5"],
};

export type LineIconName = keyof typeof PATHS;

type LineIconProps = {
  name: LineIconName;
  className?: string;
};

/** Decorative: the control around it carries the name. */
export const LineIcon: FC<LineIconProps> = ({ name, className = "size-[18px]" }) => (
  <svg
    viewBox="0 0 24 24"
    className={`shrink-0 ${className}`}
    fill="none"
    stroke="currentColor"
    strokeWidth={name === "more" ? 3.2 : 1.8}
    strokeLinecap="round"
    strokeLinejoin="round"
    aria-hidden="true"
  >
    {PATHS[name].map((shape) => (
      <path key={shape} d={shape} />
    ))}
  </svg>
);
