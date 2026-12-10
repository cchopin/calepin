// @vitest-environment jsdom
import { history } from "@codemirror/commands";
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { yamlFrontmatter } from "@codemirror/lang-yaml";
import { EditorState, type TransactionSpec } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it } from "vitest";
import { actualiserApercu, apercu } from "./apercu";
import { type EntreeMenu, insertionBloc, reformaterTableaux } from "./tableau";

const TABLEAU = ["| Base   | Taille |", "| ------ | -----: |", "| ventes |    120 |", "| rh     |      8 |"].join("\n");
const DOC = `Avant\n\n${TABLEAU}\n\nAprès\n`;

let vue: EditorView | undefined;
let menu: EntreeMenu[] = [];

const langage = () => yamlFrontmatter({ content: markdown({ base: markdownLanguage }) });

let gardees = new Map<string, (number | null)[]>();
const largeurs = {
  lire: (_e: EditorState, entetes: string[]) => gardees.get(entetes.join("|")) ?? null,
  ecrire: (_e: EditorState, entetes: string[], l: (number | null)[]) => void gardees.set(entetes.join("|"), l),
};
let ouverts: string[] = [];
let absentes = ["Absente"];
const lienInterne = { existe: (_e: EditorState, cible: string) => !absentes.includes(cible), ouvrir: (_e: EditorState, cible: string) => void ouverts.push(cible) };

function monter(doc = DOC) {
  const parent = document.body.appendChild(document.createElement("div"));
  vue = new EditorView({
    parent,
    state: EditorState.create({
      doc,
      extensions: [
        history(),
        langage(),
        apercu({ urlImage: () => null, ouvrirLien: () => {}, menu: (_x, _y, entrees) => (menu = entrees), exporter: async () => {}, signaler: () => {}, lienInterne, largeurs }),
      ],
    }),
  });
  return vue;
}

const cellules = (v: EditorView) => [...v.dom.querySelectorAll<HTMLElement>(".cm-cellule")];
const textes = (v: EditorView) => cellules(v).map((c) => c.textContent);
const tableauDe = (v: EditorView) => v.state.doc.toString().split("\n\n")[1];

function saisir(cellule: HTMLElement, texte: string) {
  cellule.focus();
  cellule.textContent = texte;
  cellule.dispatchEvent(new Event("input", { bubbles: true }));
}

function touche(cellule: HTMLElement, key: string, options: KeyboardEventInit = {}) {
  cellule.focus();
  cellule.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...options }));
}

function choisir(v: EditorView, index: number, libelle: string) {
  cellules(v)[index].dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }));
  const entree = menu.find((e) => e.libelle === libelle);
  if (!entree) throw new Error(`entrée absente : ${libelle} (${menu.map((e) => e.libelle).join(", ")})`);
  entree.action();
}

afterEach(() => {
  vue?.destroy();
  document.body.innerHTML = "";
  menu = [];
  ouverts = [];
  gardees = new Map();
  absentes = ["Absente"];
});

