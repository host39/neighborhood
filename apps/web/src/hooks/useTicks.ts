import { useEffect, useState } from "react";

export const SECOND_MS = 1_000;
export const MINUTE_MS = 60_000;

/** Counts while `isOn`, for records that change by themselves with time. */
export function useTicks(isOn: boolean, every: number): number {
  const [ticks, setTicks] = useState(0);
  useEffect(() => {
    if (!isOn) {
      return;
    }
    const timer = setInterval(() => setTicks((current) => current + 1), every);
    return () => clearInterval(timer);
  }, [isOn, every]);
  return ticks;
}
