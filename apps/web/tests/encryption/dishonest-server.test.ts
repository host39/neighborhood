// A server that lies about the encryption of an account and about messages.

import { readFile } from "node:fs/promises";
import type { MessageResponse } from "@neighborhood/contracts";
import { afterEach, beforeAll, beforeEach, expect, rstest, test } from "@rstest/core";
import wasm, { Contacts, newRecoveryKey, Vault } from "@wasm/vault";
import { announceKey, readConversation, sendText } from "@web/encryption/conversations";
import { clearEpoch, hasVault, noteNewKey } from "@web/encryption/memory";
import {
  connectVault,
  disconnectVault,
  getVault,
  replaceRecoveryKey,
  unlockWithRecoveryKey,
} from "@web/encryption/vault";

const NOW = "2026-12-22T00:00:00Z";
const EXPORT_KEY = Buffer.alloc(64, 1).toString("base64url");
const [ME, BOB, EVE] = [1, 2, 3].map((n) => `00000000-0000-4000-8000-00000000000${n}`) as [
  string,
  string,
  string,
];

type Json = Record<string, unknown>;

let header: Json | undefined;
let sharing: Json | undefined;
let keys: Map<string, Json>;
let groups: Map<string, Json>;
let accepted: string[];
let sent: Json[];
let recoveryKey: string;

const missing = () => Response.json({ error: "Not found.", code: "NOT_FOUND" }, { status: 404 });
const answer = (data: unknown) => (data ? Response.json({ data }) : missing());

function serve(url: URL, { method = "GET", body }: RequestInit): Response {
  const json = typeof body === "string" ? JSON.parse(body) : undefined;
  const path = url.pathname.replace(/^.*\/auth/, "");
  const last = path.split("/").at(-1) as string;
  if (path === "/vault") {
    return answer(header);
  }
  if (path === "/sharing") {
    if (method === "PUT") {
      sharing = { ...json, revision: json.revision + 1, updatedAt: NOW };
    }
    return answer(sharing);
  }
  if (path.startsWith("/sharing/people/")) {
    return answer(keys.get(last));
  }
  if (path === "/sharing/groups") {
    return new Response(null, { status: 201 });
  }
  if (last === "accept") {
    accepted.push(path.split("/").at(-2) as string);
    return new Response(null, { status: 204 });
  }
  if (path.startsWith("/sharing/groups/")) {
    return answer(groups.get(last));
  }
  if (method === "POST") {
    sent.push(json);
    return answer({ ...json, senderId: ME, recipientId: last, createdAt: NOW, readAt: null });
  }
  return missing();
}

/** A neighbor's device, with a conversation that it started with this account. */
function neighbor(id: string) {
  const contacts = Contacts.start(id);
  const vault = Vault.generate();
  keys.set(id, JSON.parse(contacts.save(vault)).publicKey);
  const mine = JSON.stringify(sharing?.publicKey);
  contacts.accept(ME, mine, false);
  const group = contacts.createGroup(vault, ME, mine);
  const { grants, header, signature } = JSON.parse(group.body);
  const grant = grants.find(({ account }: Json) => account === ME).sealed;
  groups.set(group.id, { headers: [{ header, signature }], grant, past: [], members: [ME, id] });
  /** A message as the server gives it out, in the name of `senderId`. */
  const write = (text: string, senderId = id): MessageResponse => {
    const messageId = crypto.randomUUID();
    const envelope = JSON.parse(contacts.seal(group.id, messageId, ME, text));
    return {
      id: messageId,
      groupId: group.id,
      senderId,
      recipientId: ME,
      ...envelope,
      createdAt: NOW,
    };
  };
  return { id, group: group.id, write };
}

/** Sets messages up, as another browser would have, and opens them here. */
async function start(): Promise<void> {
  const key = Vault.generate();
  const dates = { createdAt: NOW, updatedAt: NOW };
  const vault = JSON.parse(key.create(EXPORT_KEY, recoveryKey, 3));
  const slots = vault.slots.map((slot: Json) => ({ ...slot, stale: false, ...dates }));
  header = { ...vault, slots, ...dates };
  noteNewKey(key.kid);
  await connectVault(ME, "Jane");
  await unlockWithRecoveryKey(recoveryKey);
  await announceKey();
}

