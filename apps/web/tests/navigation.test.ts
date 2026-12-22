import { expect, test } from "@rstest/core";
import { destinations } from "@web/components/Shell/navigation";
import path from "@web/routes/path";

const nobody = { isAdministrator: false, isGate: false, isResident: false };
const places = (role: Partial<typeof nobody>) =>
  destinations({ ...nobody, ...role }).map(({ to }) => to);

test("shows each role only its own pages", () => {
  const resident = places({ isResident: true });
  expect(resident).toContain(path.passes);
  expect(resident).not.toContain(path.households);
  expect(resident).not.toContain(path.gate);
  expect(places({ isGate: true })).toEqual([path.home, path.checkPass, path.gate]);
  expect(places({ isAdministrator: true })).not.toContain(path.passes);
  expect(places({ isAdministrator: true, isResident: true })).toContain(path.passes);
});

test("fits the bar of a phone", () => {
  for (const role of [{ isResident: true }, { isGate: true }, { isAdministrator: true }]) {
    const tabs = destinations({ ...nobody, ...role }).filter(({ tab }) => tab);
    expect(tabs.length).toBeLessThanOrEqual(5);
  }
});
