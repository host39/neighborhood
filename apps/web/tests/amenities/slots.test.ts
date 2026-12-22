import { expect, test } from "@rstest/core";
import { planSlots } from "@web/components/Amenities/slots";

const PLAN = {
  firstDay: "2026-12-30",
  lastDay: "2027-01-02",
  from: "06:00",
  to: "09:30",
  minutes: 60,
  capacity: 2,
};

test("fills every day with the slots that fit", () => {
  const slots = planSlots(PLAN);
  expect(slots).toHaveLength(4 * 3);
  expect(slots[0]).toEqual({
    startsAt: new Date(2026, 11, 30, 6).toISOString(),
    endsAt: new Date(2026, 11, 30, 7).toISOString(),
    capacity: 2,
  });
  expect(slots.at(-1)?.endsAt).toBe(new Date(2027, 0, 2, 9).toISOString());
});

test("makes nothing of a plan that is not finished", () => {
  expect(planSlots({ ...PLAN, minutes: 0 })).toEqual([]);
  expect(planSlots({ ...PLAN, lastDay: "2026-12-29" })).toEqual([]);
  expect(planSlots({ ...PLAN, lastDay: "" })).toEqual([]);
  expect(planSlots({ ...PLAN, to: "06:30" })).toEqual([]);
});
