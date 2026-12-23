import type { PassResponse } from "@neighborhood/contracts";
import { revokePass } from "@web/api/routes/gate";
import Button from "@web/components/Button/Button";
import { PassCode } from "@web/components/Gate/PassCode";
import { Pill, type Tone } from "@web/components/Lists/Pill";
import { Row } from "@web/components/Lists/Row";
import { FormDialog } from "@web/components/Modal/FormDialog";
import {
  formatParty,
  formatSpan,
  formatWeekly,
  KIND_LABELS,
  type PassState,
  passState,
} from "@web/format";
import { touch } from "@web/live/events";
import { type FC, useState } from "react";

const STATES: Record<PassState, { label: string; tone: Tone }> = {
  active: { label: "Active", tone: "good" },
  upcoming: { label: "Upcoming", tone: "plain" },
  used: { label: "Used", tone: "plain" },
  expired: { label: "Expired", tone: "plain" },
  cancelled: { label: "Cancelled", tone: "bad" },
};

export const PassRow: FC<{ pass: PassResponse }> = ({ pass }) => {
  const [dialog, setDialog] = useState<"code" | "cancel">();
  const state = passState(pass);
  const isUseful = state === "active" || state === "upcoming";
  const when = pass.weekly
    ? formatWeekly(pass.weekly)
    : formatSpan(pass.validFrom, pass.validUntil);
  return (
    <>
      <Row
        title={formatParty(pass.visitorName, pass.people)}
        detail={`${KIND_LABELS[pass.kind]} for ${pass.householdLabel}, ${when}`}
        end={
          <>
            <Pill tone={STATES[state].tone}>{STATES[state].label}</Pill>
            {isUseful && (
              <>
                <Button variant="secondary" onClick={() => setDialog("code")}>
                  Show Code
                </Button>
                <Button variant="secondary" onClick={() => setDialog("cancel")}>
                  Cancel
                  <span className="sr-only"> the Pass of {pass.visitorName}</span>
                </Button>
              </>
            )}
          </>
        }
      />
      {dialog === "code" && <PassCode pass={pass} onClose={() => setDialog(undefined)} />}
      {dialog === "cancel" && (
        <FormDialog
          title="Cancel This Pass?"
          action="Cancel Pass"
          isDanger
          onSubmit={async () => {
            await revokePass(pass.id);
            touch("visitors");
          }}
          onClose={() => setDialog(undefined)}
        >
          <p>The gate will not let {pass.visitorName} in with it any more.</p>
        </FormDialog>
      )}
    </>
  );
};
