import icon from "@web/assets/images/neighborhood-icon.svg";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { PostDialog } from "@web/components/Posts/PostDialog";
import { SearchDialog, type SearchTab } from "@web/components/Search/SearchDialog";
import { useAssistant } from "@web/components/Search/useAssistant";
import { AccountMenu } from "@web/components/Shell/AccountMenu";
import { GateAlert } from "@web/components/Shell/GateAlert";
import { destinations } from "@web/components/Shell/navigation";
import { useCounts } from "@web/components/Shell/useCounts";
import { Keys } from "@web/components/Shortcuts/Keys";
import { ShortcutsDialog } from "@web/components/Shortcuts/ShortcutsDialog";
import { shortcutGroups } from "@web/components/Shortcuts/shortcuts";
import { useShortcuts } from "@web/components/Shortcuts/useShortcuts";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import { type FC, type ReactNode, useState } from "react";
import { Link, NavLink, useNavigate } from "react-router-dom";

const Brand: FC = () => (
  <Link to={path.home} className="flex min-w-0 items-center gap-2.5 text-base font-semibold">
    <img src={icon} alt="" className="size-7" />
    Neighborhood
  </Link>
);

const Count: FC<{ value?: number }> = ({ value }) =>
  value ? (
    <span className="ml-auto min-w-5 rounded-full bg-accent px-1.5 text-center text-xs font-semibold text-on-accent">
      {value}
      <span className="sr-only"> Unread</span>
    </span>
  ) : null;

const Bell: FC<{ unread: number }> = ({ unread }) => (
  <NavLink
    to={path.notifications}
    aria-label={unread ? `Notifications, ${unread} Unread` : "Notifications"}
    className="relative flex size-11 items-center justify-center rounded-md hover:bg-hover md:size-8"
  >
    <LineIcon name="bell" />
    {unread > 0 && (
      <span className="absolute top-2 right-2 size-2.5 rounded-full bg-accent md:top-0.5 md:right-0.5" />
    )}
  </NavLink>
);

/** The navigation around every page: at the side, and at the bottom of a phone. */
export const AppShell: FC<{ children: ReactNode }> = ({ children }) => {
  const session = useSession();
  const counts = useCounts();
  const places = destinations(session);
  const unread = counts[path.notifications] ?? 0;
  const navigate = useNavigate();
  const assistant = useAssistant();
  const [dialog, setDialog] = useState<SearchTab | "post" | "shortcuts">();
  const close = () => setDialog(undefined);
  const groups = shortcutGroups({ ...session, places: places.map(({ to }) => to) });
  useShortcuts(groups, (command) => {
    if ("go" in command) {
      navigate(command.go);
    } else {
      setDialog(command.open);
    }
  });

  return (
    <div className="flex min-h-dvh">
      <div className="sticky top-0 flex h-dvh w-60 shrink-0 flex-col border-r border-line bg-side p-3 max-md:hidden">
        <div className="mb-4 flex items-center justify-between px-1.5 pt-1">
          <Brand />
          <Bell unread={unread} />
        </div>
        <button
          type="button"
          aria-keyshortcuts="Control+K"
          className="mb-3 flex h-8 shrink-0 items-center gap-2 rounded-md border border-line bg-surface px-2.5 text-[13px] text-muted hover:border-muted"
          onClick={() => setDialog("search")}
        >
          <LineIcon name="search" className="size-4" />
          <span className="flex-1 text-left">Search</span>
          <Keys keys={["Ctrl", "K"]} />
        </button>
        <nav aria-label="Pages" className="flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto">
          {places.map(({ to, label, icon: name }) => (
            <NavLink
              key={to}
              to={to}
              end={to === path.home || to === path.gate}
              className={({ isActive }) => `nav-item ${isActive ? "nav-item-active" : ""}`}
            >
              <LineIcon name={name} className="size-4" />
              {label}
              <Count value={counts[to]} />
            </NavLink>
          ))}
        </nav>
        <div className="border-t border-line pt-2">
          <AccountMenu isWide onShortcuts={() => setDialog("shortcuts")} />
        </div>
      </div>

      <div className="flex min-w-0 flex-1 flex-col pb-[calc(4rem+env(safe-area-inset-bottom))] md:pb-0">
        <header className="flex h-14 items-center justify-between border-b border-line bg-side px-4 md:hidden">
          <Brand />
          <div className="-mr-2 flex">
            <button
              type="button"
              aria-label="Search"
              className="flex size-11 items-center justify-center rounded-md hover:bg-hover"
              onClick={() => setDialog("search")}
            >
              <LineIcon name="search" />
            </button>
            <Bell unread={unread} />
            <AccountMenu more={places.filter(({ tab }) => !tab)} />
          </div>
        </header>
        <main className="flex min-w-0 flex-1 flex-col">
          {session.isResident && <GateAlert />}
          {children}
        </main>
      </div>

      <nav
        aria-label="Main Pages"
        className="fixed inset-x-0 bottom-0 z-20 flex border-t border-line bg-side pb-[env(safe-area-inset-bottom)] md:hidden"
      >
        {places
          .filter(({ tab }) => tab)
          .map(({ to, tab, icon: name }) => (
            <NavLink
              key={to}
              to={to}
              end={to === path.home || to === path.gate}
              className={({ isActive }) =>
                `relative flex h-16 flex-1 flex-col items-center justify-center gap-1 text-xs font-medium ${
                  isActive ? "text-accent" : "text-muted"
                }`
              }
            >
              <LineIcon name={name} className="size-5" />
              {tab}
              {(counts[to] ?? 0) > 0 && (
                <span className="absolute top-2.5 left-[calc(50%+8px)] size-2.5 rounded-full bg-accent">
                  <span className="sr-only">Unread</span>
                </span>
              )}
            </NavLink>
          ))}
      </nav>
      {(dialog === "search" || dialog === "assistant") && (
        <SearchDialog
          assistant={session.hasAssistant ? assistant : undefined}
          initialTab={dialog}
          onClose={close}
        />
      )}
      {dialog === "post" && <PostDialog onClose={close} />}
      {dialog === "shortcuts" && <ShortcutsDialog groups={groups} onClose={close} />}
    </div>
  );
};
