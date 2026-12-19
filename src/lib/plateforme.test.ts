import { describe, expect, it } from "vitest";
import { s, systemeDe, touchePrincipale } from "./plateforme";

describe("textes selon le système", () => {
  it("laisse les textes tels quels sur un Mac", () => {
    expect(s("Fermer l'onglet (Cmd+W)", "mac")).toBe("Fermer l'onglet (Cmd+W)");
    expect(s("rangé dans le Trousseau de ce Mac", "mac")).toBe("rangé dans le Trousseau de ce Mac");
  });

  it("nomme les touches de Windows", () => {
    expect(s("Fermer l'onglet (Cmd+W)", "windows")).toBe("Fermer l'onglet (Ctrl+W)");
    expect(s("Cmd+Option+Gauche / Droite", "windows")).toBe("Ctrl+Alt+Gauche / Droite");
    expect(s("Cmd Maj F", "windows")).toBe("Ctrl Maj F");
  });

  it("emploie le vocabulaire de Windows", () => {
    expect(s("Le token est rangé dans le Trousseau de macOS.", "windows")).toBe(
      "Le token est rangé dans le Gestionnaire d'identification de Windows.",
    );
    expect(s("La clé est dans le Trousseau de ce Mac.", "windows")).toBe(
      "La clé est dans le Gestionnaire d'identification de ce PC.",
    );
    expect(s("Ce Mac et vos autres Mac", "windows")).toBe("Ce PC et vos autres ordinateurs");
    expect(s("Une notification de macOS", "windows")).toBe("Une notification de Windows");
  });

  it("ne touche pas aux mots qui ressemblent", () => {
    expect(s("Options de la commande", "windows")).toBe("Options de la commande");
  });
});

describe("sous Linux", () => {
  it("reconnaît le système à la signature du navigateur", () => {
    expect(systemeDe("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15")).toBe("linux");
    expect(systemeDe("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")).toBe("windows");
    expect(systemeDe("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15")).toBe("mac");
  });

  it("nomme les touches comme sous Windows et garde le mot trousseau", () => {
    expect(s("Fermer l'onglet (Cmd+W)", "linux")).toBe("Fermer l'onglet (Ctrl+W)");
    expect(s("La clé est dans le Trousseau de ce Mac.", "linux")).toBe("La clé est dans le Trousseau de ce PC.");
    expect(s("Le token est rangé dans le Trousseau de macOS.", "linux")).toBe("Le token est rangé dans le Trousseau du système.");
    expect(s("The key is in the Keychain of this Mac.", "linux")).toBe("The key is in the keyring of this PC.");
    expect(s("Une notification de macOS", "linux")).toBe("Une notification de Linux");
  });
});

describe("touche principale", () => {
  it("est Cmd sur un Mac et Ctrl sous Windows", () => {
    expect(touchePrincipale({ metaKey: true, ctrlKey: false }, false)).toBe(true);
    expect(touchePrincipale({ metaKey: false, ctrlKey: true }, false)).toBe(false);
    expect(touchePrincipale({ metaKey: false, ctrlKey: true }, true)).toBe(true);
  });
});
