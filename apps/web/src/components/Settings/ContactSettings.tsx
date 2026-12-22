import type {
  ContactSettingsResponse,
  UpdateContactSettingsRequest,
} from "@neighborhood/contracts";
import { fetchSettings, updateSettings } from "@web/api/routes/community";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Switch } from "@web/components/Form/Switch";
import { RemoteView } from "@web/components/Lists/RemoteView";
import { Notice } from "@web/components/Notice/Notice";
import { Section } from "@web/components/Settings/Section";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

const Loaded: FC<{ initial: ContactSettingsResponse }> = ({ initial }) => {
  const { isAdministrator, isResident } = useSession();
  const [settings, setSettings] = useState(initial);
  const [phone, setPhone] = useState(initial.phone ?? "");
  const { isRunning, error, run } = useAction();
  const change = (body: UpdateContactSettingsRequest) =>
    run(async () => setSettings(await updateSettings(body)));

  return (
    <>
      {isResident && (
        <Section title="Neighbors Can">
          <Switch
            label="Write to Me"
            isOn={settings.messages}
            disabled={isRunning}
            onChange={(messages) => change({ messages })}
          />
          <Switch
            label="See My Phone Number"
            detail="Then they can call you."
            isOn={settings.calls}
            disabled={isRunning}
            onChange={(calls) => change({ calls })}
          />
          <form
            className="flex items-end gap-2"
            onSubmit={(event) => {
              event.preventDefault();
              change({ phone: phone.trim() });
            }}
          >
            <div className="flex-1">
              <Field
                label="Phone Number"
                type="tel"
                autoComplete="tel"
                maxLength={24}
                value={phone}
                onChange={(event) => setPhone(event.target.value)}
              />
            </div>
            <Button
              type="submit"
              variant="secondary"
              className="sm:h-9"
              disabled={isRunning || phone.trim() === (settings.phone ?? "")}
            >
              Save
            </Button>
          </form>
        </Section>
      )}
      <Section title="Tell Me About">
        <Switch
          label="Announcements"
          isOn={settings.announcements}
          disabled={isRunning}
          onChange={(announcements) => change({ announcements })}
        />
        {isAdministrator && (
          <Switch
            label="New Tickets"
            isOn={settings.tickets}
            disabled={isRunning}
            onChange={(tickets) => change({ tickets })}
          />
        )}
      </Section>
      {error && <Notice tone="error">{error}</Notice>}
    </>
  );
};

export const ContactSettings: FC = () => {
  const remote = useRemote("settings", fetchSettings);
  return <RemoteView remote={remote}>{(initial) => <Loaded initial={initial} />}</RemoteView>;
};
