// Règles du projet vérifiées à chaque lancement des tests. Elles sont expliquées dans
// docs/regles.md : une règle qui change se change aux deux endroits, en connaissance de cause.

import { describe, expect, it } from "vitest";
import capacites from "../../src-tauri/capabilities/default.json";
import configuration from "../../src-tauri/tauri.conf.json";
import controle from "../../.github/workflows/controle.yml?raw";
import site from "../../.github/workflows/site.yml?raw";
import linux from "../../.github/workflows/linux.yml?raw";
import windows from "../../.github/workflows/windows.yml?raw";
import relance from "../../.github/workflows/relance.yml?raw";

const INTERFACE = Object.entries(import.meta.glob<string>(["../**/*.ts", "../**/*.svelte"], { query: "?raw", import: "default", eager: true }))
  .filter(([chemin]) => !chemin.includes(".test."))
  .map(([chemin, source]) => [chemin, source] as const);
/** Code Rust sans ses tests, qui commencent au premier module `tests`. */
const RUST = Object.entries(import.meta.glob<string>("../../src-tauri/src/*.rs", { query: "?raw", import: "default", eager: true })).map(
  ([chemin, source]) => [chemin.replace(/^.*\//, ""), source.split("#[cfg(test)]\nmod tests")[0]] as const,
);

/** Fichiers dont le code contient le motif, hors ceux qui y sont autorisés. */
function fautifs(sources: (readonly [string, string])[], motif: RegExp, autorises: string[] = []): string[] {
  return sources.filter(([chemin, source]) => motif.test(source) && !autorises.some((a) => chemin.endsWith(a))).map(([chemin]) => chemin);
}

/** Hôtes des adresses écrites en toutes lettres dans le code. */
function hotes(sources: (readonly [string, string])[]): string[] {
  const trouves = sources.flatMap(([, source]) => [...source.matchAll(/https?:\/\/([a-z0-9-]+(?:\.[a-z0-9-]+)+)/gi)].map((t) => t[1].toLowerCase()));
  return [...new Set(trouves)].sort();
}

describe("sécurité de l'interface", () => {
  it("n'interprète jamais de texte comme du code", () => {
    expect(fautifs(INTERFACE, /\{@html|\beval\(|new Function\(|document\.write|insertAdjacentHTML|outerHTML|srcdoc/)).toEqual([]);
  });

  it("n'écrit du HTML que là où il vient d'un rendu maîtrisé", () => {
    // exports.ts : corps produit par `corpsHtml`, qui échappe le HTML des notes.
    // mermaid.ts : SVG rendu par Mermaid en mode « strict ».
    expect(fautifs(INTERFACE, /\.innerHTML\b/, ["/exports.ts", "/editeur/mermaid.ts"])).toEqual([]);
    const mermaid = INTERFACE.find(([chemin]) => chemin.endsWith("editeur/mermaid.ts"))![1];
    expect(mermaid).toContain('securityLevel: "strict"');
    expect(mermaid).toContain("htmlLabels: false");
  });

  it("ne parle pas au réseau : tout passe par les commandes Rust", () => {
    expect(fautifs(INTERFACE, /\bfetch\(|XMLHttpRequest|WebSocket|EventSource|sendBeacon|importScripts/)).toEqual([]);
  });

  it("n'ouvre une adresse dans le navigateur que depuis les endroits prévus", () => {
    // VueActions.svelte : liens du texte d'une action, filtrés par `classerLien` comme dans l'éditeur.
    const prevus = ["composants/Editeur.svelte", "composants/VueActions.svelte", "composants/DialoguePartage.svelte", "composants/DialogueMiseAJour.svelte", "composants/DialogueCompteRendu.svelte"];
    expect(fautifs(INTERFACE, /\bopenUrl\b|\bopenPath\b|window\.open\(/, prevus)).toEqual([]);
    // Un lien de note ne s'ouvre que s'il mène au web ou au mail.
    const liens = INTERFACE.find(([chemin]) => chemin.endsWith("editeur/liens.ts"))![1];
    expect(liens).toContain("const SCHEMAS_OUVRABLES = /^(https?|mailto):/i;");
  });

  it("ne cite aucun serveur hors GitHub", () => {
    // www.w3.org : espace de noms SVG, jamais contacté.
    expect(hotes(INTERFACE.filter(([chemin]) => !chemin.includes("/langues/")))).toEqual(["github.com", "www.w3.org"]);
  });

  it("ne laisse ni trace de mise au point ni contournement des types", () => {
    expect(fautifs(INTERFACE, /console\.(log|debug|info)\(|\bdebugger\b|@ts-ignore|@ts-nocheck|\bas any\b|: any\b/)).toEqual([]);
  });
});

describe("sécurité de la configuration", () => {
  const { csp } = configuration.app.security;

  it("garde une politique de contenu stricte", () => {
    expect(csp).toContain("default-src 'self'");
    expect(csp).not.toMatch(/unsafe-eval|script-src|\*/);
    // Aucune adresse du web : ni image distante, ni requête sortante.
    expect(csp.replace(/http:\/\/(asset|ipc)\.localhost/g, "")).not.toMatch(/https?:/);
    expect(/connect-src ([^;]+)/.exec(csp)![1].trim()).toBe("ipc: http://ipc.localhost");
  });

  it("ne sert aucun fichier du disque par le protocole asset", () => {
    expect(configuration.app.security.assetProtocol.scope).toEqual([]);
  });

  it("n'accorde à l'interface que les droits connus", () => {
    // Tout droit ajouté ici doit l'être aussi dans docs/regles.md, avec sa raison.
    expect([...capacites.permissions].sort()).toEqual([
      "core:default",
      "core:webview:allow-set-webview-zoom",
      "core:window:allow-destroy",
      "core:window:allow-start-dragging",
      "dialog:default",
      "opener:allow-default-urls",
      "opener:allow-open-url",
    ]);
  });

  it("épingle les actions des flux GitHub par leur empreinte", () => {
    for (const flux of [controle, site, windows, linux]) {
      const actions = [...flux.matchAll(/uses:\s*(\S+)/g)].map((t) => t[1]);
      expect(actions.length).toBeGreaterThan(0);
      for (const action of actions) expect(action).toMatch(/@[0-9a-f]{40}$/);
      // Par défaut, un flux ne peut que lire le dépôt.
      expect(flux).toMatch(/^permissions:\n  contents: read$/m);
    }
  });

  it("ne donne au flux de relance que le droit de relancer une exécution", () => {
    // Il n'emploie aucune action et ne récupère pas le code : seul `gh` y tourne.
    expect(relance).not.toMatch(/uses:/);
    expect(relance).toMatch(/^permissions:\n  contents: read$/m);
    expect([...relance.matchAll(/^\s+(\w[\w-]*): write$/gm)].map((t) => t[1])).toEqual(["actions"]);
  });
});

describe("sécurité du code Rust", () => {
  it("lance les programmes externes par un seul point d'entrée", () => {
    expect(fautifs(RUST, /Command::new/, ["systeme.rs"])).toEqual([]);
  });

  it("réserve le code `unsafe` aux deux ponts vers macOS", () => {
    expect(fautifs(RUST, /\bunsafe\b/, ["calendrier.rs", "pdf.rs"])).toEqual([]);
  });

  it("ne contacte que GitHub", () => {
    // www.apple.com : identifiant du format des fichiers plist, jamais contacté.
    expect(hotes(RUST)).toEqual(["api.github.com", "gist.github.com", "gist.githubusercontent.com", "github.com", "www.apple.com"]);
  });

  it("n'appelle curl qu'en https, par le curl du système", () => {
    const sources = Object.fromEntries(RUST);
    expect(sources["systeme.rs"]).toContain('PathBuf::from("/usr/bin/curl")');
    expect(sources["maj.rs"]).toContain('"--proto", "=https", "--proto-redir", "=https"');
    expect(sources["partage.rs"]).toContain('proto = \\"=https\\"');
  });

  it("n'écrit dans un espace que par `fichiers`, qui ne suit pas les liens symboliques", () => {
    // Les autres fichiers écrivent hors des espaces (configuration, dossier temporaire, export choisi
    // par l'utilisateur), dans un dossier vide (exemple.rs) ou sur un fichier ordinaire déjà vérifié
    // (chiffrement.rs).
    const prevus = ["chiffrement.rs", "commandes.rs", "config.rs", "exemple.rs", "lancement.rs", "partage.rs", "rappel.rs"];
    expect(fautifs(RUST, /\bfs::(write|copy)\(|File::create\(/, prevus)).toEqual([]);
  });

  it("ne lance ni les hooks ni le surveillant de fichiers d'un dépôt", () => {
    const git = Object.fromEntries(RUST)["git.rs"];
    expect(git).toContain('"core.hooksPath=/dev/null"');
    expect(git).toContain('"core.fsmonitor=false"');
  });

  it("restreint git aux transports attendus et refuse les adresses douteuses", () => {
    const git = Object.fromEntries(RUST)["git.rs"];
    expect(git).toContain('.env("GIT_ALLOW_PROTOCOL", "https:ssh:file")');
    expect(git).toContain('.env("GIT_TERMINAL_PROMPT", "0")');
    expect(git).toContain("url.starts_with('-')");
  });
});

describe("cohérence entre l'interface et Rust", () => {
  it("déclare exactement les commandes que l'interface appelle", () => {
    const declarees = [...Object.fromEntries(RUST)["lib.rs"].matchAll(/commandes::(\w+),/g)].map((t) => t[1]).sort();
    const appelees = new Set(INTERFACE.flatMap(([, source]) => [...source.matchAll(/invoke(?:<[^(]*>)?\(\s*"(\w+)"/g)].map((t) => t[1])));
    expect(declarees.filter((c) => !appelees.has(c))).toEqual([]);
    expect([...appelees].filter((c) => !declarees.includes(c))).toEqual([]);
  });
});

describe("textes de l'interface", () => {
  it("n'emploient ni tiret long ni émoticône", () => {
    const textes = INTERFACE.filter(([chemin]) => !chemin.includes("/langues/")).flatMap(([, source]) =>
      [...source.matchAll(/\btr\(\s*"((?:[^"\\]|\\.)*)"/g)].map((t) => t[1]),
    );
    expect(textes.length).toBeGreaterThan(300);
    expect(textes.filter((t) => /[—–]|\p{Extended_Pictographic}/u.test(t))).toEqual([]);
  });
});
