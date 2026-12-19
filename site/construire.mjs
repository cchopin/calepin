// Construit le site de Carnet dans site/dist : `node site/construire.mjs`.
// L'accueil vient de textes.mjs, les autres pages de la documentation du dépôt.
// Demande cwebp (brew install webp) pour les captures.

import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, posix } from "node:path";
import { fileURLToPath } from "node:url";
import { Marked } from "marked";
import { PAGES, TEXTES } from "./textes.mjs";

const SITE = "https://carnet.tely.info";
const DEPOT = "https://github.com/cchopin/calepin";
const ici = dirname(fileURLToPath(import.meta.url));
const racine = join(ici, "..");
const sortie = join(ici, "dist");
// Version proposée au téléchargement : la dernière publiée (donnée par le flux GitHub), sinon celle du dépôt.
const version = process.env.CARNET_VERSION?.replace(/^v/, "") || JSON.parse(readFileSync(join(racine, "package.json"), "utf8")).version;
/** Date de publication de cette version, lue dans le journal des modifications. */
const dateVersion = readFileSync(join(racine, "CHANGELOG.md"), "utf8").split("\n").find((l) => l.startsWith(`## ${version} - `))?.slice(-10);
if (!dateVersion) throw new Error(`version ${version} absente de CHANGELOG.md`);
const ACCUEILS = { fr: "/", en: "/en/" };

const ech = (t) => t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const enLigne = (t) => ech(t).replace(/`([^`]+)`/g, "<code>$1</code>");
const fichier = (nom) => `${DEPOT}/releases/download/v${version}/${nom}`;
/** Jusqu'à la 0.5.13, chaque langue avait ses fichiers ; ensuite, une seule application contient les deux. */
const suffixe = (l) => (l === "en" && version.startsWith("0.5.") ? "-en" : "");
const archiveMac = (l) => fichier(`Carnet-${version}-macos-arm64${suffixe(l)}.zip`);
const pageDe = (langue, paire) => PAGES.find((p) => p.paire === paire && p.langue === langue) ?? PAGES.find((p) => p.paire === paire);

/** Espaces insécables du français, hors code et hors balises. */
function insecables(html) {
  let code = 0;
  return html
    .split(/(<[^>]+>)/)
    .map((m) => {
      if (/^<(pre|code|script|style)\b/.test(m)) code++;
      else if (/^<\/(pre|code|script|style)>/.test(m)) code--;
      else if (!code && !m.startsWith("<")) return m.replace(/ ([:;?!»])/g, "\u00a0$1").replace(/« /g, "«\u00a0");
      return m;
    })
    .join("");
}

function ecrire(url, contenu) {
  const cible = join(sortie, url.endsWith("/") ? `${url}index.html` : url);
  mkdirSync(dirname(cible), { recursive: true });
  writeFileSync(cible, contenu);
}

// --- Captures -------------------------------------------------------------------------------

const LARGEURS = [800, 1600];
const captures = new Map();

function image([nom, texte], tailles, prioritaire = false) {
  if (!captures.has(nom)) {
    const source = join(racine, "docs/captures", `${nom}.png`);
    const png = readFileSync(source);
    const [l, h] = [png.readUInt32BE(16), png.readUInt32BE(20)];
    for (const largeur of LARGEURS) {
      execFileSync("cwebp", ["-quiet", "-q", "84", "-resize", String(largeur), "0", source, "-o", join(sortie, "images", `${nom}-${largeur}.webp`)]);
    }
    captures.set(nom, Math.round((1600 * h) / l));
  }
  const srcset = LARGEURS.map((l) => `/images/${nom}-${l}.webp ${l}w`).join(", ");
  const charge = prioritaire ? 'fetchpriority="high"' : 'loading="lazy"';
  return `<img src="/images/${nom}-1600.webp" srcset="${srcset}" sizes="${tailles}" width="1600" height="${captures.get(nom)}" alt="${ech(texte)}" ${charge} decoding="async">`;
}

// --- Gabarit --------------------------------------------------------------------------------

function gabarit({ langue, url, titre, description, versions, corps, donnees, classe = "", indexer = true }) {
  const t = TEXTES[langue];
  const autre = langue === "fr" ? "en" : "fr";
  const alternatives = Object.entries(versions).map(([l, u]) => `<link rel="alternate" hreflang="${l}" href="${SITE}${u}">`);
  if (versions.en && versions.fr) alternatives.push(`<link rel="alternate" hreflang="x-default" href="${SITE}${versions.en}">`);
  const p = t.pied;
  const page = `<!doctype html>
