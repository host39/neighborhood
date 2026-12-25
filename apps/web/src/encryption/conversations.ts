// Conversations between two people, with keys that only their devices have
// (`docs/adr/008-encrypted-messages.md`). The cryptography is `packages/vault`.

import type { MessageResponse } from "@neighborhood/contracts";
import type { Contacts, Vault as VaultKey } from "@wasm/vault";
import { ApiError, describeError, hasCode, refusal } from "@web/api/client";
import { sendMessage } from "@web/api/routes/community";
import {
  acceptGroup,
  createGroup,
  fetchGroup,
  fetchPersonKey,
  fetchSharing,
  saveSharing,
} from "@web/api/routes/encryption";
import { readRevision, writeRevision } from "@web/encryption/memory";
import { attempt, loadModule } from "@web/encryption/module";
import { requireKey } from "@web/encryption/vault";

export type Peer = {
  /** `changed` needs the person's decision, and nothing is sent until then. */
  familiarity: "accepted" | "verified" | "changed";
  /** Thirty digits, the same on the neighbor's own devices. */
  code: string;
  /** For `acceptPeer`. */
  key: string;
};

export type OpenedMessage = MessageResponse & {
  text?: string;
  /** Why there is no text. */
  problem?: string;
};

export type Conversation = {
  /** Absent while the neighbor has not set messages up. */
  peer?: Peer;
  messages: OpenedMessage[];
};

type Opened = {
  key: VaultKey;
  userId: string;
  contacts: Contacts;
  /** The groups that this account is known to be a member of, and not only invited to. */
  joined: Set<string>;
};

let opened: Opened | undefined;
/** The last operation. They share one sharing key and its revision, so they run one by one. */
let last: Promise<unknown> = Promise.resolve();

async function save({ key, contacts }: Opened): Promise<void> {
  const body = attempt(() => contacts.save(key));
  const revision = await saveSharing(JSON.parse(body));
  contacts.saved(revision);
  writeRevision(key.kid, revision);
}

async function open(): Promise<Opened> {
  const { userId, key } = requireKey();
  if (opened?.key === key) {
    return opened;
  }
  const [module, stored] = await Promise.all([loadModule(), fetchSharing()]);
  const seen = readRevision(key.kid);
  // Without the accepted keys, the server could name new ones and nobody would notice.
  if (!stored && seen !== 0) {
    throw refusal(
      "The server has no key for your messages. If you just set them up, open them on that device first.",
      "SHARING_MISSING"
    );
  }
  const contacts = attempt(() =>
    stored
      ? module.Contacts.open(key, userId, JSON.stringify(stored), seen ?? 0)
      : module.Contacts.start(userId)
  );
  const mine = { key, userId, contacts, joined: new Set<string>() };
  if (stored) {
    writeRevision(key.kid, stored.revision);
  } else {
    await save(mine);
  }
  opened = mine;
  return mine;
}

/** Runs `task` after the ones before it, and again when another device was faster. */
function serially<T>(task: (mine: Opened) => Promise<T>): Promise<T> {
  const run = async () => {
    try {
      return await task(await open());
    } catch (error) {
      if (!hasCode(error, "SHARING_CONFLICT")) {
        throw error;
      }
      opened = undefined;
      return task(await open());
    }
  };
  const result = last.then(run);
  last = result.catch(() => undefined);
  return result;
}

/** Lets neighbors write to this account from now on. */
export async function announceKey(): Promise<void> {
  await serially(async () => undefined);
}

export function ownCode(): Promise<string> {
  return serially(async ({ contacts }) => attempt(() => contacts.ownCode()));
}

/** The neighbor's key. The first one is accepted, and shown as not compared yet. */
async function meet(contacts: Contacts, userId: string): Promise<Peer | undefined> {
  const found = await fetchPersonKey(userId);
  if (!found) {
    return undefined;
  }
  const key = JSON.stringify(found);
  return attempt(() => {
    if (contacts.familiarity(userId, key) === "new") {
      contacts.accept(userId, key, false);
    }
    const familiarity = contacts.familiarity(userId, key) as Peer["familiarity"];
    return { familiarity, code: contacts.code(userId, key), key };
  });
}

