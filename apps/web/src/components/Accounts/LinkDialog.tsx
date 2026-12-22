import type { EnrollmentResponse } from "@rsauth/contracts";
import Button from "@web/components/Button/Button";
import { Modal } from "@web/components/Modal/Modal";
import { formatMoment } from "@web/format";
import path from "@web/routes/path";
import { type FC, useState } from "react";

/** The link with which a person sets their password. It is shown once. */
export const LinkDialog: FC<{ enrollment: EnrollmentResponse; onClose: () => void }> = ({
  enrollment: { user, enrollment, expiresAt },
  onClose,
}) => {
  const [isCopied, setIsCopied] = useState(false);
  const link = `${window.location.origin}${path.enroll}#${enrollment}`;
  return (
    <Modal
      title={`Link for ${user.displayName}`}
      onClose={onClose}
      footer={
        <Button onClick={() => navigator.clipboard.writeText(link).then(() => setIsCopied(true))}>
          {isCopied ? "Copied" : "Copy Link"}
        </Button>
      }
    >
      <p>
        Give this link only to {user.displayName}. They set their password with it and then sign in
        as <strong>{user.username}</strong>. It works once, until {formatMoment(expiresAt)}.
      </p>
      <output className="mt-3 block rounded-lg border border-line bg-side p-3 font-mono text-[13px] break-all select-all">
        {link}
      </output>
    </Modal>
  );
};
