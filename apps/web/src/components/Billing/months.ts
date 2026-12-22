import { currentMonth, formatMonth } from "@web/format";

const BEFORE = 12;
const AFTER = 3;

/** The months around now, the latest first. */
export function monthOptions(now = new Date()): { value: string; label: string }[] {
  return Array.from({ length: BEFORE + AFTER + 1 }, (_, index) => {
    const value = currentMonth(new Date(now.getFullYear(), now.getMonth() + AFTER - index, 1));
    return { value, label: formatMonth(value) };
  });
}
