// The key that opens a person's messages (`docs/adr/008-encrypted-messages.md`). It is only in the
// memory of the open tabs, unless the person keeps it in this browser. The server has it sealed
// with the password and the recovery key.

import type { VaultResponse } from "@rsauth/contracts";
import type { Vault as VaultKey } from "@wasm/vault";
import { refusal } from "@web/api/client";
import { type PasswordKeys, type SignedIn, signIn, signOut } from "@web/api/routes/accounts";
import { changeVault, createVault, fetchNextEpoch, fetchVault } from "@web/api/routes/encryption";
import { dropKey, dropKeys, keepKey, keptKey } from "@web/encryption/device";
import { clearEpoch, hasVault, noteNewKey, readEpoch, writeEpoch } from "@web/encryption/memory";
import { attempt, loadModule } from "@web/encryption/module";
import { announce, askForKey, listen } from "@web/encryption/tabs";
import { log } from "@web/logging";
import { useSyncExternalStore } from "react";

export type Vault = {
  /**
   * `off` before messages are set up. `doubtful` when the server says so although this browser
   * has seen the opposite.
   */
  lock: "loading" | "unreachable" | "off" | "locked" | "open" | "doubtful";
  /** The key stays in this browser. */
  isKept: boolean;
};

type Account = { userId: string; username: string; key?: VaultKey };

const UNKNOWN: Vault = { lock: "loading", isKept: false };

const listeners = new Set<() => void>();
let vault = UNKNOWN;
let account: Account | undefined;
/** Of the last password that the person typed, until it is known to open the vault. */
let password: PasswordKeys | undefined;

