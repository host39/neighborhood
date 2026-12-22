import { FormDialog } from "@web/components/Modal/FormDialog";
import { Notice } from "@web/components/Notice/Notice";
import { acceptPeer, ownCode, type Peer } from "@web/encryption/conversations";
import { useRemote } from "@web/hooks/useRemote";
import { type FC, useState } from "react";

const Code: FC<{ title: string; value?: string }> = ({ title, value }) => (
  <div>
    <h3 className="field-label">{title}</h3>
    <output className="mt-1 block rounded-lg border border-line bg-side p-3 text-center font-mono text-base leading-7 tabular-nums select-all">
      {value ?? "…"}
    </output>
  </div>
);

type CodeDialogProps = {
  userId: string;
  name: string;
  peer: Peer;
  onAccepted: () => void;
  onClose: () => void;
};

/** Lets two neighbors find out that nobody put another key in between. */
export const CodeDialog: FC<CodeDialogProps> = ({ userId, name, peer, onAccepted, onClose }) => {
  const { data: own } = useRemote("own-code", ownCode);
  const [isCompared, setIsCompared] = useState(false);
  const isChanged = peer.familiarity === "changed";
  return (
    <FormDialog
      title={isChanged ? "Check the New Key" : "Compare Codes"}
      action={isChanged && !isCompared ? "Accept Without Comparing" : "The Codes Match"}
      isDanger={isChanged && !isCompared}
      isReady={isChanged || isCompared}
      onSubmit={async () => {
        await acceptPeer(userId, peer, isCompared);
        onAccepted();
      }}
      onClose={onClose}
    >
      {isChanged && (
        <Notice tone="warning">
          The key of {name} is not the one you accepted. They may have started over with a new key,
          or somebody may be trying to read your messages.
        </Notice>
      )}
      <p>Meet {name} or call them, and compare both codes. They see the same ones.</p>
      <Code title={`Code of ${name}`} value={peer.code} />
      <Code title="Your Code" value={own} />
      <label className="flex min-h-11 items-center gap-2.5 sm:min-h-0">
        <input
          type="checkbox"
          className="size-4 accent-accent"
          checked={isCompared}
          onChange={(event) => setIsCompared(event.target.checked)}
        />
        We compared the codes and they match.
      </label>
    </FormDialog>
  );
};
