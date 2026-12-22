import { Choices } from "@web/components/Form/Choices";
import { Page } from "@web/components/Layout/Page";
import { PageHeader } from "@web/components/Layout/PageHeader";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ContactSettings } from "@web/components/Settings/ContactSettings";
import { MessageSettings } from "@web/components/Settings/MessageSettings";
import { ProfileSettings } from "@web/components/Settings/ProfileSettings";
import { PushSettings } from "@web/components/Settings/PushSettings";
import { Section } from "@web/components/Settings/Section";
import { changeTheme, type Theme, useTheme } from "@web/preferences";
import { useSession } from "@web/session/context";
import type { FC } from "react";

const THEMES: { value: Theme; label: string }[] = [
  { value: "system", label: "Like the Device" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

const SettingsPage: FC = () => {
  const { isGate, isResident } = useSession();
  return (
    <Page>
      <PageTitle page="Settings" />
      <PageHeader title="Settings" />
      <div className="flex max-w-xl flex-col gap-8">
        <ProfileSettings />
        <Section title="Appearance">
          <Choices label="Appearance" value={useTheme()} options={THEMES} onChange={changeTheme} />
        </Section>
        {isResident && <PushSettings />}
        {!isGate && <ContactSettings />}
        {isResident && <MessageSettings />}
      </div>
    </Page>
  );
};

export default SettingsPage;
