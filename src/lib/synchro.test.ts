import { describe, expect, it } from "vitest";
import type { EtatSynchro } from "./api";
import { aEnvoyer, indicateur, suiviVide } from "./synchro";

const propre: EtatSynchro = { depot: true, distant: "git@github.com:u/notes.git", modifications: 0, a_envoyer: 0, conflit: false };
const secret = { chemin: "a.md", ligne: 3, regle: "Token GitHub", extrait: "ghp_…", empreinte: "ab" };

describe("indicateur", () => {
  it("distingue les états courants", () => {
    expect(indicateur(undefined).voyant).toBe("inconnu");
    expect(indicateur({ ...suiviVide(), etat: propre })).toMatchObject({ voyant: "a-jour", libelle: "À jour" });
    expect(indicateur({ ...suiviVide(), etat: { ...propre, distant: null } }).voyant).toBe("local");
    expect(indicateur({ ...suiviVide(), etat: { ...propre, depot: false } }).libelle).toBe("Non synchronisé");
  });

  it("détaille les modifications locales", () => {
    const i = indicateur({ ...suiviVide(), etat: { ...propre, modifications: 2, a_envoyer: 1 } });
    expect(i).toMatchObject({ voyant: "modifications", detail: "2 fichiers modifiés, 1 commit à envoyer." });
  });

  it("donne la priorité au plus urgent", () => {
    const tout = { etat: { ...propre, conflit: true, modifications: 1 }, enCours: false, erreur: "réseau", secrets: [secret] };
    expect(indicateur({ ...tout, enCours: true }).voyant).toBe("en-cours");
    expect(indicateur(tout).voyant).toBe("conflit");
    expect(indicateur({ ...tout, etat: propre }).voyant).toBe("secrets");
    expect(indicateur({ ...tout, etat: propre, secrets: [] })).toMatchObject({ voyant: "erreur", detail: "réseau" });
  });
});

describe("aEnvoyer", () => {
  it("vise les espaces qui ont du travail en attente, sauf conflit", () => {
    expect(aEnvoyer(propre)).toBe(false);
    expect(aEnvoyer({ ...propre, modifications: 1 })).toBe(true);
    expect(aEnvoyer({ ...propre, a_envoyer: 1 })).toBe(true);
    expect(aEnvoyer({ ...propre, depot: false })).toBe(true);
    expect(aEnvoyer({ ...propre, modifications: 1, conflit: true })).toBe(false);
  });
});
