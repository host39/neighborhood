import { Notice } from "@web/components/Notice/Notice";
import type { FC } from "react";

/** Why a visitor is on the watch list, which only the gate and administrators see. */
export const Warning: FC<{ reason?: string | null }> = ({ reason }) =>
  reason && <Notice tone="error">On the watch list: {reason}</Notice>;
