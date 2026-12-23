import { expect, test } from "@rstest/core";
import { destinations } from "@web/components/Shell/navigation";
import path from "@web/routes/path";

const nobody = {
  isAdministrator: false,
  isOnCommittee: false,
  isMaintenance: false,
  isGate: false,
  isResident: false,
};
const ADMINISTRATOR = { isAdministrator: true, isOnCommittee: true };
const places = (role: Partial<typeof nobody>) =>
  destinations({ ...nobody, ...role }).map(({ to }) => to);

test("shows each role only its own pages", () => {
  const resident = places({ isResident: true });
  expect(resident).toContain(path.passes);
  expect(resident).not.toContain(path.households);
  expect(resident).not.toContain(path.gate);
  expect(places({ isGate: true })).toEqual([path.home, path.checkPass, path.expected, path.gate]);
  expect(places(ADMINISTRATOR)).not.toContain(path.passes);
  expect(places({ ...ADMINISTRATOR, isResident: true })).toContain(path.passes);
  const committee = places({ isOnCommittee: true });
  expect(committee).toContain(path.bills);
  expect(committee).not.toContain(path.accounts);
  expect(committee).not.toContain(path.passes);
  expect(places({ isMaintenance: true })).toEqual([path.help]);
});

test("fits the bar of a phone", () => {
  for (const role of [
    { isResident: true },
    { isGate: true },
    ADMINISTRATOR,
    { isOnCommittee: true, isResident: true },
  ]) {
    const tabs = destinations({ ...nobody, ...role }).filter(({ tab }) => tab);
    expect(tabs.length).toBeLessThanOrEqual(5);
  }
});
