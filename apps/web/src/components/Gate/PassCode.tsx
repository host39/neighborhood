import type { PassResponse } from "@neighborhood/contracts";
import Button from "@web/components/Button/Button";
import { QrCode } from "@web/components/Gate/QrCode";
import { Modal } from "@web/components/Modal/Modal";
import { formatCode, formatSpan, formatWeekly } from "@web/format";
import { type FC, useState } from "react";

const when = ({ weekly, validFrom, validUntil }: PassResponse) =>
  weekly ? formatWeekly(weekly) : formatSpan(validFrom, validUntil);

/** The code a visitor shows or says at the gate. */
export const PassCode: FC<{ pass: PassResponse; onClose: () => void }> = ({ pass, onClose }) => {
  const [isCopied, setIsCopied] = useState(false);
  const code = formatCode(pass.code);
  const text = `Your code for the gate is ${code}. Home ${pass.householdLabel}, ${when(pass)}.`;

  const share = async () => {
    if (navigator.share) {
      // Closing the share sheet without a choice is no failure.
      await navigator.share({ text }).catch(() => undefined);
    } else {
      await navigator.clipboard.writeText(text);
      setIsCopied(true);
    }
  };

  return (
    <Modal
      title={`Pass for ${pass.visitorName}`}
      onClose={onClose}
      footer={<Button onClick={share}>{isCopied ? "Copied" : "Share Code"}</Button>}
    >
      <QrCode text={pass.code} label="QR Code of the Pass" className="mx-auto mb-3 w-56" />
      <output className="block rounded-lg border border-line bg-side p-4 text-center font-mono text-3xl font-semibold tracking-wider select-all">
        {code}
      </output>
      <p className="mt-3 text-center text-muted">
        {pass.householdLabel}, {when(pass)}
      </p>
    </Modal>
  );
};
