import Button from "@web/components/Button/Button";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { useAction } from "@web/hooks/useAction";
import type { FC, ReactNode } from "react";

type FormDialogProps = {
  title: string;
  /** What the button says. */
  action: string;
  isDanger?: boolean;
  isReady?: boolean;
  /** The dialog closes when this works, and otherwise says why not. */
  onSubmit: () => Promise<unknown>;
  onClose: () => void;
  /** What happens instead of closing when it worked. */
  onDone?: () => void;
  children?: ReactNode;
};

/** A dialog that does one thing. */
export const FormDialog: FC<FormDialogProps> = ({
  title,
  action,
  isDanger = false,
  isReady = true,
  onSubmit,
  onClose,
  onDone = onClose,
  children,
}) => {
  const { isRunning, error, run } = useAction();
  return (
    <Modal
      title={title}
      onClose={onClose}
      onSubmit={async () => {
        if (await run(onSubmit)) {
          onDone();
        }
      }}
      footer={
        <>
          <Button variant="secondary" onClick={onClose}>
            Cancel
          </Button>
          <Button
            type="submit"
            variant={isDanger ? "danger" : "primary"}
            disabled={isRunning || !isReady}
          >
            {action}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        {children}
        {error && <Notice tone="error">{error}</Notice>}
      </div>
    </Modal>
  );
};
