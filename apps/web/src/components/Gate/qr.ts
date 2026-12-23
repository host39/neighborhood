// Reads QR codes from the camera. Chrome on Android has a detector of its own, and the other
// browsers load one.

type Detector = { detect: (video: HTMLVideoElement) => Promise<{ rawValue: string }[]> };
type Reader = (video: HTMLVideoElement) => Promise<string | undefined>;

declare global {
  var BarcodeDetector:
    | {
        new (options: { formats: string[] }): Detector;
        getSupportedFormats: () => Promise<string[]>;
      }
    | undefined;
}

const FORMAT = "qr_code";
/** Wide enough to read a code that fills a good part of the picture, and quick to look through. */
const WIDTH = 480;

async function createReader(): Promise<Reader> {
  const formats = await globalThis.BarcodeDetector?.getSupportedFormats();
  if (globalThis.BarcodeDetector && formats?.includes(FORMAT)) {
    const detector = new globalThis.BarcodeDetector({ formats: [FORMAT] });
    return async (video) => (await detector.detect(video))[0]?.rawValue;
  }
  const { default: jsQR } = await import("jsqr");
  const canvas = document.createElement("canvas");
  const context = canvas.getContext("2d", { willReadFrequently: true });
  return async (video) => {
    canvas.width = WIDTH;
    canvas.height = Math.round((WIDTH * video.videoHeight) / video.videoWidth);
    context?.drawImage(video, 0, 0, canvas.width, canvas.height);
    const image = context?.getImageData(0, 0, canvas.width, canvas.height);
    return image && jsQR(image.data, image.width, image.height)?.data;
  };
}

const PAUSE_MS = 150;

/** Shows the camera in `video` until it sees a code. `undefined` once `signal` ends it. */
export async function scanQr(
  video: HTMLVideoElement,
  signal: AbortSignal
): Promise<string | undefined> {
  const stream = await navigator.mediaDevices.getUserMedia({
    video: { facingMode: "environment" },
  });
  try {
    if (signal.aborted) {
      return undefined;
    }
    video.srcObject = stream;
    await video.play();
    const read = await createReader();
    while (!signal.aborted) {
      const text = video.videoWidth > 0 ? await read(video) : undefined;
      if (text) {
        return text;
      }
      await new Promise((resolve) => setTimeout(resolve, PAUSE_MS));
    }
    return undefined;
  } finally {
    for (const track of stream.getTracks()) {
      track.stop();
    }
  }
}