<html lang="${langue}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${ech(titre)}</title>
<meta name="description" content="${ech(description)}">
${indexer ? `<link rel="canonical" href="${SITE}${url}">\n${alternatives.join("\n")}` : '<meta name="robots" content="noindex">'}
${indexer ? `<link rel="alternate" type="text/markdown" href="${SITE}${url}index.md">` : ""}
<meta property="og:type" content="website">
<meta property="og:site_name" content="Carnet">
<meta property="og:title" content="${ech(titre)}">
<meta property="og:description" content="${ech(description)}">
<meta property="og:url" content="${SITE}${url}">
<meta property="og:locale" content="${langue === "fr" ? "fr_FR" : "en_US"}">
<meta property="og:image" content="${SITE}/images/partage-${langue}.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#1d3d5c">
<link rel="icon" href="/icone.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/icone.png">
<link rel="stylesheet" href="/style.css">
${donnees ? `<script type="application/ld+json">${JSON.stringify(donnees).replace(/</g, "\\u003c")}</script>` : ""}
</head>
<body class="${classe}">
<a class="passer" href="#contenu">${t.passer}</a>
<header class="haut">
<a class="marque" href="${ACCUEILS[langue]}"><img src="/icone.svg" width="32" height="32" alt="">Carnet</a>
<nav aria-label="${t.nav}">
<a class="large" href="${ACCUEILS[langue]}#${langue === "fr" ? "fonctions" : "features"}">${t.menu.fonctions}</a>
<a class="large" href="${ACCUEILS[langue]}#obsidian">${ech(t.menu.obsidian)}</a>
<a class="large" href="${pageDe(langue, "alternatives").url}">${t.menu.comparaison}</a>
<a href="${pageDe(langue, "guide").url}">${t.menu.guide}</a>
<a class="large" href="${pageDe(langue, "cli").url}">${t.menu.cli}</a>
<a href="${DEPOT}">GitHub</a>
<a href="${versions[autre] ?? ACCUEILS[autre]}" hreflang="${autre}" lang="${autre}">${t.menu.autre}</a>
</nav>
</header>
<main id="contenu">
${corps}
</main>
<footer>
<nav aria-label="Documentation">
<a href="${pageDe(langue, "guide").url}">${t.menu.guide}</a>
<a href="${pageDe(langue, "alternatives").url}">${t.comparer}</a>
<a href="${pageDe(langue, "sync").url}">${p.sync}</a>
<a href="${pageDe(langue, "cli").url}">${p.cli}</a>
<a href="${pageDe(langue, "nouveautes").url}">${p.nouveautes}</a>
<a href="${DEPOT}">${t.code}</a>
<a href="${DEPOT}/blob/main/LICENSE">${p.licence}</a>
<a href="${pageDe(langue, "legal").url}">${p.legal}</a>
<a href="${DEPOT}/issues">${p.contact}</a>
</nav>
<p>${p.traceur}</p>
</footer>
</body>
</html>
`;
  return langue === "fr" ? insecables(page) : page;
}

// --- Accueil --------------------------------------------------------------------------------

function ligneDemo([genre, source, rendu], rang) {
  const coche = genre === "c" ? '<i class="case faite"></i>' : genre === "a" ? '<i class="case"></i>' : "";
  return `<div class="ligne ${genre}${rang === 3 ? " active" : ""}" tabindex="0"><span class="rendu">${coche}<span>${rendu}</span></span><span class="source" aria-hidden="true">${ech(source)}</span></div>`;
}

/** Illustration du partage : le bouton de Carnet, puis la page que voit le destinataire. */
function pagePartagee(t) {
  const { titre, texte, tableau, cases, image: legende } = t.partagePage;
  const [entetes, ...lignes] = tableau;
  return `<div class="partage">