function publish(change: Partial<Vault>): void {
  vault = { ...vault, ...change };
  for (const listener of listeners) {
    listener();
  }
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function getVault(): Vault {
  return vault;
}

export function useVault(): Vault {
  return useSyncExternalStore(subscribe, getVault);
}

/** The account that is signed in, for as long as it stays the same one. */
function currentAccount(): Account {
  if (!account) {
    throw new DOMException("Signed out", "AbortError");
  }
  return account;
}

function checkSame(mine: Account): void {
  if (mine !== account) {
    throw new DOMException("Signed out", "AbortError");
  }
}

/** The unlocked key and whose it is. */
export function requireKey(): { userId: string; key: VaultKey } {
  const { userId, key } = currentAccount();
  if (!key) {
    throw refusal("Your messages are locked. Unlock them first.", "LOCKED");
  }
  return { userId, key };
}

function adopt(mine: Account, key: VaultKey, header: VaultResponse): void {
  if (key.kid !== header.kid || header.epoch < readEpoch(mine.username)) {
    key.free();
    throw refusal("This key does not open your messages any more.", "KEY_REPLACED");
  }
  mine.key?.free();
  mine.key = key;
  writeEpoch(mine.username, header.epoch);
  publish({ lock: "open" });
}

/** Finds out how the messages are locked, and unlocks them when that takes no question. */
export async function connectVault(userId: string, username: string): Promise<void> {
  disconnectVault();
  const mine: Account = { userId, username };
  account = mine;
  try {
    await findKey(mine);
  } catch (error) {
    if (mine === account) {
      log("warn", "web.vault.connect.failed", { reason: String(error) });
      publish({ lock: "unreachable" });
    }
  }
}

async function findKey(mine: Account): Promise<void> {
  const { userId } = mine;
  const header = await fetchVault();
  checkSame(mine);
  if (!header) {
    password = undefined;
    publish({ lock: hasVault(mine.username) ? "doubtful" : "off" });
    return;
  }
  if (!hasVault(mine.username)) {
    // Also when it stays locked.
    writeEpoch(mine.username, 0);
  }
  const kept = await quietly("web.vault.kept.failed", () => keptKey(userId));
  checkSame(mine);
  publish({ isKept: kept !== undefined });
  const known = kept ?? (await askForKey(userId));
  checkSame(mine);
  if (known) {
    await quietly("web.vault.known.failed", () => importKey(mine, known, header));
  }
  if (password) {
    const keys = password;
    await quietly("web.vault.password.failed", () => openWithPassword(keys));
  }
  if (!mine.key) {
    checkSame(mine);
    publish({ lock: "locked" });
  }
}

async function quietly<T>(event: string, task: () => Promise<T>): Promise<T | undefined> {
  try {
    return await task();
  } catch (error) {
    log("warn", event, { reason: String(error) });
    return undefined;
  }
}

/** Forgets the key in memory. */
export function disconnectVault(): void {
  account?.key?.free();
  account = undefined;
  publish(UNKNOWN);
}

/** Also forgets what this browser kept, because the person signs out. */
export async function leaveVault(): Promise<void> {
  password = undefined;
  await quietly("web.vault.drop.failed", dropKeys);
}

/** Believes the server that messages are not set up, because the person knows why. */
export function settleDoubt(): void {
  clearEpoch(currentAccount().username);
  publish({ lock: "off" });
}

async function importKey(mine: Account, text: string, header: VaultResponse): Promise<void> {
  const { Vault: Key } = await loadModule();
  checkSame(mine);
  adopt(
    mine,
    attempt(() => Key.import(text)),
    header
  );
}

async function openKey(kind: "password" | "recovery_key", secret: string): Promise<void> {
  const mine = currentAccount();
  const [{ Vault: Key }, header] = await Promise.all([loadModule(), fetchVault()]);
  checkSame(mine);
  if (!header) {
    publish({ lock: "doubtful" });
    return;
  }
  const text = JSON.stringify(header);
  adopt(
    mine,
    attempt(() => Key.unlock(text, kind, secret, readEpoch(mine.username))),
    header
  );
}

/** Hands the key to the other tabs, and lets the current password open the vault from now on. */
async function finishUnlock(): Promise<void> {
  const { userId, key } = requireKey();
  announce({ type: "key", userId, key: key.export() });
  if (password) {
    const { stays } = password;
    await updateVault((header) => key.setPassword(header, stays));
    password = undefined;
  }
}

async function openWithPassword(keys: PasswordKeys): Promise<void> {
  if (!account?.key) {
    await openKey("password", keys.opens);
  }
  if (keys.opens === keys.stays) {
    password = undefined;
  }
  await finishUnlock();
}

export async function unlockWithRecoveryKey(recoveryKey: string): Promise<void> {
  await openKey("recovery_key", recoveryKey);
  await finishUnlock();
}

/** What a sign-in or a new password opens, for the vault to use when it connects. */
export function offerPassword(keys: PasswordKeys): void {
  password = keys;
}

/** Ends a session that only proved the password. */
function endSession({ token }: SignedIn): void {
  signOut(token).catch((error: unknown) =>
    log("warn", "web.vault.session.failed", { reason: String(error) })
  );
}

export async function unlockWithPassword(username: string, text: string): Promise<void> {
  const session = await signIn(username, text);
  endSession(session);
  offerPassword(session.password);
  try {
    await openWithPassword(session.password);
  } catch (error) {
    log("warn", "web.vault.password.failed", { reason: String(error) });
    throw refusal(
      "This password does not open your messages yet, because it was reset. Use the recovery key once, and then it does.",
      "PASSWORD_NOT_LINKED"
    );
  }
}

/** Keeps the vault in step with a password that just changed. */
export async function adoptPassword(keys: PasswordKeys): Promise<void> {
  if (vault.lock === "open" || vault.lock === "locked") {
    offerPassword(keys);
    await openWithPassword(keys);
  }
}

/** Makes the key of an account. The password proves who sets messages up. */
export async function startVault(
  username: string,
  text: string,
  recoveryKey: string
): Promise<void> {
  const mine = currentAccount();
  const session = await signIn(username, text);
  try {
    const { Vault: Key } = await loadModule();
    const epoch = Math.max(await fetchNextEpoch(), readEpoch(mine.username));
    const key = Key.generate();
    const body = attempt(() => key.create(session.password.stays, recoveryKey, epoch));
    // The answer can get lost although the server has the vault.
    const failure = await createVault(JSON.parse(body), session.token).catch((error) => error);
    const header = await fetchVault();
    checkSame(mine);
    if (!header || header.kid !== key.kid) {
      key.free();
      throw failure ?? refusal("Messages were set up on another device.", "KEY_REPLACED");
    }
    noteNewKey(key.kid);
    adopt(mine, key, header);
  } finally {
    endSession(session);
  }
  await finishUnlock();
}

async function updateVault(write: (header: string) => string): Promise<void> {
  const { username } = currentAccount();
  const header = JSON.stringify(await fetchVault());
  const body = JSON.parse(attempt(() => write(header)));
  await changeVault(body);
  // A server that keeps the earlier vault after this answer is not believed.
  writeEpoch(username, Math.max(readEpoch(username), body.epoch + 1));
}

export async function newRecoveryKey(): Promise<string> {
  return (await loadModule()).newRecoveryKey();
}

/** The earlier recovery key stops working. */
export function replaceRecoveryKey(recoveryKey: string): Promise<void> {
  const { key } = requireKey();
  return updateVault((header) => key.setRecoveryKey(header, recoveryKey));
}

/** Keeps the key in this browser after it is closed, or only until then. */
export async function setKept(isKept: boolean): Promise<void> {
  const { userId, key } = requireKey();
  await (isKept ? keepKey(userId, key.export()) : dropKey(userId));
  publish({ isKept });
}

listen({
  onAsk: (userId) => (account?.userId === userId ? account.key?.export() : undefined),
  onKey: (userId, text) => {
    const mine = account;
    if (mine?.userId === userId && !mine.key) {
      quietly("web.vault.tab.failed", async () => {
        const header = await fetchVault();
        if (header && !mine.key) {
          await importKey(mine, text, header);
        }
      });
    }
  },
});
