# Carnet

**Français** | [English](README.en.md)

**Vos notes en Markdown, sur votre Mac, synchronisées par Git. Rien d'autre entre vous et vos fichiers.**

Carnet est une application macOS de prise de notes pensée pour les métiers techniques : administration de bases de données, exploitation, sécurité. Tout ce dont on a besoin au quotidien est intégré d'office, sans extension à installer ni compte à créer.

![Carnet : une note de projet avec un tableau et un diagramme, la barre latérale et ses dossiers](docs/captures/projet.png)

## Pourquoi Carnet

- **Vos notes vous appartiennent.** Ce sont de simples fichiers `.md` dans des dossiers. Ils restent lisibles avec n'importe quel éditeur, aujourd'hui comme dans dix ans.
- **Git fait la synchronisation.** Chaque espace est un dépôt : historique complet, retour en arrière, plusieurs Mac, sans service tiers.
- **Rien ne sort sans vous.** Aucune télémétrie, aucun serveur. Les seuls accès réseau sont celui de Git vers le dépôt que vous avez choisi, celui de GitHub quand vous décidez de partager une note par un lien, et la recherche d'une nouvelle version sur GitHub au lancement, qui se désactive dans les réglages.
- **Tout au clavier.** Une palette de commandes, des raccourcis pour chaque geste, et l'aide qui les rappelle.
- **En français ou en anglais.** Carnet se télécharge dans l'une ou l'autre langue : interface, menus, modèles et espace d'exemple. La langue se change ensuite dans les réglages.

## Ce que vous pouvez faire

### Écrire sans quitter le texte

- Le Markdown est rendu en place : titres, listes, cases à cocher, liens et images s'affichent pendant la frappe, et la syntaxe réapparaît sur la ligne où se trouve le curseur.
- **Tableaux visuels** : on édite les cellules directement, on trie, on ajoute lignes et colonnes ; le fichier garde un tableau Markdown propre.
- **Blocs de code colorés** : SQL (T-SQL, PostgreSQL, MySQL, PL/SQL), PowerShell, Bash, Python, JSON, YAML et d'autres, avec un bouton pour copier.
- **Diagrammes Mermaid** rendus en direct, exportables en SVG et en PNG.
- **Images et pièces jointes** : collez une capture d'écran ou glissez un fichier, il est rangé à côté de la note et lié.
- Rechercher et remplacer dans la note, plan de la note, sections repliables par titre, mise en forme au clavier.

| Tableaux qu'on édite comme une grille | Code coloré, prêt à copier |
|---|---|
| ![Un tableau Markdown affiché en grille, avec code et mise en forme dans les cellules](docs/captures/tableaux.png) | ![Blocs de code SQL, Bash, PowerShell et JSON colorés](docs/captures/code.png) |

![Deux diagrammes Mermaid rendus dans la note : un organigramme et un diagramme de séquence](docs/captures/diagrammes.png)

### Retrouver et relier

- **Palette de commandes** (Cmd+K) : ouvrir une note, en créer une, lancer n'importe quelle commande.
- **Recherche plein texte** dans tous les espaces ou dans un seul.
- **Liens entre notes** `[[Titre]]`, y compris d'un espace à l'autre, avec suggestions pendant la frappe. Renommer une note ou un dossier corrige les liens qui y mènent.
- **Rétroliens** : chaque note montre celles qui la citent, et celles qui écrivent son titre sans lien, à lier d'un clic.
- **Tags**, favoris, notes récentes, et un parcours précédent / suivant comme dans un navigateur.

