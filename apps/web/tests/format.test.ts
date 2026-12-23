import type { PassResponse } from "@neighborhood/contracts";
import { describe, expect, test } from "@rstest/core";
import {
  formatCode,
  formatDate,
  formatDay,
  formatMoney,
  formatParty,
  formatWait,
  formatWeekly,
  initials,
  moneyInput,
  parseMoney,
  passState,
  requestLabel,
} from "@web/format";

const NOW = new Date(2026, 11, 22, 12, 0);

const PASS: PassResponse = {
  id: "0",
  householdId: "0",
  householdLabel: "B-204",
  createdBy: null,
  kind: "guest",
  visitorName: "Meera",
  people: 1,
  vehicle: null,
  code: "ABCD2345",
  validFrom: new Date(2026, 11, 22, 10, 0).toISOString(),
  validUntil: new Date(2026, 11, 22, 18, 0).toISOString(),
  weekly: null,
  createdAt: new Date(2026, 11, 21).toISOString(),
  revokedAt: null,
  usedAt: null,
};

test("says who answered for a visitor", () => {
  expect(requestLabel({ status: "approved", answeredAs: "tenant" })).toBe("Approved by Tenant");
  expect(requestLabel({ status: "left_at_gate", answeredAs: "owner" })).toBe("Left at Gate");
  expect(requestLabel({ status: "pending", answeredAs: null })).toBe("Waiting");
});

test("counts the visitors and the wait", () => {
  expect(formatParty("Meera", 1)).toBe("Meera");
  expect(formatParty("Meera", 3)).toBe("Meera and 2 More");
  expect(formatWait(NOW.toISOString(), NOW.getTime() + 108_000)).toBe("1:48");
  expect(formatWait(NOW.toISOString(), NOW.getTime() - 5_000)).toBe("0:00");
});

describe("money", () => {
  test("reads what people type in the smallest unit", () => {
    expect(parseMoney("3.50", "INR")).toBe(350);
    expect(parseMoney("3,5", "EUR")).toBe(350);
    expect(parseMoney("1.10", "USD")).toBe(110);
    expect(parseMoney("500", "JPY")).toBe(500);
  });

  test("writes back what people typed", () => {
    expect(moneyInput(350, "INR")).toBe("3.50");
    expect(moneyInput(20_000, "INR")).toBe("200");
    expect(moneyInput(500, "JPY")).toBe("500");
  });

  test("refuses what is no price", () => {
    for (const text of ["", "0", "-3", "3.505", "1,000.00", "abc"]) {
      expect(parseMoney(text, "INR")).toBeUndefined();
    }
    expect(parseMoney("3", "RUPEE")).toBeUndefined();
  });

  test("shows as many digits as the currency has", () => {
    expect(formatMoney(351_000, "USD")).toContain("3,510.00");
    expect(formatMoney(500, "JPY")).toContain("500");
  });
});

test("names the days around today", () => {
  expect(formatDay(new Date(2026, 11, 22, 0, 1), NOW)).toBe("Today");
  expect(formatDay(new Date(2026, 11, 21, 23, 59), NOW)).toBe("Yesterday");
  expect(formatDay(new Date(2026, 11, 23), NOW)).toBe("Tomorrow");
  expect(formatDay(new Date(2025, 11, 22), NOW)).toContain("2025");
});

test("tells what a pass is good for", () => {
  const past = new Date(2026, 11, 20).toISOString();
  const later = new Date(2026, 11, 22, 15, 0).toISOString();
  const weekly = { days: ["monday" as const], from: "07:00", to: "09:00" };
  expect(passState(PASS, NOW)).toBe("active");
  expect(passState({ ...PASS, usedAt: past }, NOW)).toBe("used");
  expect(passState({ ...PASS, usedAt: past, weekly }, NOW)).toBe("active");
  expect(passState({ ...PASS, validFrom: later }, NOW)).toBe("upcoming");
  expect(passState({ ...PASS, validUntil: past }, NOW)).toBe("expired");
  expect(passState({ ...PASS, revokedAt: past }, NOW)).toBe("cancelled");
});

test("writes codes, hours and initials", () => {
  expect(formatCode("ABCD2345")).toBe("ABCD-2345");
  expect(formatWeekly({ days: ["wednesday", "monday"], from: "07:00:00", to: "09:30:00" })).toMatch(
    /^Mon, Wed, 0?7:00.* to 0?9:30/
  );
  expect(initials("Priya Anne Shah")).toBe("PS");
  expect(initials("Priya")).toBe("P");
});

test("keeps a day without a time on that day", () => {
  expect(formatDate("2026-12-22", NOW)).toBe("Today");
  expect(formatDate("2026-12-23", NOW)).toBe("Tomorrow");
});
