import type { SlotInput } from "@neighborhood/contracts";

export type SlotPlan = {
  /** `YYYY-MM-DD`, both included. */
  firstDay: string;
  lastDay: string;
  /** `HH:MM` in the time zone of the device. */
  from: string;
  to: string;
  minutes: number;
  capacity: number;
};

const MINUTE_MS = 60_000;

/** The slots that fit between two times on every day of a plan. */
export function planSlots({
  firstDay,
  lastDay,
  from,
  to,
  minutes,
  capacity,
}: SlotPlan): SlotInput[] {
  const slots: SlotInput[] = [];
  const day = new Date(`${firstDay}T00:00`);
  const last = new Date(`${lastDay}T00:00`);
  const at = (time: string) => {
    const [hours = 0, rest = 0] = time.split(":").map(Number);
    return new Date(day.getFullYear(), day.getMonth(), day.getDate(), hours, rest).getTime();
  };
  const length = minutes * MINUTE_MS;
  while (length > 0 && day <= last) {
    for (let start = at(from); start + length <= at(to); start += length) {
      slots.push({
        startsAt: new Date(start).toISOString(),
        endsAt: new Date(start + length).toISOString(),
        capacity,
      });
    }
    day.setDate(day.getDate() + 1);
  }
  return slots;
}
