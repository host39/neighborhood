import type { Page } from "@web/api/client";
import { type Remote, useRemote } from "@web/hooks/useRemote";
import { useState } from "react";

const STEP = 50;

export type List<P> = Remote<P> & {
  /** Absent when everything is on the screen. */
  showMore?: () => void;
};

/** A list that grows on request. Another `key` starts at the top again. */
export function useList<P extends Page<unknown>>(
  key: string | undefined,
  load: (wanted: number, signal: AbortSignal) => Promise<P>,
  revision = 0
): List<P> {
  const [grown, setGrown] = useState({ key, wanted: STEP });
  const wanted = grown.key === key ? grown.wanted : STEP;
  // `wanted` is a revision, so the list stays on the screen while it grows.
  const remote = useRemote(key, (signal) => load(wanted, signal), revision * 1_000_000 + wanted);
  const hasMore = remote.data && remote.data.items.length < remote.data.total;
  return {
    ...remote,
    showMore: hasMore ? () => setGrown({ key, wanted: wanted + STEP }) : undefined,
  };
}
