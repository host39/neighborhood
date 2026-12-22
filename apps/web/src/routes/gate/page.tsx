import { fetchRequests, fetchVisits } from "@web/api/routes/gate";
import { Choices } from "@web/components/Form/Choices";
import { RequestRow } from "@web/components/Gate/RequestRow";
import { VisitRow } from "@web/components/Gate/VisitRow";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ListView } from "@web/components/Lists/ListView";
import { useList } from "@web/hooks/useList";
import { useLive } from "@web/live/events";
import { type FC, useState } from "react";

type View = "visits" | "requests";

const VIEWS: { value: View; label: string }[] = [
  { value: "visits", label: "Came In" },
  { value: "requests", label: "Asked at the Gate" },
];

const Visits: FC = () => {
  const list = useList("visits", fetchVisits, useLive("visitors"));
  return (
    <ListView list={list} empty="Nobody Came In Yet">
      {(visit) => <VisitRow key={visit.id} visit={visit} />}
    </ListView>
  );
};

const Requests: FC = () => {
  const list = useList(
    "requests",
    (wanted, signal) => fetchRequests(false, wanted, signal),
    useLive("visitors")
  );
  return (
    <ListView list={list} empty="Nobody Has Asked to Come In">
      {(request) => <RequestRow key={request.id} request={request} />}
    </ListView>
  );
};

const GatePage: FC = () => {
  const [view, setView] = useState<View>("visits");
  return (
    <Page>
      <PageTitle page="Gate Log" />
      <PageHeader
        title="Gate Log"
        actions={<Choices label="Show" value={view} options={VIEWS} onChange={setView} />}
      />
      {view === "visits" ? <Visits /> : <Requests />}
    </Page>
  );
};

export default GatePage;
