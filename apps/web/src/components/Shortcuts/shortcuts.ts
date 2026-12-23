import path from "@web/routes/path";

export type Command =
  /** Something the shell opens. */
  | { open: "search" | "assistant" | "post" | "shortcuts" }
  | { go: string }
  /** Moves the focus along the rows of a list. */
  | { step: 1 | -1 }
  /** Uses the control on the page that carries `data-shortcut` with this key. */
  | { press: string };

export type Shortcut = {
  label: string;
  /** Pressed one after the other, or together when the first is `Ctrl`. */
  keys: string[];
  command: Command;
};

export type ShortcutGroup = { title: string; shortcuts: Shortcut[] };

type Reach = {
  hasAssistant: boolean;
  isOnCommittee: boolean;
  isAdministrator: boolean;
  /** Where this person can go. */
  places: string[];
};

const when = (isOffered: boolean, shortcut: Shortcut): Shortcut[] => (isOffered ? [shortcut] : []);

/** The shortcuts of this person, the way the page about them lists them. */
export function shortcutGroups({
  hasAssistant,
  isOnCommittee,
  isAdministrator,
  places,
}: Reach): ShortcutGroup[] {
  const destinations = [
    { label: "Home", key: "H", to: path.home },
    { label: "Gate", key: "G", to: places.includes(path.gate) ? path.gate : path.passes },
    { label: "Billing", key: "B", to: path.bills },
    { label: "Help Desk", key: "D", to: path.help },
  ].filter(({ to }) => places.includes(to));
  const groups: ShortcutGroup[] = [
    {
      title: "General",
      shortcuts: [
        { label: "Search", keys: ["Ctrl", "K"], command: { open: "search" } },
        ...when(hasAssistant, {
          label: "Ask AI",
          keys: ["Ctrl", "J"],
          command: { open: "assistant" },
        }),
        ...when(places.includes(path.posts), {
          label: "New Post",
          keys: ["P"],
          command: { open: "post" },
        }),
        { label: "Keyboard Shortcuts", keys: ["?"], command: { open: "shortcuts" } },
      ],
    },
    {
      title: "Go To",
      shortcuts: destinations.map(({ label, key, to }) => ({
        label,
        keys: ["G", key],
        command: { go: to },
      })),
    },
    {
      title: "Lists",
      shortcuts: [
        { label: "Next Row", keys: ["J"], command: { step: 1 } },
        { label: "Previous Row", keys: ["K"], command: { step: -1 } },
      ],
    },
    {
      title: "Billing and Tickets",
      shortcuts: [
        ...when(isAdministrator, { label: "Mark as Paid", keys: ["R"], command: { press: "r" } }),
        ...when(isAdministrator, { label: "Send Reminder", keys: ["M"], command: { press: "m" } }),
        ...when(isOnCommittee, { label: "Assign Ticket", keys: ["A"], command: { press: "a" } }),
        ...when(isOnCommittee, { label: "Mark Resolved", keys: ["E"], command: { press: "e" } }),
      ],
    },
  ];
  return groups.filter(({ shortcuts }) => shortcuts.length > 0);
}

type Stroke = Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey">;

export type Match = {
  command?: Command;
  /** The first key of a sequence that waits for its second. */
  pending?: string;
};

/** What a key means after `pending`. Command stands in for Control on a Mac. */
export function matchShortcut(
  groups: ShortcutGroup[],
  { key, ctrlKey, metaKey, altKey }: Stroke,
  pending?: string
): Match {
  if (altKey) {
    return {};
  }
  const pressed = key.toUpperCase();
  const first = ctrlKey || metaKey ? "Ctrl" : pending;
  const wanted = first ? [first, pressed] : [pressed];
  const all = groups.flatMap(({ shortcuts }) => shortcuts);
  const found = all.find(
    ({ keys }) => keys.length === wanted.length && keys.every((each, at) => each === wanted[at])
  );
  if (found) {
    return { command: found.command };
  }
  const isStart = !first && all.some(({ keys }) => keys.length > 1 && keys[0] === pressed);
  return isStart ? { pending: pressed } : {};
}
