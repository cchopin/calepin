# Carnet

**Vos notes en Markdown, sur votre Mac, synchronisées par Git. Rien d'autre entre vous et vos fichiers.**

Carnet est une application macOS de prise de notes pensée pour les métiers techniques : administration de bases de données, exploitation, sécurité. Tout ce dont on a besoin au quotidien est intégré d'office, sans extension à installer ni compte à créer.

![Carnet : arborescence, onglets, et une note avec cases à cocher, tableau, bloc SQL coloré et diagramme Mermaid](docs/captures/carnet.png)

## Pourquoi Carnet

- **Vos notes vous appartiennent.** Ce sont de simples fichiers `.md` dans des dossiers. Ils restent lisibles avec n'importe quel éditeur, aujourd'hui comme dans dix ans.
- **Git fait la synchronisation.** Chaque espace est un dépôt : historique complet, retour en arrière, plusieurs Mac, sans service tiers.
- **Rien ne sort sans vous.** Aucune télémétrie, aucun serveur. Les seuls accès réseau sont celui de Git vers le dépôt que vous avez choisi, celui de GitHub quand vous décidez de partager une note par un lien, et la recherche d'une nouvelle version sur GitHub au lancement, qui se désactive dans les réglages.
- **Tout au clavier.** Une palette de commandes, des raccourcis pour chaque geste, et l'aide qui les rappelle.

## Ce que vous pouvez faire

### Écrire sans quitter le texte

- Le Markdown est rendu en place : titres, listes, cases à cocher, liens et images s'affichent pendant la frappe, et la syntaxe réapparaît sur la ligne où se trouve le curseur.
- **Tableaux visuels** : on édite les cellules directement, on trie, on ajoute lignes et colonnes ; le fichier garde un tableau Markdown propre.
- **Blocs de code colorés** : SQL (T-SQL, PostgreSQL, MySQL, PL/SQL), PowerShell, Bash, Python, JSON, YAML et d'autres, avec un bouton pour copier.
- **Diagrammes Mermaid** rendus en direct, exportables en SVG et en PNG.
- **Images et pièces jointes** : collez une capture d'écran ou glissez un fichier, il est rangé à côté de la note et lié.
- Rechercher et remplacer dans la note, plan de la note, mise en forme au clavier.

### Retrouver et relier

- **Palette de commandes** (Cmd+K) : ouvrir une note, en créer une, lancer n'importe quelle commande.
- **Espace d'exemple** : un mode d'emploi fait de notes, à ouvrir depuis le menu Aide.
- **Recherche plein texte** dans tous les espaces ou dans un seul.
- **Liens entre notes** `[[Titre]]`, y compris d'un espace à l'autre, avec suggestions pendant la frappe. Renommer une note ou un dossier corrige les liens qui y mènent.
- **Rétroliens** : chaque note montre celles qui la citent, et celles qui écrivent son titre sans lien, à lier d'un clic.
- **Tags**, favoris, notes récentes, et un parcours précédent / suivant comme dans un navigateur.

### Suivre ce qui est à faire

- **Actions ouvertes** : toutes les cases non cochées de tous vos espaces dans une seule vue, triées par échéance, filtrables par personne, les retards en évidence.
- **Rappel du matin** : une notification de macOS pour les actions du jour et celles en retard.
- **Notes de réunion** : un raccourci global, depuis n'importe quelle application, crée la note de la réunion en cours à partir du Calendrier, avec ses participants.
- **Compte rendu par mail** préparé à partir de la note.
- **Journal quotidien** (Cmd+J) et **capture rapide** depuis la barre de menus, pour noter une idée sans ouvrir la fenêtre.
- **Modèles** de notes, par dossier si besoin.

### Synchroniser en confiance

- **Synchronisation automatique** après quelques minutes sans frappe et à la fermeture, ou à la demande. L'authentification passe par votre clé SSH ou par un token rangé dans le Trousseau de macOS, jamais en clair.
- **Conflits résolus dans l'application**, version par version, sans ligne de commande.
- **Détection de secrets** : un mot de passe, un token ou une chaîne de connexion dans une note est surligné pendant la frappe, et l'envoi est bloqué tant que vous n'avez pas tranché.
- **Chiffrement par espace** avec [age](https://age-encryption.org) : les notes restent en clair sur votre Mac, mais partent chiffrées dans le dépôt. La clé vit dans le Trousseau.
- **Historique d'une note** : comparer deux versions côte à côte et en restaurer une, sans rien perdre.

### Partager

- Export d'une note en **HTML autonome**, en **PDF** ou en **Markdown** lisible hors de Carnet, images et diagrammes compris.
- **Partage par un lien** : une note devient une page web à l'adresse non répertoriée (un gist secret de votre compte GitHub), qui suit la note à chaque synchronisation et que vous arrêtez depuis Carnet.

## Installer

Il faut un Mac Apple Silicon sous macOS 12 ou plus récent.

1. Téléchargez l'archive de la [dernière version](https://github.com/cchopin/calepin/releases/latest).
2. Décompressez-la et glissez `Carnet.app` dans Applications.
3. Au premier lancement, macOS refuse d'ouvrir l'application, car elle n'est pas signée par un développeur identifié. Autorisez-la dans Réglages Système > Confidentialité et sécurité > « Ouvrir quand même ».

Carnet propose ensuite de créer vos premiers espaces ou d'ouvrir un dossier de notes existant.

### Windows (version d'essai)

Un premier portage existe pour Windows 10 et 11 (64 bits). Il passe les tests automatiques sur Windows, mais il est jeune : attendez-vous à des défauts d'aspect.

1. Installez [Git pour Windows](https://git-scm.com/download/win), dont Carnet se sert pour synchroniser.
2. Téléchargez l'archive portable (`Carnet.exe`, rien à installer) ou l'installateur.
3. Au premier lancement, Windows prévient que l'éditeur est inconnu : « Informations complémentaires », puis « Exécuter quand même ».

Ce qui manque encore sous Windows : l'export PDF et la lecture du Calendrier. Le détail est dans le [guide](docs/guide.md#carnet-sous-windows).

## Compiler soi-même

Il faut Rust, Node.js 20 ou plus récent et les outils en ligne de commande Xcode.

```sh
npm install
npm run tauri dev      # lancer en développement
npm run tauri build    # produire Carnet.app
```

## Aller plus loin

- [Synchroniser sur plusieurs Mac](docs/synchronisation.md) : la mise en place pas à pas, du premier Mac au second.
- [Guide complet](docs/guide.md) : mode d'emploi de chaque fonction, raccourcis, emplacement des données, tests.
- [Journal des modifications](CHANGELOG.md).

Carnet est écrit en Rust et en TypeScript, avec Tauri 2, Svelte 5 et CodeMirror 6.

## Licence

[MIT](LICENSE).
