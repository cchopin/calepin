// Images collées depuis le presse-papiers.

const EXTENSIONS: Record<string, string> = {
  "image/png": "png",
  "image/jpeg": "jpg",
  "image/gif": "gif",
  "image/webp": "webp",
};

/** Nom horodaté d'une capture, sans extension : `capture-AAAAMMJJ-HHMMSS`. */
export function nomCapture(date: Date): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return (
    `capture-${date.getFullYear()}${p(date.getMonth() + 1)}${p(date.getDate())}` +
    `-${p(date.getHours())}${p(date.getMinutes())}${p(date.getSeconds())}`
  );
}

/**
 * Image du presse-papiers, s'il ne contient que cela. Un tableau copié depuis Excel
 * fournit à la fois du texte et une image : le texte l'emporte.
 */
export function imageCollee(donnees: DataTransfer | null): File | null {
  if (!donnees) return null;
  if (donnees.getData("text/plain") !== "" || donnees.getData("text/html") !== "") return null;
  for (const element of donnees.items) {
    if (element.kind === "file" && element.type.startsWith("image/")) return element.getAsFile();
  }
  return null;
}

/** Octets et extension à enregistrer. Les formats peu courants (TIFF) sont convertis en PNG. */
export async function preparerImage(fichier: File): Promise<{ octets: Uint8Array; extension: string }> {
  const extension = EXTENSIONS[fichier.type];
  if (extension) return { octets: new Uint8Array(await fichier.arrayBuffer()), extension };
  const image = await createImageBitmap(fichier);
  const toile = document.createElement("canvas");
  toile.width = image.width;
  toile.height = image.height;
  toile.getContext("2d")!.drawImage(image, 0, 0);
  const png = await new Promise<Blob | null>((resolve) => toile.toBlob(resolve, "image/png"));
  if (!png) throw new Error("format d'image non pris en charge");
  return { octets: new Uint8Array(await png.arrayBuffer()), extension: "png" };
}