describe("grille de tableau", () => {
  it("affiche le tableau à la place du source", () => {
    const v = monter();
    expect(textes(v)).toEqual(["Base", "Taille", "ventes", "120", "rh", "8"]);
    expect(v.dom.querySelectorAll("th")).toHaveLength(2);
    expect(cellules(v)[3].style.textAlign).toBe("right");
    expect(v.contentDOM.textContent).not.toContain("------");
  });

  it("réécrit le source aligné à chaque saisie, sans reconstruire la grille", () => {
    const v = monter();
    const grille = v.dom.querySelector(".cm-tableau")!;
    const cellule = cellules(v)[2];
    saisir(cellule, "ventes_archive ");
    expect(tableauDe(v)).toBe(
      [
        "| Base           | Taille |",
        "| -------------- | -----: |",
        "| ventes_archive |    120 |",
        "| rh             |      8 |",
      ].join("\n"),
    );
    expect(v.dom.querySelector(".cm-tableau")).toBe(grille);
    expect(cellules(v)[2]).toBe(cellule);
    expect(document.activeElement).toBe(cellule);
    // L'espace en cours de frappe n'est pas retiré sous le curseur.
    expect(cellule.textContent).toBe("ventes_archive ");
  });

  it("échappe les barres verticales saisies", () => {
    const v = monter();
    saisir(cellules(v)[4], "a | b");
    expect(tableauDe(v)).toContain("| a \\| b ");
    expect(textes(v)[4]).toBe("a | b");
  });

  it("navigue avec Tab et Maj+Tab", () => {
    const v = monter();
    touche(cellules(v)[0], "Tab");
    expect(document.activeElement).toBe(cellules(v)[1]);
    touche(cellules(v)[1], "Tab");
    expect(document.activeElement).toBe(cellules(v)[2]);
    touche(cellules(v)[2], "Tab", { shiftKey: true });
    expect(document.activeElement).toBe(cellules(v)[1]);
  });

  it("ajoute une ligne avec Tab dans la dernière cellule", () => {
    const v = monter();
    touche(cellules(v)[5], "Tab");
    expect(textes(v)).toEqual(["Base", "Taille", "ventes", "120", "rh", "8", "", ""]);
    expect(document.activeElement).toBe(cellules(v)[6]);
    expect(tableauDe(v).split("\n")).toHaveLength(5);
  });

  it("insère une ligne avec Entrée en fin de ligne", () => {
    const v = monter();
    touche(cellules(v)[3], "Enter");
    expect(textes(v)).toEqual(["Base", "Taille", "ventes", "120", "", "", "rh", "8"]);
    expect(document.activeElement).toBe(cellules(v)[4]);
  });

  it("descend avec Entrée ailleurs dans la ligne", () => {
    const v = monter();
    touche(cellules(v)[2], "Enter");
    expect(document.activeElement).toBe(cellules(v)[4]);
    expect(v.state.doc.toString()).toBe(DOC);
  });

  it("sort du tableau avec les flèches et Échap", () => {
    const v = monter();
    touche(cellules(v)[4], "ArrowDown");
    expect(v.state.selection.main.head).toBe(DOC.indexOf("Après") - 1);
    touche(cellules(v)[0], "ArrowUp");
    expect(v.state.selection.main.head).toBe(DOC.indexOf(TABLEAU) - 1);
    touche(cellules(v)[2], "ArrowDown");
    expect(document.activeElement).toBe(cellules(v)[4]);
  });

  it("trie au clic sur l'en-tête, puis inverse", () => {
    const v = monter();
    const tri = () => v.dom.querySelectorAll<HTMLElement>(".cm-tri")[1];
    tri().click();
    expect(textes(v)).toEqual(["Base", "Taille", "rh", "8", "ventes", "120"]);
    expect(tri().textContent).toBe("↑");
    tri().click();
    expect(textes(v)).toEqual(["Base", "Taille", "ventes", "120", "rh", "8"]);
    expect(tri().textContent).toBe("↓");
    expect(tableauDe(v)).toBe(TABLEAU);
  });

  it("insère, déplace et supprime par le menu contextuel", () => {
    const v = monter();
    choisir(v, 2, "Insérer une colonne à droite");
    expect(textes(v)).toEqual(["Base", "", "Taille", "ventes", "", "120", "rh", "", "8"]);
    expect(document.activeElement).toBe(cellules(v)[4]);

    choisir(v, 4, "Supprimer la colonne");
    expect(tableauDe(v)).toBe(TABLEAU);

    choisir(v, 4, "Déplacer la ligne vers le haut");
    expect(textes(v)).toEqual(["Base", "Taille", "rh", "8", "ventes", "120"]);

    choisir(v, 0, "Déplacer la colonne vers la droite");
    expect(textes(v)).toEqual(["Taille", "Base", "8", "rh", "120", "ventes"]);
    expect(tableauDe(v).split("\n")[1]).toBe("| -----: | ------ |");

    choisir(v, 2, "Insérer une ligne au-dessus");
    expect(textes(v).slice(2, 4)).toEqual(["", ""]);
    choisir(v, 2, "Supprimer la ligne");
    expect(textes(v)).toEqual(["Taille", "Base", "8", "rh", "120", "ventes"]);
  });

  it("propose un menu adapté à l'en-tête", () => {
    const v = monter();
    cellules(v)[0].dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }));
    const libelles = menu.map((e) => e.libelle);
    expect(libelles).not.toContain("Insérer une ligne au-dessus");
    expect(libelles).not.toContain("Supprimer la ligne");
    expect(libelles).not.toContain("Déplacer la colonne vers la gauche");
    expect(libelles).toContain("Déplacer la colonne vers la droite");
  });

  it("change l'alignement", () => {
    const v = monter();
    choisir(v, 0, "Centrer");
    expect(tableauDe(v).split("\n")[1]).toBe("| :----: | -----: |");
    expect(cellules(v)[2].style.textAlign).toBe("center");
  });

  it("supprime le tableau entier", () => {
    const v = monter();
    choisir(v, 0, "Supprimer le tableau");
    expect(v.state.doc.toString()).toBe("Avant\n\n\n\nAprès\n");
    expect(v.dom.querySelector(".cm-tableau")).toBeNull();
  });

  it("annule par l'historique de l'éditeur", () => {
    const v = monter();
    saisir(cellules(v)[2], "modifié");
    const annulation = new InputEvent("beforeinput", { inputType: "historyUndo", bubbles: true, cancelable: true });
    cellules(v)[2].dispatchEvent(annulation);
    expect(annulation.defaultPrevented).toBe(true);
    expect(v.state.doc.toString()).toBe(DOC);
    expect(textes(v)[2]).toBe("ventes");
  });

  it("suit les modifications faites ailleurs dans le document", () => {
    const v = monter();
    v.dispatch({ changes: { from: 0, to: 5, insert: "Un titre plus long" } });
    saisir(cellules(v)[5], "9");
    expect(v.state.doc.toString()).toContain("| rh     |      9 |");
    expect(v.state.doc.toString().startsWith("Un titre plus long\n\n| Base")).toBe(true);
  });
});

