import { describe, expect, it } from "vitest";
import { compteRendu, lienMailto } from "./compte-rendu";

const NOTE = `---
date: 2026-12-09
heure: "14:00"
participants: ["Alice Martin"]
type: réunion
---
# Comité sécurité

## Ordre du jour

- Revue des accès

## Notes

Discussion libre.

## Décisions

- Rotation des clés tous les 90 jours
* Gel des mises en production le vendredi

## Actions

- [ ] @claire vérifier les sauvegardes (2026-12-15)
- [x] @paul fermer le compte de test
- [ ] 
- une ligne qui n'est pas une action

## Divers

- [ ] hors section
`;

describe("compteRendu", () => {
  it("reprend le titre, la date, les décisions et les actions", () => {
    const { objet, corps } = compteRendu(NOTE, "2026-12-09 - Comité sécurité.md");
    expect(objet).toBe("Compte rendu : Comité sécurité (09/12/2026)");
    expect(corps).toBe(
      [
        "Bonjour,",
        "",
        "Voici le compte rendu de la réunion « Comité sécurité » du 09/12/2026.",
        "",
        "Décisions :",
        "- Rotation des clés tous les 90 jours",
        "- Gel des mises en production le vendredi",
        "",
        "Actions :",
        "- @claire vérifier les sauvegardes (échéance : 15/12/2026)",
        "- @paul fermer le compte de test (fait)",
        "",
        "Bonne journée",
        "",
      ].join("\n"),
    );
  });

  it("se passe d'en-tête et de sections", () => {
    const { objet, corps } = compteRendu("Quelques lignes.\n", "2026-11-02 - Point hebdo.md");
    expect(objet).toBe("Compte rendu : Point hebdo (02/11/2026)");
    expect(corps).toContain("Décisions : aucune.");
    expect(corps).toContain("Actions : aucune.");
    expect(compteRendu("", "idées.md").objet).toBe("Compte rendu : idées");
  });

  it("s'arrête au titre suivant et accepte des sous-titres", () => {
    const note = "## Decisions\n\n### Court terme\n- A\n\n## Suite\n- B\n";
    expect(compteRendu(note, "n.md").corps).toContain("Décisions :\n- A\n\nActions : aucune.");
  });
});

describe("lienMailto", () => {
  it("encode l'objet et le corps, avec des fins de ligne de courrier", () => {
    const lien = lienMailto({ objet: "Compte rendu : A & B", corps: "Bonjour,\nà bientôt" });
    expect(lien).toBe("mailto:?subject=Compte%20rendu%20%3A%20A%20%26%20B&body=Bonjour%2C%0D%0A%C3%A0%20bient%C3%B4t");
  });
});
