// Ce qui change d'un système à l'autre dans l'interface : nom des touches, vocabulaire.

export type Systeme = "mac" | "windows" | "linux";

/** Système reconnu à la signature du navigateur. Ce qui n'est ni Windows ni Linux est un Mac. */
export function systemeDe(signature: string): Systeme {
  if (/Windows/.test(signature)) return "windows";
  return /Linux|X11/.test(signature) ? "linux" : "mac";
}

export const SYSTEME: Systeme = typeof navigator === "undefined" ? "mac" : systemeDe(navigator.userAgent);

/** Hors d'un Mac, Ctrl tient le rôle de Cmd et le système dessine sa propre barre de titre. */
export const horsMac = SYSTEME !== "mac";

/** Vrai si la touche principale des raccourcis est enfoncée : Cmd sur un Mac, Ctrl ailleurs. */
export function touchePrincipale(e: { metaKey: boolean; ctrlKey: boolean }, ctrl = horsMac): boolean {
  return ctrl ? e.ctrlKey : e.metaKey;
}

/** Ce qui se dit de la même façon sous Windows et sous Linux. */
const HORS_MAC: [RegExp, string][] = [
  [/vos autres Mac/g, "vos autres ordinateurs"],
  [/\b([cC])e Mac\b/g, "$1e PC"],
  [/barre de menus/g, "zone de notification"],
  [/your other Macs/g, "your other computers"],
  [/menu bar/g, "notification area"],
  [/\bMac\b/g, "PC"],
  [/\bCmd\b/g, "Ctrl"],
  [/\bOption\b/g, "Alt"],
];

/** Les textes sont écrits pour macOS ; voici ce qui se dit autrement ailleurs, en français puis en anglais. */
const VOCABULAIRE: Record<Exclude<Systeme, "mac">, [RegExp, string][]> = {
  windows: [
    [/Trousseau(?: de)? macOS/g, "Gestionnaire d'identification de Windows"],
    [/Trousseau/g, "Gestionnaire d'identification"],
    [/macOS Keychain/g, "Windows Credential Manager"],
    [/Keychain/g, "Credential Manager"],
    [/macOS/g, "Windows"],
    ...HORS_MAC,
  ],
  // Le coffre des secrets d'un bureau Linux s'appelle aussi un trousseau.
  linux: [
    [/Trousseau(?: de)? macOS/g, "Trousseau du système"],
    [/macOS Keychain/g, "system keyring"],
    [/Keychain/g, "keyring"],
    [/macOS/g, "Linux"],
    ...HORS_MAC,
  ],
};

/** Texte d'interface tel qu'il se lit sur ce système. */
export function s(texte: string, systeme: Systeme = SYSTEME): string {
  if (systeme === "mac") return texte;
  return VOCABULAIRE[systeme].reduce((courant, [motif, remplacement]) => courant.replace(motif, remplacement), texte);
}
