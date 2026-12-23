import type { MeResponse } from "@neighborhood/contracts";
import type { UserResponse } from "@rsauth/contracts";
import { describeError } from "@web/api/client";
import { fetchMe, fetchSetupStatus, signOut } from "@web/api/routes/accounts";
import { fetchCaller } from "@web/api/routes/households";
import Button from "@web/components/Button/Button";
import { ErrorView } from "@web/components/Error/ErrorView";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { AuthCard } from "@web/components/Session/AuthCard";
import { EnrollCard } from "@web/components/Session/EnrollCard";
import { RegisterCard } from "@web/components/Session/RegisterCard";
import { SignInCard } from "@web/components/Session/SignInCard";
import { AppLoading } from "@web/components/Suspense/AppLoading";
import { connectVault, disconnectVault, leaveVault } from "@web/encryption/vault";
import { useRemote } from "@web/hooks/useRemote";
import { connectLive } from "@web/live/events";
import { renewPush, turnOffPush } from "@web/live/push";
import { log } from "@web/logging";
import path from "@web/routes/path";
import { type Session, SessionContext } from "@web/session/context";
import { clearToken, readOwner, readToken, subscribeToken } from "@web/session/token";
import { type FC, type ReactNode, useEffect, useMemo, useState, useSyncExternalStore } from "react";
import { useLocation } from "react-router-dom";

const Unreachable: FC<{ error: unknown; onRetry: () => void }> = ({ error, onRetry }) => (
  <main className="flex min-h-dvh">
    <ErrorView title="Neighborhood Is Unreachable" onRetry={onRetry}>
      {describeError(error)}
    </ErrorView>
  </main>
);

const SignedOut: FC = () => {
  const [isSigningUp, setIsSigningUp] = useState(false);
  const { data: setup, error, reload } = useRemote("setup", fetchSetupStatus);

  if (error) {
    return <Unreachable error={error} onRetry={reload} />;
  }
  if (!setup) {
    return <AppLoading />;
  }
  if (setup.needsSetup) {
    return <RegisterCard isFirst />;
  }
  if (isSigningUp) {
    return <RegisterCard isFirst={false} onSignIn={() => setIsSigningUp(false)} />;
  }
  return (
    <SignInCard onSignUp={setup.registration === "off" ? undefined : () => setIsSigningUp(true)} />
  );
};

type WaitingProps = {
  title: string;
  children: ReactNode;
  onCheck: () => void;
  onSignOut: () => void;
};

/** An administrator has to do something before the app is of any use. */
const Waiting: FC<WaitingProps> = ({ title, children, onCheck, onSignOut }) => (
  <AuthCard title={title}>
    <PageTitle page={title} />
    <p className="text-muted">{children}</p>
    <Button onClick={onCheck}>Check Again</Button>
    <Button variant="secondary" onClick={onSignOut}>
      Sign Out
    </Button>
  </AuthCard>
);

/** Another account would come without what this browser knows about the neighbors' keys. */
const WrongAccount: FC = () => (
  <AuthCard title="Not Your Account">
    <PageTitle page="Not Your Account" />
    <p className="text-muted">
      The server says that this session belongs to somebody else. Sign in again. If this happens
      once more, ask the administrator before you write to anybody.
    </p>
    <Button onClick={leave}>Sign Out</Button>
  </AuthCard>
);

/** Ends everything on this device that belongs to the person. */
async function leave(): Promise<void> {
  for (const end of [turnOffPush, leaveVault, () => signOut()]) {
    try {
      await end();
    } catch (reason) {
      // This device forgets the session anyway, and the server ends it by itself later.
      log("warn", "web.session.sign-out.failed", { reason: String(reason) });
    }
  }
  clearToken();
}

type Loaded = { user: UserResponse; caller?: MeResponse };

/** An account that waits for approval may only ask about itself. */
async function load(): Promise<Loaded> {
  const user = await fetchMe();
  return { user, caller: user.pending ? undefined : await fetchCaller() };
}

const SignedIn: FC<{ children: ReactNode }> = ({ children }) => {
  const { data, error, reload } = useRemote("me", load);
  const [changed, setUser] = useState<UserResponse>();

  const session = useMemo<Session | undefined>(() => {
    if (!data?.caller) {
      return undefined;
    }
    const { role, households, assistant } = data.caller;
    return {
      user: changed ?? data.user,
      homes: households,
      isAdministrator: role === "administrator",
      isOnCommittee: role === "administrator" || role === "committee",
      isMaintenance: role === "maintenance",
      isGate: role === "gate",
      isResident: households.length > 0,
      hasAssistant: assistant,
      setUser,
      signOut: leave,
    };
  }, [data, changed]);

  const username = readOwner();
  const isOwn = data?.user.username.toLowerCase() === username?.toLowerCase();
  const userId = isOwn ? session?.user.id : undefined;
  const isResident = session?.isResident ?? false;
  useEffect(() => {
    if (!userId || !username) {
      return;
    }
    if (isResident) {
      connectVault(userId, username);
      renewPush();
    }
    const disconnectLive = connectLive();
    return () => {
      disconnectLive();
      disconnectVault();
    };
  }, [userId, username, isResident]);

  if (!data) {
    return error ? <Unreachable error={error} onRetry={reload} /> : <AppLoading />;
  }
  if (!isOwn) {
    return <WrongAccount />;
  }
  if (!session) {
    return (
      <Waiting title="Waiting for Approval" onCheck={reload} onSignOut={leave}>
        An administrator has to approve your account first.
      </Waiting>
    );
  }
  const { isResident: livesHere, isOnCommittee, isMaintenance, isGate } = session;
  if (!livesHere && !isOnCommittee && !isMaintenance && !isGate) {
    return (
      <Waiting title="No Home Yet" onCheck={reload} onSignOut={leave}>
        An administrator has to add you to your household first.
      </Waiting>
    );
  }
  return <SessionContext value={session}>{children}</SessionContext>;
};

/** Shows the app to people who are signed in, at the address they asked for. */
export const SessionGate: FC<{ children: ReactNode }> = ({ children }) => {
  const token = useSyncExternalStore(subscribeToken, readToken);
  const { pathname } = useLocation();
  if (pathname === path.enroll) {
    return <EnrollCard />;
  }
  // The key drops everything of one account before the next one appears.
  return token ? <SignedIn key={token}>{children}</SignedIn> : <SignedOut />;
};
