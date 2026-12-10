import { describe, expect, it } from "vitest";
import { s, touchePrincipale } from "./plateforme";

describe("textes selon le système", () => {
  it("laisse les textes tels quels sur un Mac", () => {
    expect(s("Fermer l'onglet (Cmd+W)", false)).toBe("Fermer l'onglet (Cmd+W)");
    expect(s("rangé dans le Trousseau de ce Mac", false)).toBe("rangé dans le Trousseau de ce Mac");
  });

  it("nomme les touches de Windows", () => {
    expect(s("Fermer l'onglet (Cmd+W)", true)).toBe("Fermer l'onglet (Ctrl+W)");
    expect(s("Cmd+Option+Gauche / Droite", true)).toBe("Ctrl+Alt+Gauche / Droite");
    expect(s("Cmd Maj F", true)).toBe("Ctrl Maj F");
  });

  it("emploie le vocabulaire de Windows", () => {
    expect(s("Le token est rangé dans le Trousseau de macOS.", true)).toBe(
      "Le token est rangé dans le Gestionnaire d'identification de Windows.",
    );
    expect(s("La clé est dans le Trousseau de ce Mac.", true)).toBe(
      "La clé est dans le Gestionnaire d'identification de ce PC.",
    );
    expect(s("Ce Mac et vos autres Mac", true)).toBe("Ce PC et vos autres ordinateurs");
    expect(s("Une notification de macOS", true)).toBe("Une notification de Windows");
  });

  it("ne touche pas aux mots qui ressemblent", () => {
    expect(s("Options de la commande", true)).toBe("Options de la commande");
  });
});

describe("touche principale", () => {
  it("est Cmd sur un Mac et Ctrl sous Windows", () => {
    expect(touchePrincipale({ metaKey: true, ctrlKey: false }, false)).toBe(true);
    expect(touchePrincipale({ metaKey: false, ctrlKey: true }, false)).toBe(false);
    expect(touchePrincipale({ metaKey: false, ctrlKey: true }, true)).toBe(true);
  });
});
