// Ce qui change d'un système à l'autre dans l'interface : nom des touches, vocabulaire.

export const estWindows = typeof navigator !== "undefined" && /Windows/.test(navigator.userAgent);

/** Vrai si la touche principale des raccourcis est enfoncée : Cmd sur un Mac, Ctrl sous Windows. */
export function touchePrincipale(e: { metaKey: boolean; ctrlKey: boolean }, windows = estWindows): boolean {
  return windows ? e.ctrlKey : e.metaKey;
}

/** Les textes sont écrits pour macOS ; voici ce qui se dit autrement sous Windows, en français puis en anglais. */
const VOCABULAIRE: [RegExp, string][] = [
  [/Trousseau(?: de)? macOS/g, "Gestionnaire d'identification de Windows"],
  [/Trousseau/g, "Gestionnaire d'identification"],
  [/vos autres Mac/g, "vos autres ordinateurs"],
  [/\b([cC])e Mac\b/g, "$1e PC"],
  [/macOS/g, "Windows"],
  [/barre de menus/g, "zone de notification"],
  [/macOS Keychain/g, "Windows Credential Manager"],
  [/Keychain/g, "Credential Manager"],
  [/your other Macs/g, "your other computers"],
  [/menu bar/g, "notification area"],
  [/\bMac\b/g, "PC"],
  [/\bCmd\b/g, "Ctrl"],
  [/\bOption\b/g, "Alt"],
];

/** Texte d'interface tel qu'il se lit sur ce système. */
export function s(texte: string, windows = estWindows): string {
  if (!windows) return texte;
  return VOCABULAIRE.reduce((courant, [motif, remplacement]) => courant.replace(motif, remplacement), texte);
}