<p class="etat"><span class="pastille">${t.partageBouton}</span><span>${t.partageCopie}</span></p>
<div class="navigateur"><p class="adresse">gist.github.com/${t.partageCompte}/5d41f0c8e7</p>
<div class="contenu"><p class="titre">${titre}</p><p>${texte}</p>
<table><thead><tr>${entetes.map((c) => `<th>${c}</th>`).join("")}</tr></thead><tbody>${lignes.map((l) => `<tr>${l.map((c) => `<td>${c}</td>`).join("")}</tr>`).join("")}</tbody></table>
<figure><svg viewBox="0 0 480 130" role="img" aria-label="${legende}"><path class="grille" d="M0 32.5H480M0 65H480M0 97.5H480"/><path class="aire" d="M0 112L48 106 96 109 144 84 192 38 240 24 288 31 336 27 384 70 432 103 480 108V130H0Z"/><path class="courbe" d="M0 112L48 106 96 109 144 84 192 38 240 24 288 31 336 27 384 70 432 103 480 108"/></svg><figcaption>${legende}</figcaption></figure>
${cases.map(([genre, c]) => `<p class="tache"><i class="case${genre === "c" ? " faite" : ""}"></i>${c}</p>`).join("")}</div></div>
</div>`;
}

/** « Version 0.5.13 du 16 décembre 2026 », avec un lien vers ce qui a changé. */
function publiee(langue) {
  const jour = new Intl.DateTimeFormat(langue, { dateStyle: "long", timeZone: "UTC" }).format(new Date(dateVersion));
  const texte = TEXTES[langue].publiee.replace("{0}", version).replace("{1}", `<time datetime="${dateVersion}">${jour}</time>`);
  return `<a href="${pageDe(langue, "nouveautes").url}">${texte}</a>`;
}

/** L'accueil en Markdown, pour les outils qui préfèrent le texte à la page. */
function accueilMarkdown(langue) {
  const t = TEXTES[langue];
  const fr = langue === "fr";
  const liste = (textes) => textes.map((p) => `- ${p}`).join("\n");
  const page = (paire) => SITE + pageDe(langue, paire).url;
  return [
    `# Carnet${fr ? " :" : ":"} ${t.h1}`,
    t.chapeau,
    `${t.telechargerNote} [${t.telecharger}](${archiveMac(langue)}), [${t.windows}](${DEPOT}/releases/latest), [${t.linux}](${DEPOT}/releases/latest), [${t.code}](${DEPOT}).`,
    `## ${t.fichiersTitre}`, liste(t.fichiers),
    `## ${t.partageTitre}`, liste(t.partage),
    `## ${t.secretTitre}`, t.secret,
    `## ${t.fonctionsTitre}`, t.fonctions.map(([nom, texte]) => `- **${nom}**${fr ? " :" : ":"} ${texte}`).join("\n"),
    `## ${t.scriptTitre}`, t.script, "```sh\n" + t.scriptCode + "\n```", `[${t.scriptLien}](${page("cli")})`,
    `## ${t.obsidianTitre}`, t.obsidian.join("\n\n"), `[${t.obsidianLien}](${page("guide")})`,
    `## ${t.installerTitre}`, t.etapes.map((e, i) => `${i + 1}. ${e}`).join("\n"),
    `## ${t.faqTitre}`, ...t.faq.flatMap(([q, r]) => [`### ${q}`, r]),
  ].join("\n\n") + "\n";
}