| La palette : tout est à quelques lettres | Les rétroliens : qui cite cette note |
|---|---|
| ![La palette de commandes propose des notes, des commandes et la création d'une note](docs/captures/palette.png) | ![Le panneau des rétroliens liste les notes qui citent la note ouverte](docs/captures/retroliens.png) |

### Suivre ce qui est à faire

- **Actions ouvertes** : toutes les cases non cochées d'un espace, ou de tous, dans une seule vue, triées par échéance, filtrables par personne, les retards en évidence.
- **Rappel du matin** : une notification de macOS pour les actions du jour et celles en retard.
- **Notes de réunion** : un raccourci global, depuis n'importe quelle application, crée la note de la réunion en cours à partir du Calendrier, avec ses participants.
- **Compte rendu par mail** préparé à partir de la note.
- **Journal quotidien** (Cmd+J), avec un calendrier pour ouvrir ou créer la note d'une autre date, et **capture rapide** depuis la barre de menus, pour noter une idée sans ouvrir la fenêtre.
- **Modèles** de notes, par dossier si besoin : onze sont fournis (réunion, incident, décision, projet, procédure...).

![La vue des actions ouvertes : chaque case non cochée avec sa personne, son échéance et sa note](docs/captures/actions.png)

### Synchroniser en confiance

- **Synchronisation automatique** après quelques minutes sans frappe et à la fermeture, ou à la demande. L'authentification passe par votre clé SSH ou par un token rangé dans le Trousseau de macOS, jamais en clair.
- **Conflits résolus dans l'application**, version par version, sans ligne de commande.
- **Détection de secrets** : un mot de passe, un token ou une chaîne de connexion dans une note est surligné pendant la frappe, et l'envoi est bloqué tant que vous n'avez pas tranché.
- **Chiffrement par espace** avec [age](https://age-encryption.org) : les notes restent en clair sur votre Mac, mais partent chiffrées dans le dépôt. La clé vit dans le Trousseau.
- **Historique d'une note** : comparer deux versions côte à côte et en restaurer une, sans rien perdre.

### Partager

- Export d'une note en **HTML autonome**, en **PDF** ou en **Markdown** lisible hors de Carnet, images et diagrammes compris.
- **Partage par un lien** : une note devient une page web à l'adresse non répertoriée (un gist secret de votre compte GitHub), qui suit la note à chaque synchronisation et que vous arrêtez depuis Carnet.
- **Ligne de commande pour les scripts** : `carnet read`, `carnet search`, `carnet append`, `carnet sync`... lisent, modifient et synchronisent les notes depuis un script, en JSON, sans ouvrir de port ni la fenêtre. Voir la [référence](docs/cli.md), en anglais comme les commandes.

## Essayer en cinq minutes

Au premier lancement, ouvrez l'**espace d'exemple** (lien de l'écran de bienvenue, ou menu Aide). C'est un mode d'emploi fait de notes : chaque fonction y est expliquée dans une note qui s'en sert, avec quelques cases « À essayer », et un petit projet fictif montre des notes liées entre elles. Les captures de cette page en viennent. Il reste sur votre ordinateur, et se retire d'un clic.

## Installer

Il faut un Mac Apple Silicon sous macOS 12 ou plus récent.

1. Téléchargez l'archive de la [dernière version](https://github.com/cchopin/calepin/releases/latest) : `Carnet-<version>-macos-arm64.zip` pour la version française, `Carnet-<version>-macos-arm64-en.zip` pour la version anglaise.
2. Décompressez-la et glissez `Carnet.app` dans Applications.
3. Au premier lancement, macOS refuse d'ouvrir l'application, car elle n'est pas signée par un développeur identifié. Autorisez-la dans Réglages Système > Confidentialité et sécurité > « Ouvrir quand même ».

Carnet propose ensuite de créer vos premiers espaces, d'ouvrir un dossier de notes existant ou de découvrir l'application dans l'espace d'exemple. Quand une nouvelle version paraît, Carnet la signale et l'installe si vous le demandez.

### Windows (version d'essai)

Un premier portage existe pour Windows 10 et 11 (64 bits). Il passe les tests automatiques sur Windows, mais il est jeune : attendez-vous à des défauts d'aspect.

1. Installez [Git pour Windows](https://git-scm.com/download/win), dont Carnet se sert pour synchroniser.
2. Téléchargez l'archive portable (`Carnet.exe`, rien à installer) ou l'installateur. Les fichiers dont le nom finit par `-en` sont la version anglaise.
3. Au premier lancement, Windows prévient que l'éditeur est inconnu : « Informations complémentaires », puis « Exécuter quand même ».

Ce qui manque encore sous Windows : l'export PDF et la lecture du Calendrier. Le détail est dans le [guide](docs/guide.md#carnet-sous-windows).

## Compiler soi-même

Il faut Rust, Node.js 20 ou plus récent et les outils en ligne de commande Xcode.

```sh
npm install
npm run tauri dev      # lancer en développement
npm run tauri build    # produire Carnet.app, en français
CARNET_LANGUE=en npm run tauri build    # la version anglaise
```

## Aller plus loin

- [Synchroniser sur plusieurs Mac](docs/synchronisation.md) : la mise en place pas à pas, du premier Mac au second.
- [Guide complet](docs/guide.md) : mode d'emploi de chaque fonction, raccourcis, emplacement des données, tests.
- [Journal des modifications](CHANGELOG.md).
- [Règles du projet](docs/regles.md) : sécurité et qualité du code, et comment elles sont vérifiées.

Carnet est écrit en Rust et en TypeScript, avec Tauri 2, Svelte 5 et CodeMirror 6.

## Licence

[MIT](LICENSE).
