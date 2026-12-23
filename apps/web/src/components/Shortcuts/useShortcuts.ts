import {
  type Command,
  matchShortcut,
  type ShortcutGroup,
} from "@web/components/Shortcuts/shortcuts";
import { useEffect, useRef } from "react";

const SEQUENCE_MS = 1500;
const TYPING = "input, textarea, select, [contenteditable]";

const isVisible = (element: HTMLElement) => element.checkVisibility();

/** Moves the focus to the next or previous of the links `selector` finds in `root`. */
export function stepFocus(root: ParentNode, selector: string, step: 1 | -1) {
  const links = [...root.querySelectorAll<HTMLElement>(selector)].filter(isVisible);
  const at = links.indexOf(document.activeElement as HTMLElement);
  const next = at < 0 ? 0 : Math.min(Math.max(at + step, 0), links.length - 1);
  links[next]?.focus();
}

function press(key: string) {
  const controls = document.querySelectorAll<HTMLButtonElement | HTMLSelectElement>(
    `main [data-shortcut="${key}"]:enabled`
  );
  const control = [...controls].find(isVisible);
  if (control instanceof HTMLSelectElement) {
    control.focus();
  } else {
    control?.click();
  }
}

type ShellCommand = Extract<Command, { open: string } | { go: string }>;

/** Somebody writes, or works in a dialog. */
function isBusy({ target, ctrlKey, metaKey }: KeyboardEvent): boolean {
  const isTyping = !ctrlKey && !metaKey && target instanceof Element && target.closest(TYPING);
  return Boolean(isTyping || document.querySelector("dialog[open]"));
}

function execute(command: Command, run: (command: ShellCommand) => void) {
  if ("step" in command) {
    stepFocus(document, "main a[data-row]", command.step);
  } else if ("press" in command) {
    press(command.press);
  } else {
    run(command);
  }
}

/** Listens for the keys of `groups`, except while somebody types or a dialog is open. */
export function useShortcuts(groups: ShortcutGroup[], run: (command: ShellCommand) => void) {
  const latest = useRef({ groups, run });
  latest.current = { groups, run };

  useEffect(() => {
    let pending: { key: string; until: number } | undefined;
    const onKeyDown = (event: KeyboardEvent) => {
      const waiting = pending && Date.now() < pending.until ? pending.key : undefined;
      pending = undefined;
      if (event.defaultPrevented || isBusy(event)) {
        return;
      }
      const match = matchShortcut(latest.current.groups, event, waiting);
      if (match.pending) {
        pending = { key: match.pending, until: Date.now() + SEQUENCE_MS };
      }
      if (match.command) {
        event.preventDefault();
        execute(match.command, latest.current.run);
      }
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, []);
}