function accueil(langue) {
  const t = TEXTES[langue];
  const url = ACCUEILS[langue];
  const guide = pageDe(langue, "guide").url;
  const corps = `
<section class="couverture">
<div class="pitch">
<h1>${t.h1}</h1>
<p class="chapeau">${t.chapeau}</p>
<p class="gestes"><a class="bouton" href="${archiveMac(langue)}">${t.telecharger}</a><span class="second">${t.aussi[0]}<a href="#windows">Windows</a>${t.aussi[1]}<a href="#linux">Linux</a></span></p>
<p class="mention">${t.telechargerNote}<br>${publiee(langue)}</p>
</div>
<div class="demo">
<div class="feuille">${t.demo.map(ligneDemo).join("\n")}</div>
<p class="mention">${t.demoAide}</p>
</div>
</section>
<div class="grande">${image(t.capture, "(min-width: 1180px) 1120px, 94vw", true)}</div>

<section class="bloc">
<h2>${t.fichiersTitre}</h2>
<div class="trois">${t.fichiers.map((p) => `<p>${enLigne(p)}</p>`).join("")}</div>
<div class="paire">
<figure><figcaption>${t.surMac}</figcaption><pre>${ech(t.noteClaire)}</pre></figure>
<figure class="chiffre"><figcaption>${t.surDepot}</figcaption><pre aria-hidden="true">age-encryption.org/v1
-&gt; mlkem768x25519 q8Zr1vXk0c
tN4w+Yb7JpE2mUoH9sLxRfGd
--- 3kVtQn6yBz5hWcAe
\u00d8x\u00b2\u2260k\u00a7\u00fe7\u00bf\u00c6z\u0192\u00b1Q\u00f0\u221e4\u00a5v\u00ac
p\u00e6\u2202\u00d09\u00a4\u00df\u00b5u\u00de\u00a3W\u00f82\u2206</pre></figure>
</div>
</section>

<section class="bloc cote" id="${langue === "fr" ? "partage" : "sharing"}">
<div><h2>${t.partageTitre}</h2>${t.partage.map((p) => `<p>${p}</p>`).join("")}<p><a href="${guide}#${langue === "fr" ? "partage-par-un-lien" : "sharing-by-link"}">${t.partageLien}</a></p></div>
${pagePartagee(t)}
</section>

<section class="bloc cote">
<div><h2>${t.secretTitre}</h2><p>${t.secret}</p></div>
<div class="secret"><pre>${ech(t.secretLignes[0])}
<mark>${ech(t.secretLignes[1])}</mark>
${ech(t.secretLignes[2])}</pre><p><i></i>${t.secretEtat}</p></div>
</section>

<section class="bloc" id="${langue === "fr" ? "fonctions" : "features"}">
<h2>${t.fonctionsTitre}</h2>
<div class="fonctions">${t.fonctions.map(([nom, texte]) => `<div><h3>${nom}</h3><p>${enLigne(texte)}</p></div>`).join("\n")}</div>
${t.vues.length ? `<div class="vues">${t.vues.map(([nom, alt, legende]) => `<figure>${image([nom, alt], "(min-width: 900px) 550px, 92vw")}<figcaption>${legende}</figcaption></figure>`).join("\n")}</div>` : ""}
</section>

<section class="bloc cote">
<div><h2>${t.scriptTitre}</h2><p>${t.script}</p><p><a href="${pageDe(langue, "cli").url}">${t.scriptLien}</a></p></div>
<pre class="terminal">${ech(t.scriptCode)}</pre>
</section>

<section class="bloc${t.obsidianVue ? " cote" : ""}" id="obsidian">
<div><h2>${t.obsidianTitre}</h2>${t.obsidian.map((p) => `<p>${p}</p>`).join("")}<p><a href="${guide}#${langue === "fr" ? "importer-un-coffre-obsidian" : "importing-an-obsidian-vault"}">${t.obsidianLien}</a></p><p><a href="${pageDe(langue, "alternatives").url}">${t.comparer}</a></p></div>
${t.obsidianVue ? image(t.obsidianVue, "(min-width: 900px) 550px, 92vw") : ""}
</section>

<section class="bloc cote" id="${langue === "fr" ? "installer" : "install"}">
<div><h2>${t.installerTitre}</h2><ol>${t.etapes.map((e) => `<li>${ech(e)}</li>`).join("")}</ol><p>${t.installerSuite}</p></div>
<div class="fichiers">
<a class="bouton" href="${archiveMac(langue)}">${t.telecharger}</a>
<p id="windows">${t.windows}</p>
<a href="${fichier(`Carnet-${version}-windows-x64-installation${suffixe(langue)}.exe`)}">${langue === "fr" ? "Installateur" : "Installer"} (.exe)</a>
<a href="${fichier(`Carnet-${version}-windows-x64-portable${suffixe(langue)}.zip`)}">${langue === "fr" ? "Version portable" : "Portable version"} (.zip)</a>
<p id="linux">${t.linux}</p>
<a href="${fichier(`Carnet-${version}-linux-x64.deb`)}">${langue === "fr" ? "Paquet Debian et Ubuntu" : "Debian and Ubuntu package"} (.deb)</a>
<a href="${fichier(`Carnet-${version}-linux-x64.AppImage`)}">AppImage (.AppImage)</a>
<a href="${DEPOT}/releases">${t.autresFichiers}</a>
</div>
</section>

<section class="bloc faq">
<h2>${t.faqTitre}</h2>
${t.faq.map(([q, r]) => `<details><summary><h3>${q}</h3></summary><p>${r}</p></details>`).join("\n")}
</section>`;

  const application = {
    "@type": "SoftwareApplication",
    name: "Carnet",
    description: t.description,
    url: SITE + url,
    image: `${SITE}/images/partage-${langue}.png`,
    applicationCategory: "ProductivityApplication",
    operatingSystem: "macOS 12+, Windows 10, Windows 11, Linux",
    softwareVersion: version,
    dateModified: dateVersion,
    downloadUrl: archiveMac(langue),
    license: `${DEPOT}/blob/main/LICENSE`,
    sameAs: DEPOT,
    inLanguage: ["fr", "en"],
    offers: { "@type": "Offer", price: "0", priceCurrency: "EUR" },
  };
  const site = { "@type": "WebSite", name: "Carnet", url: `${SITE}/`, inLanguage: ["fr", "en"] };
  const questions = {
    "@type": "FAQPage",
    inLanguage: langue,
    mainEntity: t.faq.map(([q, r]) => ({ "@type": "Question", name: q, acceptedAnswer: { "@type": "Answer", text: r } })),
  };
  const donnees = { "@context": "https://schema.org", "@graph": [application, site, questions] };
  ecrire(`${url}index.md`, accueilMarkdown(langue));
  ecrire(url, gabarit({ langue, url, titre: t.titre, description: t.description, versions: ACCUEILS, corps, donnees }));
}

