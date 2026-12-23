import type { HomeResponse } from "@neighborhood/contracts";
import type { UserResponse } from "@rsauth/contracts";
import { createContext, use } from "react";

export type Session = {
  user: UserResponse;
  homes: HomeResponse[];
  isAdministrator: boolean;
  /** Runs the community: administrators and committee members. */
  isOnCommittee: boolean;
  /** Works on the tickets it is given. */
  isMaintenance: boolean;
  /** Works at the gate and lives nowhere here. */
  isGate: boolean;
  /** Lives here, which administrators can too. */
  isResident: boolean;
  /** May ask the server's AI model. */
  hasAssistant: boolean;
  /** Shows a new name at once. */
  setUser: (user: UserResponse) => void;
  signOut: () => Promise<void>;
};

export const SessionContext = createContext<Session | undefined>(undefined);

export function useSession(): Session {
  const session = use(SessionContext);
  if (!session) {
    throw new Error("web.session.missing");
  }
  return session;
}
