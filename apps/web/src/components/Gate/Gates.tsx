import type { GateResponse } from "@neighborhood/contracts";
import { fetchGates, updateGate } from "@web/api/routes/gate-desk";
import Button from "@web/components/Button/Button";
import { GateDialog } from "@web/components/Gate/GateDialog";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { Pill } from "@web/components/Lists/Pill";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Row } from "@web/components/Lists/Row";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { touch, useLive } from "@web/live/events";
import { type FC, useState } from "react";

/** The gates of the community, for the committee. */
export const Gates: FC = () => {
  const gates = useRemote("gates", fetchGates, useLive("visitors"));
  const [dialog, setDialog] = useState<"new" | GateResponse>();
  const { isRunning, error, run } = useAction();
  return (
    <>
      <RemoteView remote={gates}>
        {(found) =>
          found.length === 0 ? (
            <EmptyState title="No Gates Yet" />
          ) : (
            <ul className="divide-y divide-line">
              {found.map((gate) => (
                <Row
                  key={gate.id}
                  title={gate.name}
                  end={
                    <>
                      {gate.closedAt && <Pill tone="plain">Closed</Pill>}
                      <Button variant="secondary" onClick={() => setDialog(gate)}>
                        Rename
                        <span className="sr-only"> {gate.name}</span>
                      </Button>
                      <Button
                        variant="secondary"
                        disabled={isRunning}
                        onClick={async () => {
                          await run(() => updateGate(gate.id, { closed: !gate.closedAt }));
                          touch("visitors");
                        }}
                      >
                        {gate.closedAt ? "Open" : "Close"}
                        <span className="sr-only"> {gate.name}</span>
                      </Button>
                    </>
                  }
                />
              ))}
            </ul>
          )
        }
      </RemoteView>
      {error && <Notice tone="error">{error}</Notice>}
      <p className="text-xs text-muted">
        With several gates, each device at a gate is told once which one it stands at.
      </p>
      <Button className="self-start" onClick={() => setDialog("new")}>
        Add Gate
      </Button>
      {dialog && (
        <GateDialog
          gate={dialog === "new" ? undefined : dialog}
          onClose={() => setDialog(undefined)}
        />
      )}
    </>
  );
};
