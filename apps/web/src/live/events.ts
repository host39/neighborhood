// The live updates of the signed-in person (`docs/adr/007-live-news-and-push.md`). An event says
// that something changed, and the lists on the screen load again.

import { type LiveEvent, liveEventSchema, type NotificationKind } from "@neighborhood/contracts";
import { apiStream } from "@web/api/client";
import API from "@web/api/endpoints";
import { readEvents } from "@web/live/stream";
import { log } from "@web/logging";
import { useSyncExternalStore } from "react";

export type Topic =
  "notifications" | "visitors" | "messages" | "tickets" | "posts" | "bills" | "reservations";

const TOPIC_OF: Record<NotificationKind, Topic> = {
  announcement: "posts",
  post: "posts",
  visitor_request: "visitors",
  ticket: "tickets",
  bill: "bills",
  bill_reminder: "bills",
  reservation_cancelled: "reservations",
};

const FIRST_WAIT_MS = 1_000;
const LONGEST_WAIT_MS = 30_000;

const revisions = new Map<Topic, number>();
const listeners = new Set<() => void>();
/** Counts for every topic, because a new stream does not say what the last one missed. */
let everything = 0;

function notify(): void {
  for (const listener of listeners) {
    listener();
  }
}

/** Tells the lists about a change, also one that this browser made. */
export function touch(...topics: Topic[]): void {
  for (const topic of topics) {
    revisions.set(topic, (revisions.get(topic) ?? 0) + 1);
  }
  notify();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** A number that grows with every change of `topic`, for `useRemote`. */
export function useLive(topic: Topic): number {
  return useSyncExternalStore(subscribe, () => everything + (revisions.get(topic) ?? 0));
}

function topics(event: LiveEvent): Topic[] {
  switch (event.type) {
    case "notification":
      return ["notifications", TOPIC_OF[event.notification.kind]];
    case "visitor_answer":
      return ["visitors"];
    case "message":
      return ["messages"];
  }
}

/** Follows the updates until the returned function is called. */
export function connectLive(): () => void {
  const end = new AbortController();
  let wake = () => {};
  let wait = FIRST_WAIT_MS;

  const follow = async () => {
    const response = await apiStream(API.events, end.signal);
    wait = FIRST_WAIT_MS;
    everything += 1;
    notify();
    for await (const data of readEvents(response)) {
      const event = liveEventSchema.safeParse(JSON.parse(data));
      if (event.success) {
        touch(...topics(event.data));
      }
    }
  };

  const run = async () => {
    while (!end.signal.aborted) {
      try {
        await follow();
      } catch (error) {
        if (end.signal.aborted) {
          return;
        }
        log("debug", "web.live.stream.failed", { reason: String(error) });
      }
      await new Promise<void>((resolve) => {
        wake = resolve;
        setTimeout(resolve, wait);
      });
      wait = Math.min(wait * 2, LONGEST_WAIT_MS);
    }
  };

  // A phone stops the stream of an app in the background.
  const onReturn = () => {
    if (document.visibilityState === "visible") {
      wake();
    }
  };
  document.addEventListener("visibilitychange", onReturn);
  window.addEventListener("online", onReturn);
  run();
  return () => {
    end.abort();
    wake();
    document.removeEventListener("visibilitychange", onReturn);
    window.removeEventListener("online", onReturn);
  };
}