describe("largeur des colonnes", () => {
  const poignees = (v: EditorView) => [...v.dom.querySelectorAll<HTMLElement>(".cm-poignee")];
  const largeursVues = (v: EditorView) => cellules(v).map((c) => c.style.width);
  const souris = (cible: EventTarget, type: string, x: number) =>
    cible.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, button: 0, clientX: x }));

  it("chaque colonne a sa poignée, et les largeurs gardées sont appliquées à toute la colonne", () => {
    gardees.set("Base|Taille", [180, null]);
    const v = monter();
    expect(poignees(v).length).toBe(2);
    expect(largeursVues(v)).toEqual(["180px", "", "180px", "", "180px", ""]);
  });

  it("glisser une poignée règle la colonne et garde la largeur une fois le geste fini", () => {
    const v = monter();
    souris(poignees(v)[1], "pointerdown", 400);
    souris(window, "pointermove", 520);
    // Dans jsdom la cellule mesure 0 : la largeur vaut le déplacement.
    expect(largeursVues(v)).toEqual(["", "120px", "", "120px", "", "120px"]);
    expect(gardees.size).toBe(0);
    souris(window, "pointermove", 560);
    souris(window, "pointerup", 560);
    expect(gardees.get("Base|Taille")).toEqual([null, 160]);
    // Après le geste, la souris ne règle plus rien.
    souris(window, "pointermove", 900);
    expect(largeursVues(v)[1]).toBe("160px");
    // Le source Markdown n'a pas bougé.
    expect(v.state.doc.toString()).toBe(DOC);
  });

  it("borne la largeur, et un simple clic sur la poignée ne change rien", () => {
    const v = monter();
    souris(poignees(v)[0], "pointerdown", 400);
    souris(window, "pointerup", 400);
    expect(gardees.size).toBe(0);
    souris(poignees(v)[0], "pointerdown", 400);
    souris(window, "pointermove", -5000);
    souris(window, "pointerup", -5000);
    expect(gardees.get("Base|Taille")).toEqual([40, null]);
    souris(poignees(v)[0], "pointerdown", 0);
    souris(window, "pointermove", 99999);
    souris(window, "pointerup", 99999);
    expect(gardees.get("Base|Taille")).toEqual([900, null]);
  });

  it("un double-clic rend à la colonne sa largeur naturelle", () => {
    gardees.set("Base|Taille", [180, 90]);
    const v = monter();
    poignees(v)[0].dispatchEvent(new MouseEvent("dblclick", { bubbles: true, cancelable: true }));
    expect(gardees.get("Base|Taille")).toEqual([null, 90]);
    expect(largeursVues(v)).toEqual(["", "90px", "", "90px", "", "90px"]);
  });

  it("les largeurs suivent la saisie et les lignes ajoutées, pas un tableau aux autres en-têtes", () => {
    gardees.set("Base|Taille", [180, null]);
    const v = monter();
    saisir(cellules(v)[2], "ventes 2026");
    expect(largeursVues(v)[2]).toBe("180px");
    v.dispatch({ changes: { from: v.state.doc.toString().indexOf("\n\nAprès"), insert: "\n| paie | 3 |" } });
    expect(largeursVues(v)).toEqual(["180px", "", "180px", "", "180px", "", "180px", ""]);
    saisir(cellules(v)[0], "Bases");
    expect(largeursVues(v)[0]).toBe("");
  });
});