// --- Documentation --------------------------------------------------------------------------

/** Ancre d'un titre, comme GitHub la calcule. */
const ancre = (titre) => titre.toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, "").trim().replace(/\s/g, "-");

/** Un lien du dépôt mène à la page du site qui en est tirée, sinon au fichier sur GitHub. */
function lien(href, source) {
  if (/^(https?:|mailto:|#)/.test(href)) return href;
  const [chemin, diese] = href.split("#");
  const cible = posix.normalize(posix.join(posix.dirname(source), chemin));
  const accueilDe = { "README.md": "fr", "README.en.md": "en" }[cible];
  if (accueilDe) return ACCUEILS[accueilDe] + (diese ? `#${diese}` : "");
  const page = PAGES.find((p) => p.source === cible);
  if (page) return page.url + (diese ? `#${diese}` : "");
  if (!existsSync(join(racine, cible))) throw new Error(`${source} : lien cassé vers ${href}`);
  return `${DEPOT}/blob/main/${cible}`;
}

/** Texte d'une page de documentation, ses liens relatifs remplacés par des adresses complètes. */
function markdownAbsolu(texte, source) {
  // Le code (blocs et passages entre accents graves) est reconnu en premier et laissé tel quel.
  return texte.replace(/^```[\s\S]*?^```|(?<!`)(`+)(?!`)[^\n]*?(?<!`)\1(?!`)|\]\(([^)\s]+)\)/gm, (trouve, _accents, href) => {
    if (!href) return trouve;
    const cible = lien(href, source);
    return `](${cible.startsWith("#") ? SITE + PAGES.find((p) => p.source === source).url + cible : cible.startsWith("/") ? SITE + cible : cible})`;
  });
}

function documentation(page) {
  const t = TEXTES[page.langue];
  // Le choix de langue du fichier fait double emploi avec le menu du site.
  const texte = readFileSync(join(racine, page.source), "utf8").replace(/^(\*\*Français\*\* \||\[Français\]).*\n/m, "");
  ecrire(`${page.url}index.md`, markdownAbsolu(texte, page.source));
  const sommaire = [];
  const vues = new Map();
  const marked = new Marked({
    renderer: {
      heading({ tokens, depth, text }) {
        const contenu = this.parser.parseInline(tokens);
        const base = ancre(text.replace(/`/g, ""));
        const rang = vues.get(base) ?? 0;
        vues.set(base, rang + 1);
        const id = rang ? `${base}-${rang}` : base;
        if (depth === 2 || (depth === 3 && page.paire !== "nouveautes")) sommaire.push({ id, contenu, depth });
        return `<h${depth} id="${id}">${contenu}</h${depth}>\n`;
      },
      link({ href, tokens }) {
        return `<a href="${ech(lien(href, page.source))}">${this.parser.parseInline(tokens)}</a>`;
      },
      html({ text }) {
        return ech(text);
      },
    },
  });
  const contenu = marked.parse(texte).replace(/<table>/g, '<div class="tableau"><table>').replace(/<\/table>/g, "</table></div>");
  const plan = sommaire.map((s) => `<li class="n${s.depth}"><a href="#${s.id}">${s.contenu}</a></li>`).join("");
  const versions = Object.fromEntries(PAGES.filter((p) => p.paire === page.paire).map((p) => [p.langue, p.url]));
  // Une page courte se parcourt sans sommaire. Sur téléphone, il est replié (style.css l'ouvre sur grand écran).
  const menu = sommaire.length > 6 ? `<nav class="plan" aria-label="${t.sommaire}"><details><summary>${t.sommaire}</summary><ul>${plan}</ul></details></nav>` : "";
  const corps = `<div class="doc${menu ? "" : " seule"}">${menu}<article>${contenu}</article></div>`;
  const donnees = {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: [
      { "@type": "ListItem", position: 1, name: "Carnet", item: SITE + ACCUEILS[page.langue] },
      { "@type": "ListItem", position: 2, name: page.titre, item: SITE + page.url },
    ],
  };
  ecrire(page.url, gabarit({ ...page, versions, corps, donnees, classe: "page-doc" }));
}

