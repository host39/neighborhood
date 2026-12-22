import { fetchRequest } from "@web/api/routes/gate";
import { VisitorPhoto } from "@web/components/Gate/VisitorPhoto";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Facts } from "@web/components/Lists/Facts";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { formatMoment, KIND_LABELS, REQUEST_LABELS } from "@web/format";
import { useRemote } from "@web/hooks/useRemote";
import { useLive } from "@web/live/events";
import type { FC } from "react";
import { useParams } from "react-router-dom";

const VisitorPage: FC = () => {
  const { id = "" } = useParams();
  const request = useRemote(id, () => fetchRequest(id), useLive("visitors"));
  return (
    <Page>
      <PageTitle page="Visitor" />
      <RemoteView remote={request}>
        {(data) => (
          <>
            <PageHeader
              title={data.visitorName}
              detail={`${KIND_LABELS[data.kind]} for ${data.householdLabel}`}
            />
            {data.hasPhoto && <VisitorPhoto id={id} className="mb-4 max-h-96 w-full max-w-md" />}
            <Facts
              facts={{
                State: REQUEST_LABELS[data.status],
                Note: data.note,
                Asked: formatMoment(data.createdAt),
                Answered: data.decidedAt && formatMoment(data.decidedAt),
                "Came In": data.admittedAt && formatMoment(data.admittedAt),
              }}
            />
          </>
        )}
      </RemoteView>
    </Page>
  );
};

export default VisitorPage;
