// Push messages while the app is closed. They only say that somebody is at the gate.

import { subscribePush, unsubscribePush } from "@web/api/routes/notifications";
import { log } from "@web/logging";

/** The worker of the app (`pwa/worker.js`), which loads `public/push.js`. */
const WORKER = "/service-worker.js";

export type PushState = "unsupported" | "denied" | "off" | "on";

const isSupported = () => "serviceWorker" in navigator && "PushManager" in window;

function decodeKey(key: string): Uint8Array<ArrayBuffer> {
  const text = atob(key.replaceAll("-", "+").replaceAll("_", "/"));
  return Uint8Array.from(text, (character) => character.charCodeAt(0));
}

async function subscription(): Promise<PushSubscription | undefined> {
  const registration = await navigator.serviceWorker.getRegistration();
  return (await registration?.pushManager.getSubscription()) ?? undefined;
}

async function register(device: PushSubscription): Promise<void> {
  const { endpoint, keys } = device.toJSON();
  if (endpoint && keys?.p256dh && keys.auth) {
    await subscribePush({ endpoint, publicKey: keys.p256dh, secret: keys.auth });
  }
}

export async function readPushState(): Promise<PushState> {
  if (!isSupported()) {
    return "unsupported";
  }
  if (Notification.permission === "denied") {
    return "denied";
  }
  return (await subscription()) ? "on" : "off";
}

/** Asks the browser for permission. Call it from a click. */
export async function turnOnPush(publicKey: string): Promise<void> {
  if ((await Notification.requestPermission()) !== "granted") {
    return;
  }
  await navigator.serviceWorker.register(WORKER, { updateViaCache: "none" });
  const { pushManager } = await navigator.serviceWorker.ready;
  const applicationServerKey = decodeKey(publicKey);
  await register(await pushManager.subscribe({ userVisibleOnly: true, applicationServerKey }));
}

export async function turnOffPush(): Promise<void> {
  const device = await subscription();
  if (device) {
    await unsubscribePush(device.endpoint);
    await device.unsubscribe();
  }
}

/** The server forgets devices that it does not hear of, and accounts can change on a device. */
export async function renewPush(): Promise<void> {
  try {
    const device = isSupported() ? await subscription() : undefined;
    if (device) {
      await register(device);
    }
  } catch (error) {
    log("warn", "web.push.renew.failed", { reason: String(error) });
  }
}
