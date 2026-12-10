import { tr } from "../langue";
// Images collées depuis le presse-papiers ou déposées dans la note.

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
 * Nom, sans extension, sous lequel enregistrer une image. Un fichier déposé garde son nom,
 * débarrassé des caractères gênants dans un lien ; une capture sans nom reçoit un nom horodaté.
 */
export function nomImage(nomOrigine: string, date: Date): string {
  const base = nomOrigine
    .replace(/\.[a-z0-9]+$/i, "")
    .normalize("NFC")
    .replace(/[^\p{L}\p{N}_-]+/gu, "-")
    .replace(/^-+|-+$/g, "");
  // Le presse-papiers nomme toutes les captures « image.png ».
  return base === "" || base.toLowerCase() === "image" ? nomCapture(date) : base;
}

/** Nom sous lequel enregistrer une pièce jointe : celui du fichier, nettoyé, extension gardée. */
export function nomPiece(nomOrigine: string, date: Date): string {
  const extension = /\.([a-z0-9]+)$/i.exec(nomOrigine)?.[1].toLowerCase();
  const base = nomImage(nomOrigine, date);
  return extension ? `${base}.${extension}` : base;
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

/** Images parmi les fichiers déposés. */
export function imagesDeposees(donnees: DataTransfer | null): File[] {
  return [...(donnees?.files ?? [])].filter((f) => f.type.startsWith("image/"));
}

/** Octets et extension à enregistrer. Les formats peu courants (TIFF, HEIC) sont convertis en PNG. */
export async function preparerImage(fichier: File): Promise<{ octets: Uint8Array; extension: string }> {
  const extension = EXTENSIONS[fichier.type];
  if (extension) return { octets: new Uint8Array(await fichier.arrayBuffer()), extension };
  const image = await createImageBitmap(fichier);
  const toile = document.createElement("canvas");
  toile.width = image.width;
  toile.height = image.height;
  toile.getContext("2d")!.drawImage(image, 0, 0);
  const png = await new Promise<Blob | null>((resolve) => toile.toBlob(resolve, "image/png"));
  if (!png) throw new Error(tr("format d'image non pris en charge"));
  return { octets: new Uint8Array(await png.arrayBuffer()), extension: "png" };
}
