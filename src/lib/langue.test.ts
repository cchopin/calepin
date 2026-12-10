import { afterEach, describe, expect, it } from "vitest";
import { definirLangue, langueVoulue, remplir, touches, tr, traduireErreur } from "./langue";
import { EN } from "./langues/en";
import { ERREURS_EN } from "./langues/erreurs-en";

afterEach(() => definirLangue("fr"));

/** Sources de l'interface, hors tests et dictionnaires. */
const INTERFACE = Object.entries(import.meta.glob<string>(["../**/*.ts", "../**/*.svelte"], { query: "?raw", import: "default", eager: true }))
  .filter(([chemin]) => !chemin.includes(".test.") && !chemin.includes("/langues/"))
  .map(([, source]) => source);
const RUST = Object.values(import.meta.glob<string>("../../src-tauri/src/*.rs", { query: "?raw", import: "default", eager: true }));

/** Textes passés à `tr("...")` dans le code de l'interface. */
function textesDuCode(): Set<string> {
  const textes = new Set<string>();
  for (const source of INTERFACE) {
    for (const trouve of source.matchAll(/(?<![\w.])tr\(\s*("(?:[^"\\]|\\.)*")/g)) {
      textes.add(JSON.parse(trouve[1]) as string);
    }
  }
  return textes;
}

describe("langue de l'interface", () => {
  it("suit le réglage, sinon le système", () => {
    expect(langueVoulue("en", "fr-FR")).toBe("en");
    expect(langueVoulue("fr", "en-US")).toBe("fr");
    expect(langueVoulue(null, "fr-CA")).toBe("fr");
    expect(langueVoulue(undefined, "de-DE")).toBe("en");
  });

  it("laisse le français tel quel et remplit les valeurs", () => {
    expect(tr("Version {0} disponible", "0.6.0")).toBe("Version 0.6.0 disponible");
    expect(remplir("{0} sur {1}", [1, 3])).toBe("1 sur 3");
    expect(remplir("{0} et {1}", ["a"])).toBe("a et {1}");
  });

  it("traduit en anglais, et garde le français d'un texte inconnu", () => {
    definirLangue("en");
    expect(tr("Version {0} disponible", "0.6.0")).toBe("Version 0.6.0 available");
    expect(tr("Texte sans traduction")).toBe("Texte sans traduction");
    expect(touches("Cmd+Maj+F")).toBe("Cmd+Shift+F");
    expect(touches("Cmd+Option+Gauche / Droite")).toBe("Cmd+Option+Left / Right");
  });

  it("a une traduction pour chaque texte du code", () => {
    const manquants = [...textesDuCode()].filter((texte) => !(texte in EN));
    expect(manquants).toEqual([]);
  });

  it("n'a pas de traduction orpheline", () => {
    const code = textesDuCode();
    // Textes dont la clé est calculée : genres de la palette.
    const calcules = new Set(["Commande", "Note", "Récente", "Titre", "Modèle", "Créer", "Espace", "Dossier"]);
    expect(Object.keys(EN).filter((texte) => !code.has(texte) && !calcules.has(texte))).toEqual([]);
  });

  it("garde les mêmes valeurs à insérer dans les deux langues", () => {
    const trous = (texte: string) => [...texte.matchAll(/\{\d+\}/g)].map((t) => t[0]).sort().join();
    for (const [francais, anglais] of [...Object.entries(EN), ...ERREURS_EN]) {
      expect(trous(anglais), francais).toBe(trous(francais));
    }
  });

  it("n'emploie ni tiret long ni lettre accentuée en anglais", () => {
    for (const anglais of [...Object.values(EN), ...ERREURS_EN.map(([, t]) => t)]) {
      expect(anglais).not.toMatch(/[—–éèêàùçôîû«»]/);
    }
  });
});

/** Messages d'erreur écrits dans le code Rust, les valeurs insérées remplacées par `{n}`. */
function messagesRust(): string[] {
  const messages = new Set<string>();
  for (const fichier of RUST) {
    const source = fichier.split("#[cfg(test)]\nmod tests")[0];
    const motifs = [
      /Erreur::message\(\s*(?:format!\(\s*)?"((?:[^"\\]|\\.)*)"/g,
      /#\[error\("((?:[^"\\]|\\.)*)"\)\]/g,
    ];
    for (const motif of motifs) {
      for (const trouve of source.matchAll(motif)) {
        let n = 0;
        messages.add((JSON.parse(`"${trouve[1]}"`) as string).replace(/\{[^}]*\}/g, () => `{${n++}}`));
      }
    }
  }
  return [...messages];
}

describe("messages d'erreur", () => {
  it("restent en français quand l'interface est en français", () => {
    expect(traduireErreur("espace inconnu : pro")).toBe("espace inconnu : pro");
  });

  it("sont traduits, valeurs comprises", () => {
    definirLangue("en");
    expect(traduireErreur("espace inconnu : pro")).toBe("unknown space: pro");
    expect(traduireErreur("note du jour non créée : accès au fichier impossible : disque plein")).toBe(
      "today's note was not created: the file cannot be accessed: disque plein",
    );
    expect(traduireErreur("message jamais vu")).toBe("message jamais vu");
  });

  it("ont tous une traduction", () => {
    definirLangue("en");
    const manquants = messagesRust().filter((message) => message !== "{0}").filter((message) => {
      const exemple = message.replace(/\{\d+\}/g, "X");
      return traduireErreur(exemple) === exemple;
    });
    expect(manquants).toEqual([]);
  });
});
