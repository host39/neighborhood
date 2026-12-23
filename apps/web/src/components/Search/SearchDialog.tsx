import Button from "@web/components/Button/Button";
import { LineIcon, type LineIconName } from "@web/components/Icon/LineIcon";
import { AskPanel } from "@web/components/Search/AskPanel";
import { SearchResults } from "@web/components/Search/SearchResults";
import type { Assistant } from "@web/components/Search/useAssistant";
import { stepFocus } from "@web/components/Shortcuts/useShortcuts";
import { type FC, type KeyboardEvent, useEffect, useRef, useState } from "react";

export type SearchTab = "search" | "assistant";

const TABS: { id: SearchTab; label: string; icon: LineIconName }[] = [
  { id: "search", label: "Search", icon: "search" },
  { id: "assistant", label: "Ask AI", icon: "sparkle" },
];

const TAB_KEYS: Record<string, SearchTab | undefined> = { k: "search", j: "assistant" };

type SearchDialogProps = {
  /** Absent for people who may not ask. */
  assistant?: Assistant;
  initialTab: SearchTab;
  onClose: () => void;
};

/** One search over everything, and questions for administrators. */
export const SearchDialog: FC<SearchDialogProps> = ({ assistant, initialTab, onClose }) => {
  const dialog = useRef<HTMLDialogElement>(null);
  const [tab, setTab] = useState(initialTab);
  const [query, setQuery] = useState("");

  useEffect(() => {
    const element = dialog.current;
    element?.showModal();
    return () => element?.close();
  }, []);

  // biome-ignore lint/correctness/useExhaustiveDependencies: each tab has its own first field.
  useEffect(() => {
    dialog.current?.querySelector<HTMLElement>("[data-focus]")?.focus();
  }, [tab]);

  const step = (event: KeyboardEvent, by: 1 | -1) => {
    if (tab === "search" && dialog.current) {
      event.preventDefault();
      stepFocus(dialog.current, "input, a[data-row]", by);
    }
  };
  const onKeyDown = (event: KeyboardEvent) => {
    const wanted = event.ctrlKey || event.metaKey ? TAB_KEYS[event.key] : undefined;
    if (wanted === "search" || (wanted && assistant)) {
      event.preventDefault();
      setTab(wanted);
    } else if (event.key === "ArrowDown") {
      step(event, 1);
    } else if (event.key === "ArrowUp") {
      step(event, -1);
    }
  };

  return (
    <dialog
      ref={dialog}
      aria-label={tab === "search" ? "Search" : "Ask AI"}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onClick={(event) => {
        if (event.target === dialog.current) {
          onClose();
        }
      }}
      onKeyDown={onKeyDown}
      className="mx-auto mt-0 w-full max-w-[640px] overflow-hidden rounded-b-xl bg-surface text-ink shadow-[0_18px_48px_rgb(0_0_0/0.28)] sm:mt-[10vh] sm:rounded-xl max-sm:max-w-none"
    >
      <div className="flex max-h-[80dvh] flex-col">
        <div className="flex items-center gap-2 border-b border-line px-4 pt-2">
          {assistant ? (
            <div role="tablist" aria-label="Find" className="flex flex-1 gap-4">
              {TABS.map(({ id, label, icon }) => (
                <button
                  key={id}
                  type="button"
                  role="tab"
                  aria-selected={tab === id}
                  className={`-mb-px flex h-11 items-center gap-1.5 border-b-2 text-[13px] font-medium ${
                    tab === id ? "border-accent" : "border-transparent text-muted"
                  }`}
                  onClick={() => setTab(id)}
                >
                  <LineIcon name={icon} className="size-4" />
                  {label}
                </button>
              ))}
            </div>
          ) : (
            <h2 className="flex h-11 flex-1 items-center text-base font-semibold">Search</h2>
          )}
          <Button variant="icon" aria-label="Close" onClick={onClose}>
            <LineIcon name="close" />
          </Button>
        </div>
        {tab === "assistant" && assistant ? (
          <AskPanel assistant={assistant} />
        ) : (
          <>
            <form
              className="px-4 pt-3"
              onSubmit={(event) => {
                event.preventDefault();
                dialog.current?.querySelector<HTMLElement>("a[data-row]")?.click();
              }}
            >
              <input
                type="search"
                aria-label="Search"
                placeholder="A name, home, ticket or post"
                data-focus
                maxLength={100}
                className="field-input w-full"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
              />
            </form>
            <div className="min-h-0 overflow-y-auto px-4 pt-3 pb-3">
              <SearchResults query={query} onOpen={onClose} />
            </div>
          </>
        )}
      </div>
    </dialog>
  );
};
