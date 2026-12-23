import { fetchGateRules } from "@web/api/routes/gate-desk";
import { Gates } from "@web/components/Gate/Gates";
import { RulesForm } from "@web/components/Gate/RulesForm";
import { WatchList } from "@web/components/Gate/WatchList";
import { BackLink } from "@web/components/Layout/BackLink";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Section } from "@web/components/Settings/Section";
import { useRemote } from "@web/hooks/useRemote";
import path from "@web/routes/path";
import { useSession } from "@web/session/context";
import type { FC } from "react";

const GateSettingsPage: FC = () => {
  const { isAdministrator } = useSession();
  const rules = useRemote("rules", fetchGateRules);
  return (
    <Page>
      <PageTitle page="Gate Settings" />
      {isAdministrator && <BackLink to={path.gate}>Gate</BackLink>}
      <PageHeader title="Gate Settings" />
      <div className="flex max-w-2xl flex-col gap-8">
        <Section title="Visitors Without a Pass">
          <RemoteView remote={rules}>{(found) => <RulesForm rules={found} />}</RemoteView>
        </Section>
        <Section title="Gates">
          <Gates />
        </Section>
        {isAdministrator && (
          <Section title="Watch List">
            <WatchList />
          </Section>
        )}
      </div>
    </Page>
  );
};

export default GateSettingsPage;
