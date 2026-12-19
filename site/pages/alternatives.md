# Carnet comparé à Obsidian, Notion, Capacities, Logseq et Joplin

> **Comparaison établie le 18 décembre 2026** par l'éditeur de Carnet, à partir des [sources](#sources) citées en bas de page. Ces logiciels évoluent vite : les fonctions et les tarifs ont pu changer depuis.

## Le tableau

| Outil | Où vivent les notes | Synchronisation | Chiffrement de bout en bout | Code libre | Téléphone |
|---|---|---|---|---|---|
| **Carnet** | Fichiers Markdown sur votre disque | Git, intégré, vers le dépôt de votre choix | En option ; les noms de fichiers restent visibles | Oui (MIT) | Non |
| **Obsidian** | Fichiers Markdown sur votre disque | Obsidian Sync, à partir de 4 $ par mois (facturé à l'année), ou un autre moyen à installer soi-même | Oui, avec Obsidian Sync | Non, mais gratuit, même au travail | iOS et Android |
| **Notion** | Serveurs de Notion, aux États-Unis par défaut | Incluse | Non annoncé : chiffrement en transit et au repos | Non | iOS et Android |
| **Capacities** | Serveurs dans l'Union européenne, avec une copie hors ligne | Incluse | Non, un choix expliqué par l'éditeur | Non | iOS et Android |
| **Logseq** | Base de données dans la version 2, en bêta ; fichiers dans l'ancienne | Version 2 : à partir de 5 $ par mois, en alpha | Oui, pour la synchronisation de la version 2 | Oui (AGPL) | En test pour la version 2 |
| **Joplin** | Base de données locale, notes en Markdown | Dropbox, OneDrive, Nextcloud, WebDAV, S3 ou Joplin Cloud (payant) | Oui, à activer | Oui | iOS et Android |

## Scripts et automatisation

Pour lire ou écrire des notes depuis un script, un raccourci ou un assistant IA :

| Outil | Moyen | Réponses en JSON | À savoir |
|---|---|---|---|
| **Carnet** | [Ligne de commande](../../docs/cli.fr.md) fournie avec l'application | Oui | Marche sans ouvrir Carnet et sans connexion ; aucun port ouvert, aucun jeton |
| **Obsidian** | Ligne de commande officielle, à activer dans les réglages | En option, selon la commande | Passe par l'application, qui se lance si besoin ; les fichiers restent lisibles par n'importe quel script |
| **Notion** | API web | Oui | Il faut une connexion et un jeton : les notes sont lues sur les serveurs de Notion |
| **Capacities** | API web | Oui | Il faut une connexion et un jeton ; l'API ne couvre pas encore tout |
| **Logseq** | Ligne de commande à installer à part et API locale, pour la version 2 | Par l'API locale ; la ligne de commande répond en EDN | La ligne de commande sert surtout à lire et à exporter ; pour écrire, il faut l'application ouverte et un jeton |
| **Joplin** | API locale et application pour le terminal | Oui | L'API demande l'application ouverte et un jeton |

## Lequel choisir

- **Obsidian**, si vous voulez vos notes sur votre téléphone ou des extensions pour presque tout. C'est le plus proche de Carnet, qui peut [importer une copie de votre coffre](../../docs/guide.md#importer-un-coffre-obsidian).
- **Notion**, si vous travaillez à plusieurs ou avec des bases de données. L'offre gratuite limite le nombre de blocs et garde 7 jours d'historique.
- **Capacities**, si vous préférez relier des personnes, des livres et des projets plutôt que ranger des dossiers. L'offre gratuite comprend la synchronisation ; l'IA et l'historique sont dans l'offre Pro, à 9,99 $ par mois (facturé à l'année).
- **Logseq**, si vous écrivez par puces et par blocs reliés. Faites des sauvegardes avec la version 2 : le projet prévient que des pertes de données sont possibles.
- **Joplin**, si vous voulez un logiciel libre qui marche aussi sous Linux et sur téléphone.
- **Carnet**, si vous voulez des fichiers Markdown chez vous, avec Git, le chiffrement du dépôt la détection de mots de passe et une ligne de commande pour vos scripts, prêts à l'emploi.

## Ce que Carnet ne fait pas

- pas d'application pour téléphone, ni de version web ;
- pas d'extensions, ni d'écriture à plusieurs en temps réel ;
- un projet jeune, avec des versions Windows et Linux plus récentes que celle du Mac ;
- sur Mac, un premier lancement à autoriser à la main.

## Sources

Une erreur, ou une information qui a changé ? [Signalez-la](https://github.com/cchopin/calepin/issues), elle sera corrigée.

- Obsidian : [tarifs](https://obsidian.md/pricing), [ligne de commande](https://obsidian.md/help/cli), [Sync](https://obsidian.md/sync), [licence](https://obsidian.md/license), [stockage](https://obsidian.md/help/data-storage)
- Notion : [tarifs](https://www.notion.com/pricing), [lieu de stockage](https://www.notion.com/help/data-residency), [sécurité](https://www.notion.com/security), [API](https://developers.notion.com/)
- Capacities : [tarifs](https://capacities.io/pricing), [chiffrement](https://docs.capacities.io/more/end-to-end-encryption), [lieu de stockage](https://docs.capacities.io/faq/general/capacities-at-work), [API](https://docs.capacities.io/developer/api)
- Logseq : [projet](https://github.com/logseq/logseq), [versions](https://github.com/logseq/logseq/releases), [documentation de la version 2](https://github.com/logseq/docs/blob/master/db-version.md), [ancienne version](https://github.com/logseq/og), [ligne de commande](https://www.npmjs.com/package/@logseq/cli)
- Joplin : [site](https://joplinapp.org/), [synchronisation](https://joplinapp.org/help/apps/sync), [chiffrement](https://joplinapp.org/help/apps/sync/e2ee), [API](https://joplinapp.org/help/api/references/rest_api/), [tarifs de Joplin Cloud](https://joplinapp.org/plans/)
