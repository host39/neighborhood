// What this browser remembers of the encryption of an account. It stays after signing out, so that
// a server cannot say later that messages were never set up, or go back to an earlier state.

/** By the username that the person typed, because the server could name another id. */
const vaultKey = (username: string) => `neighborhood.vault.${username.toLowerCase()}`;

/** Of one key, because somebody who starts over begins at the first revision again. */
const sharingKey = (kid: string) => `neighborhood.sharing.${kid}`;

/** Whether this browser saw a vault of the account, locked or open. */
export function hasVault(username: string): boolean {
  return localStorage.getItem(vaultKey(username)) !== null;
}

/** The last vault that a key opened here. */
export function readEpoch(username: string): number {
  return Number(localStorage.getItem(vaultKey(username)) ?? 0);
}

export function writeEpoch(username: string, epoch: number): void {
  localStorage.setItem(vaultKey(username), String(epoch));
}

export function clearEpoch(username: string): void {
  localStorage.removeItem(vaultKey(username));
}

/** The key was made here a moment ago, so the server has no accepted keys for it yet. */
export function noteNewKey(kid: string): void {
  writeRevision(kid, 0);
}

/** The last revision of the accepted keys. `undefined` when this browser never had them. */
export function readRevision(kid: string): number | undefined {
  const text = localStorage.getItem(sharingKey(kid));
  return text === null ? undefined : Number(text);
}

export function writeRevision(kid: string, revision: number): void {
  localStorage.setItem(sharingKey(kid), String(revision));
}
