import type { FC, ReactNode } from "react";

export type Tone = "good" | "waiting" | "bad" | "plain";

const TONES: Record<Tone, string> = {
  good: "bg-accent-soft text-accent-ink",
  waiting: "bg-warning-soft text-warning",
  bad: "bg-danger-soft text-danger",
  plain: "border border-line text-muted",
};

export const Pill: FC<{ tone: Tone; children: ReactNode }> = ({ tone, children }) => (
  <span className={`pill ${TONES[tone]}`}>{children}</span>
);