describe("liens internes dans un tableau", () => {
  const AVEC_LIENS = ["| Sujet | Notes |", "| --- | --- |", "| Infra | [[Réseau]], [[Plan\\|le plan]] et [[Absente]] |"].join("\n");
  const clic = (cible: Element, options: MouseEventInit = {}) =>
    cible.dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true, button: 0, ...options }));

  it("montre les liens sans leurs crochets, et garde le source intact", () => {
    const v = monter(`${AVEC_LIENS}\n`);
    const cellule = cellules(v)[3];
    const liens = [...cellule.querySelectorAll<HTMLElement>(".cm-lien-interne")];
    expect(liens.map((l) => l.textContent)).toEqual(["Réseau", "le plan", "Absente"]);
    expect(liens.map((l) => l.dataset.interne)).toEqual(["Réseau", "Plan", "Absente"]);
    expect(liens.map((l) => l.classList.contains("cm-lien-absent"))).toEqual([false, false, true]);
    // Les crochets sont masqués, pas retirés : la cellule contient toujours le source.
    expect(cellule.textContent).toBe("[[Réseau]], [[Plan|le plan]] et [[Absente]]");
    expect([...cellule.querySelectorAll(".cm-crochet")].map((c) => c.textContent)).toEqual(["[[", "]]", "[[Plan|", "]]", "[[", "]]"]);
    expect(cellules(v)[2].firstElementChild).toBeNull();
  });

  it("reprend l'existence des notes quand la liste des notes arrive ou change", () => {
    absentes = ["Absente", "Réseau"];
    const v = monter(`${AVEC_LIENS}\n`);
    const absents = () => [...cellules(v)[3].querySelectorAll(".cm-lien-interne")].map((l) => l.classList.contains("cm-lien-absent"));
    expect(absents()).toEqual([true, false, true]);
    absentes = [];
    v.dispatch({ effects: actualiserApercu.of(null) });
    expect(absents()).toEqual([false, false, false]);
  });

  it("ouvre la note au clic, mais pas dans la cellule en cours de saisie", () => {
    const v = monter(`${AVEC_LIENS}\n`);
    const cellule = cellules(v)[3];
    clic(cellule.querySelectorAll(".cm-lien-interne")[1]);
    expect(ouverts).toEqual(["Plan"]);
    cellule.focus();
    clic(cellule.querySelectorAll(".cm-lien-interne")[0]);
    expect(ouverts).toEqual(["Plan"]);
    clic(cellule.querySelectorAll(".cm-lien-interne")[0], { metaKey: true });
    expect(ouverts).toEqual(["Plan", "Réseau"]);
  });

  it("suit la saisie : un lien tapé apparaît en quittant la cellule, un lien effacé disparaît", () => {
    const v = monter(`${AVEC_LIENS}\n`);
    const [, , sujet, notes] = cellules(v);
    saisir(sujet, "Voir [[Réseau]]");
    expect(tableauDeLiens(v)).toContain("| Voir [[Réseau]] |");
    expect(sujet.querySelector(".cm-lien-interne")).toBeNull();
    sujet.dispatchEvent(new FocusEvent("focusout", { bubbles: true }));
    expect(sujet.querySelector(".cm-lien-interne")?.textContent).toBe("Réseau");

    saisir(notes, "plus de lien");
    notes.dispatchEvent(new FocusEvent("focusout", { bubbles: true }));
    expect(notes.firstElementChild).toBeNull();
    expect(tableauDeLiens(v)).toContain("| plus de lien");
    // La grille relue donne toujours le même source.
    expect(textes(v)).toEqual(["Sujet", "Notes", "Voir [[Réseau]]", "plus de lien"]);
  });
});

