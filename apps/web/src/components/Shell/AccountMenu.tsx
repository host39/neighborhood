import { LineIcon } from "@web/components/Icon/LineIcon";
import { Avatar } from "@web/components/Lists/Avatar";
import { Menu } from "@web/components/Menu/Menu";
import { MenuItem } from "@web/components/Menu/MenuItem";
import type { Destination } from "@web/components/Shell/navigation";
import path from "@web/routes/path";
import { type Session, useSession } from "@web/session/context";
import type { FC } from "react";
import { useNavigate } from "react-router-dom";

function place({ homes, isAdministrator, isOnCommittee, isMaintenance, isGate }: Session): string {
  if (isAdministrator) {
    return "Administrator";
  }
  if (isGate) {
    return "Gate Staff";
  }
  const duty = isOnCommittee ? ["Committee"] : isMaintenance ? ["Maintenance"] : [];
  return [...duty, ...homes.map((home) => home.label)].join(", ");
}

type AccountMenuProps = {
  /** The pages that are not on the bar of a phone. */
  more?: Destination[];
  /** Shows the name too, at the bottom of the side bar. */
  isWide?: boolean;
  /** Shows the keyboard shortcuts, where there is a keyboard. */
  onShortcuts?: () => void;
};

export const AccountMenu: FC<AccountMenuProps> = ({ more = [], isWide = false, onShortcuts }) => {
  const session = useSession();
  const navigate = useNavigate();
  const { displayName } = session.user;
  return (
    <Menu
      label="Account"
      side={isWide ? "above" : "below"}
      triggerClassName={
        isWide
          ? "flex w-full items-center gap-2.5 rounded-md p-1.5 text-left hover:bg-hover"
          : "flex size-11 items-center justify-center rounded-md hover:bg-hover"
      }
      trigger={
        <>
          <Avatar name={displayName} />
          {isWide && (
            <>
              <span className="min-w-0 flex-1">
                <span className="block truncate text-[13px] font-medium">{displayName}</span>
                <span className="block truncate text-xs text-muted">{place(session)}</span>
              </span>
              <LineIcon name="more" className="size-4" />
            </>
          )}
        </>
      }
    >
      {more.map(({ to, label, icon }) => (
        <MenuItem key={to} icon={icon} onSelect={() => navigate(to)}>
          {label}
        </MenuItem>
      ))}
      <MenuItem icon="settings" onSelect={() => navigate(path.settings)}>
        Settings
      </MenuItem>
      {onShortcuts && (
        <MenuItem icon="keypad" onSelect={onShortcuts}>
          Keyboard Shortcuts
        </MenuItem>
      )}
      <MenuItem icon="signOut" isDanger onSelect={session.signOut}>
        Sign Out
      </MenuItem>
    </Menu>
  );
};
