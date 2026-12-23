import type { GateResponse } from "@neighborhood/contracts";
import { fetchGates } from "@web/api/routes/gate-desk";
import { useRemote } from "@web/hooks/useRemote";
import { useState } from "react";

const KEY = "neighborhood.gate";

export type DeviceGate = {
  /** The gates people work at. */
  gates: GateResponse[];
  /** Where this device is. Absent when nobody said so, or the community set up no gate. */
  gateId?: string;
  chooseGate: (id: string) => void;
};

/** The gate this device is at, which stays the same for whoever signs in on it. */
export function useGate(): DeviceGate {
  const { data } = useRemote("gates", fetchGates);
  const [chosen, setChosen] = useState(() => localStorage.getItem(KEY));
  const gates = (data ?? []).filter(({ closedAt }) => !closedAt);
  const known =
    gates.find(({ id }) => id === chosen) ?? (gates.length === 1 ? gates[0] : undefined);
  return {
    gates,
    gateId: known?.id,
    chooseGate: (id) => {
      localStorage.setItem(KEY, id);
      setChosen(id);
    },
  };
}
