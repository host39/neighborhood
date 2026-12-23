import { fetchWatchList, removeFromWatchList } from "@web/api/routes/gate-desk";
import Button from "@web/components/Button/Button";
import { WatchDialog } from "@web/components/Gate/WatchDialog";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Row } from "@web/components/Lists/Row";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { touch, useLive } from "@web/live/events";
import { type FC, useState } from "react";

export const WatchList: FC = () => {
  const list = useRemote("watch-list", fetchWatchList, useLive("visitors"));
  const [isAdding, setIsAdding] = useState(false);
  const { isRunning, error, run } = useAction();
  return (
    <>
      <p className="text-muted">
        The gate is warned about these people and still asks the resident as always.
      </p>
      <RemoteView remote={list}>
        {(entries) =>
          entries.length === 0 ? (
            <EmptyState title="Nobody on the Watch List" />
          ) : (
            <ul className="divide-y divide-line">
              {entries.map((entry) => (
                <Row
                  key={entry.id}
                  title={entry.name}
                  detail={[entry.phone, entry.reason].filter(Boolean).join(", ")}
                  end={
                    <Button
                      variant="icon"
                      aria-label={`Remove ${entry.name}`}
                      disabled={isRunning}
                      onClick={async () => {
                        await run(() => removeFromWatchList(entry.id));
                        touch("visitors");
                      }}
                    >
                      <LineIcon name="trash" className="size-4" />
                    </Button>
                  }
                />
              ))}
            </ul>
          )
        }
      </RemoteView>
      {error && <Notice tone="error">{error}</Notice>}
      <Button variant="secondary" className="self-start" onClick={() => setIsAdding(true)}>
        Add Somebody
      </Button>
      {isAdding && <WatchDialog onClose={() => setIsAdding(false)} />}
    </>
  );
};