// --- Assemblage -----------------------------------------------------------------------------

rmSync(sortie, { recursive: true, force: true });
mkdirSync(join(sortie, "images"), { recursive: true });
cpSync(join(ici, "style.css"), join(sortie, "style.css"));
cpSync(join(ici, "images"), join(sortie, "images"), { recursive: true });
cpSync(join(racine, "src-tauri/icons/source.svg"), join(sortie, "icone.svg"));
cpSync(join(racine, "src-tauri/icons/128x128@2x.png"), join(sortie, "icone.png"));

accueil("fr");
accueil("en");
PAGES.forEach(documentation);

ecrire("/404.html", gabarit({
  langue: "en", url: "/404.html", titre: "Page not found - Carnet", description: "Page not found", versions: ACCUEILS, indexer: false,
  corps: `<section class="bloc"><h1>Page not found</h1><p><a href="/en/">Carnet home page</a></p><p lang="fr">Cette page n'existe pas. <a href="/">Accueil de Carnet</a></p></section>`,
}));

const groupes = [ACCUEILS, ...[...new Set(PAGES.map((p) => p.paire))].map((paire) => Object.fromEntries(PAGES.filter((p) => p.paire === paire).map((p) => [p.langue, p.url])))];
const adresses = groupes.flatMap((g) =>
  Object.values(g).map((u) => `<url><loc>${SITE}${u}</loc>${Object.entries(g).map(([l, a]) => `<xhtml:link rel="alternate" hreflang="${l}" href="${SITE}${a}"/>`).join("")}</url>`),
);
ecrire("/sitemap.xml", `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n${adresses.join("\n")}\n</urlset>\n`);
const resume = (l) => [
  `- [${TEXTES[l].h1}](${SITE}${ACCUEILS[l]}index.md): ${TEXTES[l].description}`,
  ...PAGES.filter((p) => p.langue === l).map((p) => `- [${p.titre}](${SITE}${p.url}index.md): ${p.description}`),
].join("\n");
ecrire("/llms.txt", `# Carnet

> ${TEXTES.en.description}

Carnet (French for "notebook") is a desktop app for macOS (Apple Silicon), Windows 10/11 and Linux (x86-64), under the MIT license. It is available in English and in French. It has no plugins, no mobile app and no server of its own: notes are Markdown files synced through a Git repository chosen by the user.

## English

${resume("en")}

## Français

${resume("fr")}

## Optional

- [Source code](${DEPOT}): Rust and TypeScript, with Tauri 2, Svelte 5 and CodeMirror 6.
- [Releases](${DEPOT}/releases): downloads for macOS, Windows and Linux.
`);
ecrire("/robots.txt", `User-agent: *\nAllow: /\n\nSitemap: ${SITE}/sitemap.xml\n`);
process.stdout.write(`${adresses.length} pages dans ${sortie}\n`);
