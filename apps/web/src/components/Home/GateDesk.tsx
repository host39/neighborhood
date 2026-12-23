import { fetchExpected, fetchRequests, fetchVisits } from "@web/api/routes/gate";
import { ButtonLink } from "@web/components/Button/ButtonLink";
import { ExpectedRow } from "@web/components/Gate/ExpectedRow";
import { GatePicker } from "@web/components/Gate/GatePicker";
import { RequestRow } from "@web/components/Gate/RequestRow";
import { useGate } from "@web/components/Gate/useGate";
import { VisitorForm } from "@web/components/Gate/VisitorForm";
import { VisitRow } from "@web/components/Gate/VisitRow";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { Card } from "@web/components/Lists/Card";
import { ListView } from "@web/components/Lists/ListView";
import { useList } from "@web/hooks/useList";
import { MINUTE_MS, useTicks } from "@web/hooks/useTicks";
import { useLive } from "@web/live/events";
import path from "@web/routes/path";
import type { FC } from "react";

const RECENT = 12;
const SOON = 5;

export const GateDesk: FC = () => {
  const gate = useGate();
  const revision = useLive("visitors") + useTicks(true, MINUTE_MS);
  const requests = useList(
    "requests",
    (_, signal) => fetchRequests(false, RECENT, signal),
    revision
  );
  const expected = useList("expected", (_, signal) => fetchExpected(signal), revision);
  const visits = useList("visits", (_, signal) => fetchVisits(RECENT, signal), revision);
  const coming = expected.data && {
    items: expected.data.items.filter(({ arrivedAt }) => !arrivedAt).slice(0, SOON),
    total: SOON,
  };
  return (
    <Page>
      <PageHeader
        title="Gate Desk"
        actions={
          <>
            <GatePicker gate={gate} />
            <ButtonLink to={path.checkPass}>Check a Pass</ButtonLink>
          </>
        }
      />
      <div className="grid items-start gap-4 lg:grid-cols-2">
        <VisitorForm gateId={gate.gateId} />
        <div className="flex min-w-0 flex-col gap-4">
          <Card title="At the Gate" to={path.gate}>
            <ListView
              list={{ ...requests, showMore: undefined }}
              empty="Nobody Has Asked to Come In"
            >
              {(request) => <RequestRow key={request.id} request={request} />}
            </ListView>
          </Card>
          <Card title="Expected Today" to={path.expected}>
            <ListView
              list={{ ...expected, data: coming, showMore: undefined }}
              empty="Nobody Else Is Expected"
            >
              {(visitor) => (
                <ExpectedRow key={visitor.pass.id} visitor={visitor} gateId={gate.gateId} />
              )}
            </ListView>
          </Card>
          <Card title="Came In">
            <ListView list={{ ...visits, showMore: undefined }} empty="Nobody Came In Yet">
              {(visit) => <VisitRow key={visit.id} visit={visit} />}
            </ListView>
          </Card>
        </div>
      </div>
    </Page>
  );
};
