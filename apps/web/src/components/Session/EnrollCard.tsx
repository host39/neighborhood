import { enroll, signIn } from "@web/api/routes/accounts";
import Button from "@web/components/Button/Button";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { Notice } from "@web/components/Notice/Notice";
import { AuthCard } from "@web/components/Session/AuthCard";
import { NewPasswordFields } from "@web/components/Session/NewPasswordFields";
import { offerPassword } from "@web/encryption/vault";
import { useAction } from "@web/hooks/useAction";
import path from "@web/routes/path";
import { passwordProblem } from "@web/session/password";
import { clearToken, storeToken } from "@web/session/token";
import { type FC, useState } from "react";
import { useLocation, useNavigate } from "react-router-dom";

/** Where the link of an invitation leads. The token is behind the `#`, so no server logs it. */
export const EnrollCard: FC = () => {
  const { hash } = useLocation();
  const navigate = useNavigate();
  const [typed, setTyped] = useState({ password: "", repeated: "" });
  const [problem, setProblem] = useState<string>();
  const { isRunning, error, run } = useAction();
  const enrollment = hash.slice(1);

  const submit = () => {
    const found = passwordProblem(typed);
    setProblem(found);
    if (!found) {
      run(async () => {
        const username = await enroll(enrollment, typed.password);
        const session = await signIn(username, typed.password);
        // Whoever was signed in here makes room for the person of the link.
        clearToken();
        offerPassword(session.password);
        navigate(path.home, { replace: true });
        storeToken(session.token, username);
      });
    }
  };

  return (
    <AuthCard title="Set Your Password">
      <PageTitle page="Set Your Password" />
      {enrollment ? (
        <form
          className="flex flex-col gap-4"
          onSubmit={(event) => {
            event.preventDefault();
            submit();
          }}
        >
          <NewPasswordFields value={typed} onChange={setTyped} />
          {(problem ?? error) && <Notice tone="error">{problem ?? error}</Notice>}
          <Button type="submit" disabled={isRunning}>
            {isRunning ? "Saving" : "Save and Sign In"}
          </Button>
        </form>
      ) : (
        <Notice tone="error">This link is not complete. Open it again from the invitation.</Notice>
      )}
    </AuthCard>
  );
};
