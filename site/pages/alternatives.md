# Carnet, une alternative à Obsidian, Notion, Capacities, Logseq et Joplin ?

Cela dépend de ce que vous cherchez. Cette page est écrite par l'éditeur de Carnet, donc pas par un arbitre neutre : elle dit aussi quand un autre outil vous ira mieux. Les informations sur les autres outils ont été relevées le 17 décembre 2026, et les sources sont en bas de page.

## En bref

- **Carnet** : des fichiers Markdown sur un Mac ou un PC, synchronisés par Git, avec le nécessaire pour un métier technique déjà intégré. Pas d'application mobile.
- **Obsidian** : des fichiers Markdown aussi, des extensions pour presque tout, et des applications mobiles.
- **Notion** : le travail à plusieurs et les bases de données, en ligne.
- **Capacities** : des notes organisées par objets (personnes, livres, projets), en ligne.
- **Logseq** : l'écriture par puces et par blocs reliés.
- **Joplin** : un logiciel libre présent partout, téléphone compris, avec un grand choix de synchronisations.

## Le tableau

| Outil | Où vivent les notes | Synchronisation | Chiffrement de bout en bout | Code libre | Téléphone |
|---|---|---|---|---|---|
| **Carnet** | Fichiers Markdown sur votre disque | Git, intégré, vers le dépôt de votre choix | En option ; les noms de fichiers restent visibles | Oui (MIT) | Non |
| **Obsidian** | Fichiers Markdown sur votre disque | Obsidian Sync, à partir de 4 $ par mois (facturé à l'année), ou un autre moyen à installer soi-même | Oui, avec Obsidian Sync | Non, mais gratuit, même au travail | iOS et Android |
| **Notion** | Serveurs de Notion | Incluse | Non annoncé : chiffrement en transit et au repos | Non | iOS et Android |
| **Capacities** | Serveurs de Capacities, en Europe | Incluse | Non, un choix expliqué par l'éditeur | Non | iOS et Android |
| **Logseq** | Fichiers Markdown ou Org, ou base de données dans la nouvelle version, en bêta | En cours de refonte | Non vérifié ici | Oui (AGPL) | Oui |
| **Joplin** | Base de données locale, notes en Markdown | Dropbox, OneDrive, Nextcloud, WebDAV, S3 ou Joplin Cloud (payant) | Oui, à activer | Oui | iOS et Android |

## Carnet ou Obsidian

Ce sont les deux plus proches : des fichiers Markdown dans un dossier, des liens `[[note]]`, des rétroliens.

**Préférez Obsidian** si vous lisez ou écrivez sur votre téléphone, si vous êtes sous Linux, ou si vous aimez composer votre outil avec des extensions. Il est aussi bien plus ancien, avec une grande communauté.

**Préférez Carnet** si vous voulez que tout soit prêt sans rien installer : synchronisation Git avec les conflits résolus à l'écran, chiffrement du dépôt, blocage des mots de passe collés par erreur, suivi des actions. Dans Obsidian, Git passe par une extension de la communauté.

Pour essayer sans risque, Carnet [importe une copie de votre coffre](../../docs/guide.md#importer-un-coffre-obsidian) et ne touche jamais à l'original.

## Carnet ou Notion

**Préférez Notion** si vous travaillez à plusieurs sur les mêmes pages, ou si vous avez besoin de bases de données, de formulaires et d'un accès depuis n'importe quel navigateur. Carnet ne fait rien de tout cela.

**Préférez Carnet** si vos notes sont personnelles, si elles contiennent des informations que vous ne voulez pas confier à un service en ligne, ou si vous voulez travailler hors ligne sans y penser. Notion a un mode hors ligne, mais il se prépare page par page dans l'offre gratuite.

Pour passer de Notion à Carnet, exportez vos pages en Markdown et ouvrez le dossier dans Carnet. Les bases de données arrivent en CSV : Carnet ne les affiche pas.

## Carnet ou Capacities

**Préférez Capacities** si vous pensez en objets plutôt qu'en dossiers, si vous voulez une IA qui travaille sur vos notes, ou si vous passez souvent du téléphone à l'ordinateur. L'offre gratuite comprend la synchronisation.

**Préférez Carnet** si vous tenez à garder vos notes dans des fichiers. Capacities les garde sur ses serveurs, avec une copie hors ligne et un export complet, et explique pourquoi il n'est pas chiffré de bout en bout.

## Carnet ou Logseq

**Préférez Logseq** si vous prenez vos notes en puces, que vous reliez des blocs entre eux, ou que vous utilisez Org-mode.

**Préférez Carnet** si vous écrivez des pages plutôt que des listes. Logseq prépare une nouvelle version fondée sur une base de données. Elle est en bêta, et le projet prévient lui-même que des pertes de données sont possibles : faites des sauvegardes si vous l'essayez.

## Carnet ou Joplin

**Préférez Joplin** si vous voulez un logiciel libre qui marche aussi sous Linux, iOS et Android, ou si vous synchronisez par Nextcloud, WebDAV ou Dropbox.

**Préférez Carnet** si vous voulez ouvrir vos fichiers sans passer par l'application, ou lire leur historique avec Git. Joplin écrit en Markdown, mais range les notes dans une base de données.

## Ce que Carnet ne fait pas

Autant le savoir avant de le télécharger :

- pas d'application pour téléphone ou tablette, ni de version web ;
- pas de version Linux, et une version Windows plus jeune que celle du Mac ;
- pas d'extensions ;
- pas d'écriture à plusieurs en temps réel ;
- un projet jeune, avec une petite communauté ;
- sur Mac, un premier lancement à autoriser à la main.

Si rien de tout cela ne vous gêne, [essayez Carnet](../../README.md) : il est gratuit, et vos notes restent des fichiers que vous pourrez ouvrir ailleurs.

## Sources

Relevées le 17 décembre 2026. Une erreur, ou une information qui a changé ? [Signalez-la](https://github.com/cchopin/calepin/issues), elle sera corrigée.

- Obsidian : [tarifs](https://obsidian.md/pricing), [Sync](https://obsidian.md/sync), [licence](https://obsidian.md/license), [stockage](https://obsidian.md/help/data-storage)
- Notion : [tarifs](https://www.notion.com/pricing), [hors ligne](https://www.notion.com/help/use-pages-offline), [export](https://www.notion.com/help/export-your-content), [sécurité](https://www.notion.com/security)
- Capacities : [tarifs](https://capacities.io/pricing), [chiffrement](https://docs.capacities.io/more/end-to-end-encryption), [comparaison avec Obsidian](https://capacities.io/compare/obsidian)
- Logseq : [dépôt du projet](https://github.com/logseq/logseq)
- Joplin : [site](https://joplinapp.org/), [synchronisation](https://joplinapp.org/help/apps/sync), [chiffrement](https://joplinapp.org/help/apps/sync/e2ee), [tarifs de Joplin Cloud](https://joplinapp.org/plans/)
