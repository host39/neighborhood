import { useEffect, useState } from "react";

const MINUTE_MS = 60_000;

/** Counts the minutes while `isOn`, for records that end by themselves. */
export function useMinutes(isOn: boolean): number {
  const [minutes, setMinutes] = useState(0);
  useEffect(() => {
    if (!isOn) {
      return;
    }
    const timer = setInterval(() => setMinutes((current) => current + 1), MINUTE_MS);
    return () => clearInterval(timer);
  }, [isOn]);
  return minutes;
}