const tableauDeLiens = (v: EditorView) => v.state.doc.toString();

describe("réalignement et insertion", () => {
  const etatDe = (doc: string, curseur = 0) =>
    EditorState.create({ doc, selection: { anchor: curseur }, extensions: [langage()] });
  const appliquer = (etat: EditorState, spec: TransactionSpec) => etat.update(spec).state.doc.toString();

  it("réaligne les tableaux mal formés et laisse le reste intact", () => {
    const doc = "# Titre\n\n|a|b|\n|-|:-:|\n|une valeur|2|\n\n```\n|x|y|\n|-|-|\n```\n";
    const etat = etatDe(doc);
    expect(appliquer(etat, { changes: reformaterTableaux(etat) })).toBe(
      "# Titre\n\n| a          |  b  |\n| ---------- | :-: |\n| une valeur |  2  |\n\n```\n|x|y|\n|-|-|\n```\n",
    );
  });

  it("ne propose rien quand tout est déjà aligné", () => {
    expect(reformaterTableaux(etatDe(DOC))).toEqual([]);
  });

  it("isole le bloc inséré par des lignes vides", () => {
    const cas: [string, number, string][] = [
      ["", 0, "BLOC\n"],
      ["texte", 5, "texte\n\nBLOC\n"],
      ["texte\n", 6, "texte\n\nBLOC\n"],
      ["texte\n\nsuite", 6, "texte\n\nBLOC\n\nsuite"],
      ["de|but", 2, "de\n\nBLOC\n\n|but"],
      ["a\n\n\nb", 3, "a\n\nBLOC\n\nb"],
    ];
    for (const [doc, curseur, attendu] of cas) {
      const etat = etatDe(doc, curseur);
      expect(appliquer(etat, insertionBloc(etat, "BLOC")), JSON.stringify(doc)).toBe(attendu);
    }
  });

  it("insère après la ligne sans la couper, à la demande", () => {
    const cas: [string, number, string][] = [
      ["de|but", 2, "de|but\n\nBLOC\n"],
      ["de|but\nsuite", 2, "de|but\n\nBLOC\n\nsuite"],
      ["de|but\n\nsuite", 2, "de|but\n\nBLOC\n\nsuite"],
      ["texte\n\nsuite", 6, "texte\n\nBLOC\n\nsuite"],
      ["", 0, "BLOC\n"],
    ];
    for (const [doc, curseur, attendu] of cas) {
      const etat = etatDe(doc, curseur);
      expect(appliquer(etat, insertionBloc(etat, "BLOC", true)), JSON.stringify(doc)).toBe(attendu);
    }
  });

  it("place le curseur après le bloc", () => {
    const etat = etatDe("a\n\n\nb", 3);
    const suivant = etat.update(insertionBloc(etat, "BLOC")).state;
    expect(suivant.selection.main.head).toBe("a\n\nBLOC\n".length);
  });
});
