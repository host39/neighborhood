// Keeps the key of an account in this browser, for people who asked for that. It is sealed with
// another key that the browser uses but never gives out, so a copy of the storage opens nothing.

const STORE = "keys";

type Kept = { key: CryptoKey; iv: Uint8Array<ArrayBuffer>; sealed: ArrayBuffer };

function settled<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

async function access<T>(
  mode: IDBTransactionMode,
  use: (store: IDBObjectStore) => IDBRequest<T>
): Promise<T> {
  const open = indexedDB.open("neighborhood", 1);
  open.onupgradeneeded = () => open.result.createObjectStore(STORE);
  const database = await settled(open);
  try {
    return await settled(use(database.transaction(STORE, mode).objectStore(STORE)));
  } finally {
    database.close();
  }
}

export async function keepKey(userId: string, text: string): Promise<void> {
  const algorithm = { name: "AES-GCM", length: 256 };
  const key = await crypto.subtle.generateKey(algorithm, false, ["encrypt", "decrypt"]);
  const iv = crypto.getRandomValues(new Uint8Array(12));
  const bytes = new TextEncoder().encode(text);
  const sealed = await crypto.subtle.encrypt({ name: "AES-GCM", iv }, key, bytes);
  await access("readwrite", (store) => store.put({ key, iv, sealed } satisfies Kept, userId));
}

export async function keptKey(userId: string): Promise<string | undefined> {
  const kept: Kept | undefined = await access("readonly", (store) => store.get(userId));
  if (!kept) {
    return undefined;
  }
  const { key, iv, sealed } = kept;
  return new TextDecoder().decode(
    await crypto.subtle.decrypt({ name: "AES-GCM", iv }, key, sealed)
  );
}

/** Of every account, because the person signs out. */
export async function dropKeys(): Promise<void> {
  await access("readwrite", (store) => store.clear());
}

export async function dropKey(userId: string): Promise<void> {
  await access("readwrite", (store) => store.delete(userId));
}
