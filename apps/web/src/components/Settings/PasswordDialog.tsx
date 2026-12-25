import { refusal } from "@web/api/client";
import { changePassword } from "@web/api/routes/accounts";
import { Field } from "@web/components/Form/Field";
import { FormDialog } from "@web/components/Modal/FormDialog";
import { NewPasswordFields } from "@web/components/Session/NewPasswordFields";
import { adoptPassword } from "@web/encryption/vault";
import { log } from "@web/logging";
import { useSession } from "@web/session/context";
import { passwordProblem } from "@web/session/password";
import { type FC, useState } from "react";

export const PasswordDialog: FC<{ onClose: () => void }> = ({ onClose }) => {
  const { user } = useSession();
  const [current, setCurrent] = useState("");
  const [typed, setTyped] = useState({ password: "", repeated: "" });

  const submit = async () => {
    const problem = passwordProblem(typed);
    if (problem) {
      throw refusal(problem, "VALIDATION_ERROR");
    }
    const keys = await changePassword(user.username, current, typed.password);
    try {
      await adoptPassword(keys);
    } catch (error) {
      // The password did change. Messages then ask for the recovery key once.
      log("warn", "web.vault.password.failed", { reason: String(error) });
    }
  };

  return (
    <FormDialog
      title="Change Password"
      action="Change Password"
      onSubmit={submit}
      onClose={onClose}
    >
      <Field
        label="Current Password"
        type="password"
        autoComplete="current-password"
        required
        data-focus
        value={current}
        onChange={(event) => setCurrent(event.target.value)}
      />
      <NewPasswordFields label="New Password" value={typed} onChange={setTyped} />
      <p className="text-muted">This signs out your other devices.</p>
    </FormDialog>
  );
};
