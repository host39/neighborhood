import Button from "@web/components/Button/Button";
import { type FC, useState } from "react";

type RecoveryKeyProps = {
  value: string;
  isSaved: boolean;
  onSaved: (isSaved: boolean) => void;
};

function download(value: string): void {
  const url = URL.createObjectURL(new Blob([`Neighborhood Recovery Key\n\n${value}\n`]));
  const link = document.createElement("a");
  link.href = url;
  link.download = "Neighborhood Recovery Key.txt";
  link.click();
  URL.revokeObjectURL(url);
}

/** Shows a recovery key the only time it can be seen. */
export const RecoveryKey: FC<RecoveryKeyProps> = ({ value, isSaved, onSaved }) => {
  const [isCopied, setIsCopied] = useState(false);
  return (
    <div className="flex flex-col gap-4">
      <p>
        This key opens your messages if your password is reset. Nobody can show it to you again, and
        without either of them your messages are lost.
      </p>
      <output className="rounded-lg border border-line bg-side p-3.5 text-center font-mono text-[15px] leading-7 break-words select-all">
        {value}
      </output>
      <div className="flex flex-wrap gap-2">
        <Button
          variant="secondary"
          onClick={() => navigator.clipboard.writeText(value).then(() => setIsCopied(true))}
        >
          {isCopied ? "Copied" : "Copy"}
        </Button>
        <Button variant="secondary" onClick={() => download(value)}>
          Download
        </Button>
      </div>
      <label className="flex min-h-11 items-center gap-2.5 sm:min-h-0">
        <input
          type="checkbox"
          className="size-4 accent-accent"
          checked={isSaved}
          onChange={(event) => onSaved(event.target.checked)}
        />
        I saved this key in a safe place.
      </label>
    </div>
  );
};
