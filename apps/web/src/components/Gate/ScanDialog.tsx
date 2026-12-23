import { scanQr } from "@web/components/Gate/qr";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { log } from "@web/logging";
import { type FC, useEffect, useRef, useState } from "react";

type ScanDialogProps = {
  onCode: (code: string) => void;
  onClose: () => void;
};

/** Reads the QR code of a pass with the camera of this device. */
export const ScanDialog: FC<ScanDialogProps> = ({ onCode, onClose }) => {
  const video = useRef<HTMLVideoElement>(null);
  const [isBlocked, setIsBlocked] = useState(false);
  const latest = useRef(onCode);
  latest.current = onCode;

  useEffect(() => {
    const end = new AbortController();
    const scan = async (screen: HTMLVideoElement) => {
      try {
        const code = await scanQr(screen, end.signal);
        if (code && !end.signal.aborted) {
          latest.current(code);
        }
      } catch (reason) {
        if (!end.signal.aborted) {
          log("warn", "web.scan.failed", { reason: String(reason) });
          setIsBlocked(true);
        }
      }
    };
    if (video.current) {
      scan(video.current);
    }
    return () => end.abort();
  }, []);

  return (
    <Modal title="Scan QR Code" onClose={onClose}>
      {isBlocked ? (
        <Notice tone="error">
          The camera cannot be used. Allow it in the browser, or type the code instead.
        </Notice>
      ) : (
        <>
          <video
            ref={video}
            muted
            playsInline
            aria-label="Camera"
            className="aspect-square w-full rounded-lg bg-hover object-cover"
          />
          <p className="mt-3 text-center text-muted">Hold the code of the pass in the picture.</p>
        </>
      )}
    </Modal>
  );
};
