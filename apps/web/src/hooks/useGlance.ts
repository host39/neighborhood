import type { Page } from "@web/api/client";
import { type List, useList } from "@web/hooks/useList";
import { type Topic, useLive } from "@web/live/events";

const SHOWN = 3;

/** The first records of a list, for the home page. */
export function useGlance<T>(
  topic: Topic,
  load: (wanted: number, signal: AbortSignal) => Promise<Page<T>>
): List<Page<T>> {
  const list = useList(topic, (_, signal) => load(SHOWN, signal), useLive(topic));
  return { ...list, showMore: undefined };
}
