import type { VisitorRequestResponse } from "@neighborhood/contracts";
import { fetchRequest } from "@web/api/routes/gate";
import Button from "@web/components/Button/Button";
import { AnswerButtons } from "@web/components/Gate/AnswerButtons";
import { DeskButtons } from "@web/components/Gate/DeskButtons";
import { RequestPill } from "@web/components/Gate/RequestPill";
import { VisitorPhoto } from "@web/components/Gate/VisitorPhoto";
import { Warning } from "@web/components/Gate/Warning";
import { WatchDialog } from "@web/components/Gate/WatchDialog";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Facts } from "@web/components/Lists/Facts";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Notice } from "@web/components/Notice/Notice";
import { formatMoment, KIND_LABELS, RELATION_LABELS } from "@web/format";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { MINUTE_MS, useTicks } from "@web/hooks/useTicks";
import { useLive } from "@web/live/events";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";
import { useParams } from "react-router-dom";

const Visitor: FC<{ request: VisitorRequestResponse }> = ({ request }) => {
  const { homes, isGate, isAdministrator } = useSession();
  const [isWatching, setIsWatching] = useState(false);
  const action = useAction();
  const isMine = homes.some(({ id }) => id === request.householdId);
  return (
    <div className="flex flex-col gap-4">
      <PageHeader
        title={request.visitorName}
        detail={`${KIND_LABELS[request.kind]} for ${request.householdLabel}`}
        actions={<RequestPill request={request} />}
      />
      <Warning reason={request.warning} />
      {request.hasPhoto && (
        <VisitorPhoto id={request.id} className="max-h-96 w-full max-w-md self-start" />
      )}
      {isMine && request.status === "pending" && <AnswerButtons request={request} />}
      <div className="flex flex-wrap gap-2 empty:hidden">
        {(isGate || isAdministrator) && <DeskButtons request={request} action={action} />}
        {isAdministrator && !request.warning && (
          <Button variant="secondary" onClick={() => setIsWatching(true)}>
            Add to Watch List
          </Button>
        )}
      </div>
      {action.error && <Notice tone="error">{action.error}</Notice>}
      <Facts
        facts={{
          Phone: request.phone,
          Note: request.note,
          Asked: formatMoment(request.createdAt),
          "Asked Again": request.rungAt && formatMoment(request.rungAt),
          Answered: request.decidedAt && formatMoment(request.decidedAt),
          "Answered By": request.answeredAs && RELATION_LABELS[request.answeredAs],
          "Came In": request.admittedAt && formatMoment(request.admittedAt),
        }}
      />
      {isWatching && <WatchDialog visitor={request} onClose={() => setIsWatching(false)} />}
    </div>
  );
};

const VisitorPage: FC = () => {
  const { id = "" } = useParams();
  const revision = useLive("visitors") + useTicks(true, MINUTE_MS);
  const request = useRemote(id, () => fetchRequest(id), revision);
  return (
    <Page>
      <PageTitle page="Visitor" />
      <RemoteView remote={request}>{(data) => <Visitor request={data} />}</RemoteView>
    </Page>
  );
};

export default VisitorPage;
