import { describe, expect, it } from "vitest";
import { Annuaire, cle, liensDeLigne, separerEspace, tagsDeLigne, titreDe } from "./liens-internes";

describe("cle", () => {
  it("ignore la casse et les accents, composés ou non", () => {
    expect(cle(" Comité Sécurité ")).toBe("comite securite");
    expect(cle("Comite\u0301")).toBe("comite");
    expect(titreDe("Réunions/Point.MD")).toBe("Point");
  });
});

describe("liensDeLigne", () => {
  it("repère la cible et le texte à afficher", () => {
    const ligne = "Voir [[Sauvegardes]] et [[mssql/Index|les index]].";
    const [a, b] = liensDeLigne(ligne);
    expect(a.cible).toBe("Sauvegardes");
    expect(ligne.slice(a.debut, a.fin)).toBe("[[Sauvegardes]]");
    expect(ligne.slice(a.debutTexte, a.finTexte)).toBe("Sauvegardes");
    expect(b.cible).toBe("mssql/Index");
    expect(ligne.slice(b.debutTexte, b.finTexte)).toBe("les index");
  });
  it("retire l'ancre de la cible et écarte les liens vides", () => {
    const ligne = "[[ Plan #Étapes ]] puis [[#ici]], [[]] et [[A|]]";
    const liens = liensDeLigne(ligne);
    expect(liens.map((l) => l.cible)).toEqual(["Plan", "A"]);
    expect(ligne.slice(liens[0].debutTexte, liens[0].finTexte)).toBe(" Plan #Étapes ");
    expect(ligne.slice(liens[1].debutTexte, liens[1].finTexte)).toBe("A|");
  });
});

describe("tagsDeLigne", () => {
  it("repère les tags, pas les titres, les numéros ni les ancres", () => {
    const ligne = "Un #Incident (#p1) et #projet/alpha-, pas #123 ni a#b ni http://x/#ancre";
    const tags = tagsDeLigne(ligne);
    expect(tags.map((t) => t.tag)).toEqual(["incident", "p1", "projet/alpha"]);
    expect(tags.map((t) => ligne.slice(t.debut, t.fin))).toEqual(["#Incident", "#p1", "#projet/alpha"]);
    expect(tagsDeLigne("# Titre")).toEqual([]);
    expect(tagsDeLigne("#début de ligne")[0].tag).toBe("début");
  });
});

describe("Annuaire", () => {
  const annuaire = new Annuaire(["Plan.md", "Projets/Plan.md", "Projets/Alpha/Plan.md", "Réunions/Comité sécurité.md"]);

  it("résout par titre, puis par proximité", () => {
    expect(annuaire.resoudre("comite securite", "a.md")).toBe("Réunions/Comité sécurité.md");
    expect(annuaire.resoudre("Plan", "a.md")).toBe("Plan.md");
    expect(annuaire.resoudre("Plan", "Projets/b.md")).toBe("Projets/Plan.md");
    expect(annuaire.resoudre("plan.md", "Projets/Alpha/c.md")).toBe("Projets/Alpha/Plan.md");
    expect(annuaire.resoudre("Absent", "a.md")).toBeNull();
    expect(annuaire.resoudre("  ", "a.md")).toBeNull();
  });
  it("résout par fin de chemin", () => {
    expect(annuaire.resoudre("alpha/plan", "a.md")).toBe("Projets/Alpha/Plan.md");
    expect(annuaire.resoudre("/Projets/Plan", "a.md")).toBe("Projets/Plan.md");
    expect(annuaire.resoudre("ha/Plan", "a.md")).toBeNull();
    // Un chemin complet l'emporte sur la fin d'un autre, même dans le dossier de la note.
    expect(new Annuaire(["Sous/A/Note.md", "A/Note.md"]).resoudre("A/Note", "Sous/A/x.md")).toBe("A/Note.md");
  });
  it("écrit le chemin quand le titre ne suffit pas", () => {
    expect(annuaire.ecrire("Réunions/Comité sécurité.md")).toBe("Comité sécurité");
    expect(annuaire.ecrire("Projets/Plan.md")).toBe("Projets/Plan");
  });
});

describe("separerEspace", () => {
  const espaces = [
    { id: "pro", nom: "Travail" },
    { id: "perso", nom: "Vie privée" },
  ];

  it("reconnaît un espace par son nom ou son identifiant", () => {
    expect(separerEspace("perso:Courses", espaces)).toEqual({ espace: "perso", cible: "Courses" });
    expect(separerEspace("vie privee : Projets/Plan", espaces)).toEqual({ espace: "perso", cible: "Projets/Plan" });
    expect(separerEspace("TRAVAIL:Plan", espaces)).toEqual({ espace: "pro", cible: "Plan" });
  });

  it("laisse les autres cibles telles quelles", () => {
    expect(separerEspace("Plan", espaces)).toBeNull();
    expect(separerEspace("Réunion 10:30", espaces)).toBeNull();
    expect(separerEspace("inconnu:Plan", espaces)).toBeNull();
    expect(separerEspace("pro:", espaces)).toBeNull();
    expect(separerEspace(":Plan", espaces)).toBeNull();
  });
});
