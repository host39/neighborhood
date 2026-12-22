const SIDE_MAX = 1024;
const QUALITY = 0.7;

/** A photo of the camera in a size that a phone sends quickly. The server takes at most 2 MB. */
export async function shrinkPhoto(file: File): Promise<Blob> {
  const image = await createImageBitmap(file);
  const scale = Math.min(1, SIDE_MAX / Math.max(image.width, image.height));
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(image.width * scale);
  canvas.height = Math.round(image.height * scale);
  canvas.getContext("2d")?.drawImage(image, 0, 0, canvas.width, canvas.height);
  image.close();
  return new Promise((resolve, reject) => {
    canvas.toBlob(
      (blob) => (blob ? resolve(blob) : reject(new Error("web.photo.failed"))),
      "image/jpeg",
      QUALITY
    );
  });
}
