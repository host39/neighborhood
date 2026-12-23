import { fetchGateSummary, fetchRequests, fetchVisits } from "@web/api/routes/gate";
import { fetchGates } from "@web/api/routes/gate-desk";
import { ButtonLink } from "@web/components/Button/ButtonLink";
import { Choices } from "@web/components/Form/Choices";
import { RequestRow } from "@web/components/Gate/RequestRow";
import { VisitRow } from "@web/components/Gate/VisitRow";
import { Tile } from "@web/components/Home/Tile";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ListView } from "@web/components/Lists/ListView";
import { useList } from "@web/hooks/useList";
import { useRemote } from "@web/hooks/useRemote";
import { MINUTE_MS, useTicks } from "@web/hooks/useTicks";
import { useLive } from "@web/live/events";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

type View = "visits" | "requests";

const VIEWS: { value: View; label: string }[] = [
  { value: "visits", label: "Came In" },
  { value: "requests", label: "Asked at the Gate" },
];

const Tiles: FC = () => {
  const revision = useLive("visitors") + useTicks(true, MINUTE_MS);
  const { data } = useRemote("gate-summary", fetchGateSummary, revision);
  return (
    <div className="mb-4 grid grid-cols-2 gap-4 lg:grid-cols-4">
      <Tile label="Inside Now" value={data?.inside.toLocaleString()} detail="Not Seen Leaving" />
      <Tile label="Waiting" value={data?.waiting.toLocaleString()} detail="For a Resident" />
      <Tile label="Denied Today" value={data?.denied.toLocaleString()} detail="By Residents" />
      <Tile
        label="Expected Today"
        value={data?.expected.toLocaleString()}
        detail="With a Pass, Still to Come"
        to={path.expected}
      />
    </div>
  );
};

const Visits: FC = () => {
  const { data: gates } = useRemote("gates", fetchGates);
  const list = useList("visits", fetchVisits, useLive("visitors"));
  return (
    <ListView list={list} empty="Nobody Came In Yet">
      {(visit) => (
        <VisitRow
          key={visit.id}
          visit={visit}
          gate={gates?.find(({ id }) => id === visit.gateId)?.name}
        />
      )}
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
  const { isAdministrator } = useSession();
  return (
    <Page>
      <PageTitle page="Gate Log" />
      <PageHeader
        title="Gate Log"
        actions={isAdministrator && <ButtonLink to={path.gateSettings}>Gate Settings</ButtonLink>}
      />
      <Tiles />
      <div className="mb-2 sm:max-w-sm">
        <Choices label="Show" value={view} options={VIEWS} onChange={setView} />
      </div>
      {view === "visits" ? <Visits /> : <Requests />}
    </Page>
  );
};

export default GatePage;
