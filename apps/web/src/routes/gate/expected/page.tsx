import { fetchExpected } from "@web/api/routes/gate";
import { ExpectedRow } from "@web/components/Gate/ExpectedRow";
import { GatePicker } from "@web/components/Gate/GatePicker";
import { useGate } from "@web/components/Gate/useGate";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ListView } from "@web/components/Lists/ListView";
import { useList } from "@web/hooks/useList";
import { MINUTE_MS, useTicks } from "@web/hooks/useTicks";
import { useLive } from "@web/live/events";
import type { FC } from "react";

const ExpectedPage: FC = () => {
  const gate = useGate();
  const minutes = useTicks(true, MINUTE_MS);
  const expected = useList(
    "expected",
    (_, signal) => fetchExpected(signal),
    useLive("visitors") + minutes
  );
  return (
    <Page>
      <PageTitle page="Expected Today" />
      <PageHeader
        title="Expected Today"
        detail="Visitors With a Pass"
        actions={<GatePicker gate={gate} />}
      />
      <ListView list={expected} empty="Nobody Is Expected Today">
        {(visitor) => <ExpectedRow key={visitor.pass.id} visitor={visitor} gateId={gate.gateId} />}
      </ListView>
    </Page>
  );
};

export default ExpectedPage;
