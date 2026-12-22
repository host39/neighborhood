import type { PassResponse } from "@neighborhood/contracts";
import { fetchPasses, fetchRequests } from "@web/api/routes/gate";
import Button from "@web/components/Button/Button";
import { PassCode } from "@web/components/Gate/PassCode";
import { PassDialog } from "@web/components/Gate/PassDialog";
import { PassRow } from "@web/components/Gate/PassRow";
import { RequestRow } from "@web/components/Gate/RequestRow";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ListView } from "@web/components/Lists/ListView";
import { useList } from "@web/hooks/useList";
import { touch, useLive } from "@web/live/events";
import { type FC, useState } from "react";

const PassesPage: FC = () => {
  const [isCreating, setIsCreating] = useState(false);
  const [created, setCreated] = useState<PassResponse>();
  const live = useLive("visitors");
  const passes = useList("passes", fetchPasses, live);
  const requests = useList(
    "requests",
    (wanted, signal) => fetchRequests(false, wanted, signal),
    live
  );
  return (
    <Page>
      <PageTitle page="Gate Passes" />
      <PageHeader
        title="Gate Passes"
        actions={
          <Button onClick={() => setIsCreating(true)}>
            <LineIcon name="plus" className="size-4" />
            New Gate Pass
          </Button>
        }
      />
      <ListView list={passes} empty="No Passes Yet">
        {(pass) => <PassRow key={pass.id} pass={pass} />}
      </ListView>
      <h2 className="section-heading mt-8 border-b border-line pb-2">Visitors Without a Pass</h2>
      <ListView list={requests} empty="No Visitors Yet">
        {(request) => <RequestRow key={request.id} request={request} />}
      </ListView>
      {isCreating && (
        <PassDialog
          onCreated={(pass) => {
            setCreated(pass);
            touch("visitors");
          }}
          onClose={() => setIsCreating(false)}
        />
      )}
      {created && !isCreating && <PassCode pass={created} onClose={() => setCreated(undefined)} />}
    </Page>
  );
};

export default PassesPage;