const lockAfter = async (id: string, username: string) => {
  await connectVault(id, username);
  return getVault().lock;
};

beforeAll(async () => {
  const module = await readFile(new URL("../../wasm/vault_bg.wasm", import.meta.url));
  await wasm({ module_or_path: module });
});

beforeEach(async () => {
  header = undefined;
  sharing = undefined;
  keys = new Map();
  groups = new Map();
  accepted = [];
  sent = [];
  recoveryKey = newRecoveryKey();
  const stored = new Map<string, string>();
  rstest.stubGlobal("localStorage", {
    getItem: (name: string) => stored.get(name) ?? null,
    setItem: (name: string, value: string) => stored.set(name, value),
    removeItem: (name: string) => stored.delete(name),
  });
  rstest.stubGlobal("window", new EventTarget());
  rstest.stubGlobal("fetch", async (url: string, request: RequestInit = {}) =>
    serve(new URL(url, "http://localhost"), request)
  );
  rstest.spyOn(console, "warn").mockImplementation(() => undefined);
});
afterEach(() => {
  disconnectVault();
  rstest.unstubAllGlobals();
});
test("a message only appears between the two people who wrote it", async () => {
  await start();
  const bob = neighbor(BOB);
  const eve = neighbor(EVE);
  await readConversation(EVE, [eve.write("Hello")]);

  const { messages } = await readConversation(BOB, [
    bob.write("From Bob"),
    // Real, but it belongs in the conversation with Eve.
    eve.write("From Eve"),
    eve.write("In the name of Bob", BOB),
  ]);
  expect(messages.map(({ text }) => text)).toEqual(["From Bob", undefined, undefined]);
});

test("only an answer joins the conversation that a neighbor started", async () => {
  await start();
  const bob = neighbor(BOB);
  const { messages } = await readConversation(BOB, [bob.write("Hello")]);
  expect(messages.map(({ text }) => text)).toEqual(["Hello"]);
  expect(accepted).toEqual([]);

  await sendText(BOB, "Hello, Bob", bob.group);
  await sendText(BOB, "How are you?", bob.group);
  expect(accepted).toEqual([bob.group]);
  expect(sent.map(({ groupId }) => groupId)).toEqual([bob.group, bob.group]);
});

test("a server cannot say that messages were never set up", async () => {
  await start();
  header = undefined;
  // Not under another id either.
  expect(await lockAfter(ME, "jane")).toBe("doubtful");
  expect(await lockAfter(BOB, "Jane")).toBe("doubtful");
  expect(await lockAfter(BOB, "bob")).toBe("off");
});

test("a browser that never unlocked the messages remembers them too", async () => {
  await start();
  clearEpoch("Jane");
  expect(await lockAfter(ME, "Jane")).toBe("locked");
  expect(hasVault("Jane")).toBe(true);
  header = undefined;
  expect(await lockAfter(ME, "Jane")).toBe("doubtful");
});

test("an earlier vault does not come back", async () => {
  await start();
  header = { ...header, epoch: 2 };
  await connectVault(ME, "Jane");
  await expect(unlockWithRecoveryKey(recoveryKey)).rejects.toThrow();
});

test("a server that says that the recovery key changed cannot keep the earlier one", async () => {
  await start();
  // The server of this test answers without changing the vault.
  await replaceRecoveryKey(newRecoveryKey());
  await connectVault(ME, "Jane");
  expect(getVault().lock).not.toBe("open");
  await expect(unlockWithRecoveryKey(recoveryKey)).rejects.toThrow();
});

test("a new browser notices that the accepted keys are gone", async () => {
  await start();
  neighbor(BOB);
  sharing = undefined;
  // What this browser knows about the key.
  localStorage.removeItem(`neighborhood.sharing.${header?.kid}`);
  await connectVault(ME, "Jane");
  await unlockWithRecoveryKey(recoveryKey);
  await expect(sendText(BOB, "Hello")).rejects.toMatchObject({ code: "SHARING_MISSING" });
  expect(sent).toEqual([]);
});
