// Raccourcis clavier globaux : de la frappe à la notation de Tauri, et de celle-ci au texte affiché.

import { horsMac, s, SYSTEME, type Systeme } from "./plateforme";

export interface Frappe {
  metaKey: boolean;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  /** Touche physique, comme `KeyM` ou `F5`. */
  code: string;
}

function touche(code: string): string | null {
  const lettre = /^Key([A-Z])$/.exec(code);
  if (lettre) return lettre[1];
  const chiffre = /^Digit(\d)$/.exec(code);
  if (chiffre) return chiffre[1];
  return /^F([1-9]|1\d)$/.test(code) ? code : null;
}

/**
 * Raccourci correspondant à la frappe, ou `null` tant qu'elle n'en forme pas un : il faut une
 * lettre, un chiffre ou une touche de fonction, avec Cmd, Ctrl ou Option (sauf touche de fonction).
 */
export function depuisFrappe(frappe: Frappe, ctrl = horsMac): string | null {
  const principale = touche(frappe.code);
  if (!principale) return null;
  const fonction = principale.startsWith("F") && principale.length > 1;
  if (!frappe.metaKey && !frappe.ctrlKey && !frappe.altKey && !fonction) return null;
  // Hors d'un Mac, Ctrl tient le rôle de Cmd.
  return [
    (ctrl ? frappe.ctrlKey : frappe.metaKey) ? "CmdOrCtrl" : null,
    frappe.ctrlKey && !ctrl ? "Ctrl" : null,
    frappe.altKey ? "Alt" : null,
    frappe.shiftKey ? "Shift" : null,
    principale,
  ]
    .filter((partie) => partie !== null)
    .join("+");
}

const NOMS: Record<string, string> = {
  cmdorctrl: "Cmd",
  commandorcontrol: "Cmd",
  cmd: "Cmd",
  command: "Cmd",
  super: "Cmd",
  ctrl: "Ctrl",
  control: "Ctrl",
  alt: "Option",
  option: "Option",
  shift: "Maj",
};

/** Texte affiché pour un raccourci noté comme `CmdOrCtrl+Shift+M`. */
export function lisible(raccourci: string, systeme: Systeme = SYSTEME): string {
  const texte = raccourci
    .split("+")
    .map((partie) => partie.trim())
    .filter((partie) => partie !== "")
    .map((partie) => NOMS[partie.toLowerCase()] ?? partie)
    .join("+");
  return s(texte, systeme);
}
