import type { NeighborResponse } from "@neighborhood/contracts";
import { setBlocked, setFollowed } from "@web/api/routes/community";
import Button from "@web/components/Button/Button";
import { Chat } from "@web/components/Chat/Chat";
import { MessagesGate } from "@web/components/Encryption/MessagesGate";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Avatar } from "@web/components/Lists/Avatar";
import { Menu } from "@web/components/Menu/Menu";
import { MenuItem } from "@web/components/Menu/MenuItem";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

type NeighborPanelProps = {
  userId: string;
  name: string;
  /** Absent for somebody who moved out. Their messages stay. */
  neighbor?: NeighborResponse;
  onChanged: () => void;
};

export const NeighborPanel: FC<NeighborPanelProps> = ({ userId, name, neighbor, onChanged }) => {
  const { isResident } = useSession();
  const [isBlocking, setIsBlocking] = useState(false);
  const { error, run } = useAction();

  const change = async (task: () => Promise<void>) => {
    await run(task);
    onChanged();
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3 max-lg:h-[calc(100dvh-13.5rem)] max-lg:flex-none">
      <PageTitle page="Directory" />
      <div className="flex items-center gap-3">
        <Avatar name={name} className="size-10 text-sm" />
        <div className="min-w-0 flex-1">
          <h2 className="text-lg font-semibold break-words">{name}</h2>
          <p className="text-xs text-muted">
            {neighbor ? neighbor.households.join(", ") : "Does not live here any more"}
          </p>
        </div>
        {neighbor?.phone && (
          <a
            href={`tel:${neighbor.phone.replaceAll(" ", "")}`}
            aria-label={`Call ${name}`}
            className="flex size-11 items-center justify-center rounded-md border border-line hover:border-muted sm:size-8"
          >
            <LineIcon name="phone" className="size-4" />
          </a>
        )}
        {neighbor && isResident && (
          <Menu
            label="More"
            trigger={<LineIcon name="more" className="size-4" />}
            triggerClassName="flex size-11 items-center justify-center rounded-md border border-line hover:border-muted sm:size-8"
          >
            <MenuItem
              icon="bell"
              onSelect={() => change(() => setFollowed(userId, !neighbor.followed))}
            >
              {neighbor.followed ? "Stop Telling Me of Their Posts" : "Tell Me of Their Posts"}
            </MenuItem>
            <MenuItem
              icon="close"
              isDanger
              onSelect={() =>
                neighbor.blocked ? change(() => setBlocked(userId, false)) : setIsBlocking(true)
              }
            >
              {neighbor.blocked ? "Unblock" : "Block"}
            </MenuItem>
          </Menu>
        )}
      </div>
      {error && <Notice tone="error">{error}</Notice>}
      {neighbor?.blocked && (
        <Notice
          tone="warning"
          actions={
            <Button variant="secondary" onClick={() => change(() => setBlocked(userId, false))}>
              Unblock
            </Button>
          }
        >
          You blocked {name}. Neither of you can write.
        </Notice>
      )}
      {neighbor && isResident && !neighbor.blocked && !neighbor.acceptsMessages && (
        <Notice tone="info">{name} does not take messages.</Notice>
      )}
      {isResident && (
        <MessagesGate>
          <Chat userId={userId} name={name} accepts={canWrite(neighbor)} />
        </MessagesGate>
      )}
      {isBlocking && (
        <FormDialog
          title={`Block ${name}?`}
          action="Block"
          isDanger
          onSubmit={async () => {
            await setBlocked(userId, true);
            onChanged();
          }}
          onClose={() => setIsBlocking(false)}
        >
          <p>
            They cannot write to you or see your phone number, and they notice when they try to
            write. To report them, open a help desk ticket and copy the messages into it.
          </p>
        </FormDialog>
      )}
    </div>
  );
};

const canWrite = (neighbor?: NeighborResponse) =>
  neighbor ? neighbor.acceptsMessages && !neighbor.blocked : false;
