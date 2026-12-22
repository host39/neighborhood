import { fetchRequests, fetchVisits } from "@web/api/routes/gate";
import { RequestRow } from "@web/components/Gate/RequestRow";
import { VisitorForm } from "@web/components/Gate/VisitorForm";
import { VisitRow } from "@web/components/Gate/VisitRow";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { Card } from "@web/components/Lists/Card";
import { ListView } from "@web/components/Lists/ListView";
import { useList } from "@web/hooks/useList";
import { useMinutes } from "@web/hooks/useMinutes";
import { useLive } from "@web/live/events";
import path from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

const RECENT = 12;

export const GateDesk: FC = () => {
  const live = useLive("visitors");
  const minutes = useMinutes(true);
  const requests = useList(
    "requests",
    (_, signal) => fetchRequests(false, RECENT, signal),
    live + minutes
  );
  const visits = useList("visits", (_, signal) => fetchVisits(RECENT, signal), live);
  return (
    <Page>
      <PageHeader
        title="Gate Desk"
        actions={
          <Link
            to={path.checkPass}
            className="inline-flex h-11 items-center rounded-md border border-line px-3.5 font-medium hover:border-muted sm:h-8 sm:text-[13px]"
          >
            Check a Pass
          </Link>
        }
      />
      <div className="grid items-start gap-4 lg:grid-cols-2">
        <VisitorForm />
        <div className="flex min-w-0 flex-col gap-4">
          <Card title="At the Gate" to={path.gate}>
            <ListView
              list={{ ...requests, showMore: undefined }}
              empty="Nobody Has Asked to Come In"
            >
              {(request) => <RequestRow key={request.id} request={request} />}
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