async function openGroup(contacts: Contacts, id: string): Promise<void> {
  if (!contacts.isOpen(id)) {
    const state = JSON.stringify(await fetchGroup(id, contacts.epoch(id)));
    attempt(() => contacts.openGroup(id, state));
  }
}

function explain(error: unknown): string {
  if (error instanceof ApiError && error.status === 404) {
    return "This was sent before you set up messages again.";
  }
  return hasCode(error, "KEY_CHANGED") || hasCode(error, "KEY_UNKNOWN")
    ? "Check the new key to read this message."
    : describeError(error);
}

/** Opens what `messages` say. One that cannot be opened does not hide the others. */
export function readConversation(
  userId: string,
  messages: MessageResponse[]
): Promise<Conversation> {
  return serially(async (mine) => {
    const { contacts } = mine;
    const peer = await meet(contacts, userId);
    const problems = new Map<string, string>();
    for (const id of new Set(messages.map((message) => message.groupId))) {
      try {
        await openGroup(contacts, id);
      } catch (error) {
        problems.set(id, explain(error));
      }
    }
    if (contacts.unsaved) {
      await save(mine);
    }
    const read = (message: MessageResponse): OpenedMessage => {
      const { id, groupId, senderId, recipientId, kid, sealed } = message;
      const isBetweenUs =
        (senderId === mine.userId && recipientId === userId) ||
        (senderId === userId && recipientId === mine.userId);
      const problem = isBetweenUs
        ? problems.get(groupId)
        : "The server put this message here, but it belongs to somebody else.";
      if (problem) {
        return { ...message, problem };
      }
      try {
        const text = attempt(() =>
          contacts.unseal(groupId, id, senderId, recipientId, kid, sealed)
        );
        return { ...message, text };
      } catch (error) {
        return { ...message, problem: explain(error) };
      }
    };
    return { peer, messages: messages.map(read) };
  });
}

/** Accepts the key a neighbor has now. `isVerified` says that the two compared their codes. */
export async function acceptPeer(
  userId: string,
  { key }: Peer,
  isVerified: boolean
): Promise<void> {
  await serially(async (mine) => {
    attempt(() => mine.contacts.accept(userId, key, isVerified));
    await save(mine);
  });
}

/** Encrypts and sends. `latestGroup` is the one of the newest message, if there is any. */
export async function sendText(userId: string, text: string, latestGroup?: string): Promise<void> {
  const id = crypto.randomUUID();
  await serially(async (mine) => {
    const { contacts } = mine;
    const peer = await meet(contacts, userId);
    if (!peer) {
      throw refusal("This neighbor has not set up messages yet.", "PEER_MISSING");
    }
    if (peer.familiarity === "changed") {
      throw refusal("The key of this neighbor changed. Check it first.", "KEY_CHANGED");
    }
    const groupId = await usableGroup(mine, userId, peer.key, latestGroup);
    if (contacts.unsaved) {
      await save(mine);
    }
    const envelope = JSON.parse(attempt(() => contacts.seal(groupId, id, userId, text)));
    try {
      await sendMessage(userId, { id, groupId, kid: envelope.kid, sealed: envelope.sealed });
    } catch (error) {
      if (!hasCode(error, "MESSAGE_SENT")) {
        throw error;
      }
    }
  });
}

/**
 * The key of the conversation, or a new one when somebody's key is not the same any more. A person
 * joins the group that a neighbor made by writing back. Reading takes no answer.
 */
async function usableGroup(
  { key: vault, contacts, joined }: Opened,
  userId: string,
  key: string,
  latest?: string
): Promise<string> {
  if (latest) {
    try {
      await openGroup(contacts, latest);
    } catch {
      // Without its key the conversation continues with a new one.
    }
    if (attempt(() => contacts.fits(latest, userId, key))) {
      if (!joined.has(latest)) {
        await acceptGroup(latest);
        joined.add(latest);
      }
      return latest;
    }
  }
  const group = attempt(() => contacts.createGroup(vault, userId, key));
  await createGroup(JSON.parse(group.body));
  joined.add(group.id);
  return group.id;
}
