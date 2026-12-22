import Button from "@web/components/Button/Button";
import { SetUpForm } from "@web/components/Encryption/SetUpForm";
import { UnlockForm } from "@web/components/Encryption/UnlockForm";
import { Loading } from "@web/components/Lists/Loading";
import { Notice } from "@web/components/Notice/Notice";
import { connectVault, settleDoubt, useVault } from "@web/encryption/vault";
import { useSession } from "@web/session/context";
import type { FC, ReactNode } from "react";

/** Asks for whatever is missing before messages can be read. */
export const MessagesGate: FC<{ children: ReactNode }> = ({ children }) => {
  const { lock } = useVault();
  const { user } = useSession();
  switch (lock) {
    case "loading":
      return <Loading />;
    case "unreachable":
      return (
        <Notice
          tone="error"
          actions={
            <Button variant="secondary" onClick={() => connectVault(user.id, user.username)}>
              Try Again
            </Button>
          }
        >
          Your messages could not be loaded.
        </Notice>
      );
    case "off":
      return <SetUpForm />;
    case "locked":
      return <UnlockForm />;
    case "doubtful":
      return (
        <div className="flex max-w-md flex-col gap-3">
          <Notice tone="error">
            The server says that your messages were never set up, but this browser has opened them.
          </Notice>
          <p>
            Continue only if an administrator told you that the server was reset. Otherwise somebody
            may be trying to read your messages.
          </p>
          <Button variant="danger" className="self-start" onClick={settleDoubt}>
            I Know Why, Continue
          </Button>
        </div>
      );
    case "open":
      return children;
  }
};
