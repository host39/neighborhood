import { expect, test } from "@rstest/core";
import { matchShortcut, shortcutGroups } from "@web/components/Shortcuts/shortcuts";
import path from "@web/routes/path";

const administrator = shortcutGroups({
  hasAssistant: true,
  isOnCommittee: true,
  isAdministrator: true,
  places: [path.home, path.gate, path.bills, path.help, path.posts],
});
const maintenance = shortcutGroups({
  hasAssistant: false,
  isOnCommittee: false,
  isAdministrator: false,
  places: [path.help],
});
const stroke = (key: string, more = {}) => ({
  key,
  ctrlKey: false,
  metaKey: false,
  altKey: false,
  ...more,
});

test("reads single keys, sequences and Control", () => {
  const match = (key: string, more = {}, pending?: string) =>
    matchShortcut(administrator, stroke(key, more), pending);
  expect(match("k", { ctrlKey: true })).toEqual({ command: { open: "search" } });
  expect(match("k", { metaKey: true })).toEqual({ command: { open: "search" } });
  expect(match("k")).toEqual({ command: { step: -1 } });
  expect(match("g")).toEqual({ pending: "G" });
  expect(match("g", {}, "G")).toEqual({ command: { go: path.gate } });
  expect(match("b", {}, "G")).toEqual({ command: { go: path.bills } });
  expect(match("p", { ctrlKey: true })).toEqual({});
  expect(match("p", { altKey: true })).toEqual({});
  expect(match("z", {}, "G")).toEqual({});
});

test("offers each person only what they can do", () => {
  const labels = maintenance.flatMap(({ shortcuts }) => shortcuts.map(({ label }) => label));
  expect(labels).toEqual(["Search", "Keyboard Shortcuts", "Help Desk", "Next Row", "Previous Row"]);
  expect(matchShortcut(maintenance, stroke("j", { ctrlKey: true }))).toEqual({});
  expect(matchShortcut(maintenance, stroke("r"))).toEqual({});
});
