import { renameMe } from "@web/api/routes/accounts";
import Button from "@web/components/Button/Button";
import { Field } from "@web/components/Form/Field";
import { Notice } from "@web/components/Notice/Notice";
import { PasswordDialog } from "@web/components/Settings/PasswordDialog";
import { Section } from "@web/components/Settings/Section";
import { useAction } from "@web/hooks/useAction";
import { useSession } from "@web/session/context";
import { type FC, useState } from "react";

export const ProfileSettings: FC = () => {
  const { user, setUser } = useSession();
  const [name, setName] = useState(user.displayName);
  const [isChanging, setIsChanging] = useState(false);
  const { isRunning, error, run } = useAction();
  return (
    <Section title="Account">
      <form
        className="flex items-end gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          run(async () => setUser(await renameMe(name.trim())));
        }}
      >
        <div className="flex-1">
          <Field
            label="Name"
            required
            maxLength={80}
            autoComplete="name"
            value={name}
            onChange={(event) => setName(event.target.value)}
          />
        </div>
        <Button
          type="submit"
          variant="secondary"
          className="sm:h-9"
          disabled={isRunning || name.trim() === user.displayName}
        >
          Save
        </Button>
      </form>
      {error && <Notice tone="error">{error}</Notice>}
      <Button variant="secondary" className="self-start" onClick={() => setIsChanging(true)}>
        Change Password
      </Button>
      {isChanging && <PasswordDialog onClose={() => setIsChanging(false)} />}
    </Section>
  );
};
