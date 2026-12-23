import type { DeviceGate } from "@web/components/Gate/useGate";
import type { FC } from "react";

/** Says at which gate this device is. A community with one gate needs no answer. */
export const GatePicker: FC<{ gate: DeviceGate }> = ({ gate: { gates, gateId, chooseGate } }) =>
  gates.length > 1 && (
    <select
      aria-label="This Device Is At"
      className="field-input w-auto sm:h-8 sm:text-[13px]"
      value={gateId ?? ""}
      onChange={(event) => chooseGate(event.target.value)}
    >
      {!gateId && <option value="">Choose This Gate</option>}
      {gates.map(({ id, name }) => (
        <option key={id} value={id}>
          {name}
        </option>
      ))}
    </select>
  );
