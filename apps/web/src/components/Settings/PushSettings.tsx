import { fetchPushSettings } from "@web/api/routes/notifications";
import { Switch } from "@web/components/Form/Switch";
import { Notice } from "@web/components/Notice/Notice";
import { Section } from "@web/components/Settings/Section";
import { useAction } from "@web/hooks/useAction";
import { useRemote } from "@web/hooks/useRemote";
import { type PushState, readPushState, turnOffPush, turnOnPush } from "@web/live/push";
import type { FC } from "react";

const DETAILS: Record<PushState, string> = {
  unsupported: "This browser cannot do this. On an iPhone, add the app to the home screen first.",
  denied: "This browser blocks notifications from this address. Allow them in its settings.",
  off: "Off, you only hear of visitors while the app is open.",
  on: "Also while the app is closed.",
};

/** Shown to residents, because only visitors at the gate are pushed. */
export const PushSettings: FC = () => {
  const { data: server } = useRemote("push", fetchPushSettings);
  const { data: state, reload } = useRemote("push-state", readPushState);
  const { isRunning, error, run } = useAction();
  const publicKey = server?.publicKey;
  if (!server || !state) {
    return null;
  }
  return (
    <Section title="This Device">
      <Switch
        label="Tell Me When Somebody Is at the Gate"
        detail={publicKey ? DETAILS[state] : "This server is not set up for it."}
        isOn={state === "on"}
        disabled={isRunning || !publicKey || state === "unsupported" || state === "denied"}
        onChange={async (isOn) => {
          await run(() => (isOn && publicKey ? turnOnPush(publicKey) : turnOffPush()));
          reload();
        }}
      />
      {error && <Notice tone="error">{error}</Notice>}
    </Section>
  );
};
