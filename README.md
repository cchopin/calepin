# Carnet

**Français** | [English](README.en.md)

**Vos notes en Markdown, sur votre ordinateur, synchronisées par Git. Rien d'autre entre vous et vos fichiers.**

Carnet est une application macOS de prise de notes pensée pour les métiers techniques : administration de bases de données, exploitation, sécurité. Tout ce dont on a besoin au quotidien est intégré d'office, sans extension à installer ni compte à créer.

![Carnet : une note de projet avec un tableau et un diagramme, la barre latérale et ses dossiers](docs/captures/projet.png)

Site : [carnet.tely.info](https://carnet.tely.info/)

## Pourquoi Carnet

- **Vos notes vous appartiennent.** Ce sont de simples fichiers `.md` dans des dossiers. Ils restent lisibles avec n'importe quel éditeur, aujourd'hui comme dans dix ans.
- **Git fait la synchronisation.** Chaque espace est un dépôt : historique complet, retour en arrière, plusieurs Mac, sans service tiers.
- **Rien ne sort sans vous.** Aucune télémétrie, aucun serveur. Les seuls accès réseau sont celui de Git vers le dépôt que vous avez choisi, celui de GitHub quand vous décidez de partager une note par un lien, et la recherche d'une nouvelle version sur GitHub au lancement, qui se désactive dans les réglages.
- **Tout au clavier.** Une palette de commandes, des raccourcis pour chaque geste, et l'aide qui les rappelle.
- **En français ou en anglais.** Interface, menus, modèles et espace d'exemple suivent la langue du système, et un menu permet d'en changer à tout moment.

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
- **Chiffrement par espace** avec [age](https://age-encryption.org) : les notes restent en clair sur votre ordinateur, mais partent chiffrées dans le dépôt. La clé vit dans le Trousseau.
- **Historique d'une note** : comparer deux versions côte à côte et en restaurer une, sans rien perdre.

### Partager

- Export d'une note en **HTML autonome**, en **PDF** ou en **Markdown** lisible hors de Carnet, images et diagrammes compris.
- **Partage par un lien** : une note devient une page web à l'adresse non répertoriée (un gist secret de votre compte GitHub), qui suit la note à chaque synchronisation et que vous arrêtez depuis Carnet.

### Automatiser depuis un script

Le programme de Carnet répond aussi à des commandes : une API en ligne de commande pour lire, modifier et synchroniser ses notes depuis un script, un raccourci ou un autre outil. Elle marche que Carnet soit ouvert ou non, n'ouvre aucun port et répond en JSON.

```sh
alias carnet=/Applications/Carnet.app/Contents/MacOS/carnet

carnet capture "rappeler Paul pour le devis"       # une ligne datée dans Inbox.md
df -h | carnet journal --stdin                     # la sortie d'une commande dans le journal du jour
carnet search hébergement --space pro              # recherche plein texte, en JSON
carnet actions | jq '.[] | select(.due != null)'   # les cases non cochées qui ont une échéance
carnet sync                                        # commit, récupération et envoi, comme dans Carnet
```

- **Lire** : `spaces`, `notes`, `tree`, `read`, `search`, `actions`, `tags`, `backlinks`.
- **Écrire** : `create`, `write`, `append`, `journal`, `capture`, `folder`, `rename`, `move`, `delete` (vers la corbeille). Renommer ou déplacer corrige les liens, comme dans Carnet.
- **Synchroniser** : `status`, `sync`, avec la détection de secrets et le chiffrement de l'espace. Un conflit arrête la commande et se règle dans Carnet.
- **Garde-fous** : les commandes ne touchent qu'aux notes et aux dossiers des espaces, jamais à `.git`, aux réglages ni aux pièces jointes, et refusent un espace chiffré dont la clé manque.

Les commandes, leurs options, les clés du JSON et les messages d'erreur sont en anglais quelle que soit la langue de Carnet. `carnet help` les résume ; la [référence](docs/cli.fr.md) décrit chaque commande et le format de sa réponse.

## Essayer en cinq minutes

Au premier lancement, ouvrez l'**espace d'exemple** (lien de l'écran de bienvenue, ou menu Aide). C'est un mode d'emploi fait de notes : chaque fonction y est expliquée dans une note qui s'en sert, avec quelques cases « À essayer », et un petit projet fictif montre des notes liées entre elles. Les captures de cette page en viennent. Il reste sur votre ordinateur, et se retire d'un clic.

## Venir d'Obsidian

« Importer un coffre Obsidian » (écran de bienvenue, menu du nom de l'espace ou palette) copie un coffre dans un nouvel espace. Les liens, les tags et l'en-tête des notes restent tels quels ; les images, les pièces jointes, les modèles et les notes quotidiennes sont adaptés à Carnet. Le coffre n'est jamais modifié, et un bilan liste ce qui est à vérifier.

| Choisir le coffre | Lire le bilan |
|---|---|
| ![La fenêtre d'import : le coffre, le nom de l'espace et son dossier](docs/captures/import-obsidian.png) | ![Le bilan de l'import : notes, images, modèles, liens réécrits et une image absente du coffre](docs/captures/import-obsidian-bilan.png) |

Ce qui est converti et ce qui ne l'est pas est détaillé dans le [guide](docs/guide.md#importer-un-coffre-obsidian).

## Installer

Il faut un Mac Apple Silicon sous macOS 12 ou plus récent.

1. Téléchargez l'archive de la [dernière version](https://github.com/cchopin/calepin/releases/latest) : `Carnet-<version>-macos-arm64.zip`.
2. Décompressez-la et glissez `Carnet.app` dans Applications.
3. Au premier lancement, macOS refuse d'ouvrir l'application, car elle n'est pas signée par un développeur identifié. Autorisez-la dans Réglages Système > Confidentialité et sécurité > « Ouvrir quand même ».

Carnet propose ensuite de créer vos premiers espaces, d'ouvrir un dossier de notes existant, d'importer un coffre Obsidian ou de découvrir l'application dans l'espace d'exemple. Quand une nouvelle version paraît, Carnet la signale et l'installe si vous le demandez.

### Windows

Un premier portage existe pour Windows 10 et 11 (64 bits). Il passe les tests automatiques sur Windows, mais il est jeune : attendez-vous à des défauts d'aspect.

1. Installez [Git pour Windows](https://git-scm.com/download/win), dont Carnet se sert pour synchroniser.
2. Téléchargez l'archive portable (`Carnet.exe`, rien à installer) ou l'installateur.
3. Au premier lancement, Windows prévient que l'éditeur est inconnu : « Informations complémentaires », puis « Exécuter quand même ».

La version portable se met à jour depuis Carnet. Ce qui manque encore sous Windows : l'export PDF et la lecture du Calendrier. Le détail est dans le [guide](docs/guide.md#carnet-sous-windows).

### Linux

Un premier portage existe pour Linux (64 bits, x86). Il passe les tests automatiques sur Ubuntu et a été essayé dans un bureau virtuel, pas encore sur une vraie machine : attendez-vous à des défauts d'aspect.

1. Installez Git et curl, dont Carnet se sert pour synchroniser et partager.
2. Téléchargez le paquet `.deb` (Debian, Ubuntu et dérivés) ou le fichier `.AppImage`, qui se lance tel quel une fois rendu exécutable.
3. Il faut un trousseau ouvert dans la session (GNOME Keyring ou KWallet) : Carnet y range les tokens et les clés de chiffrement, jamais dans un fichier.

L'AppImage se met à jour depuis Carnet ; le paquet `.deb` annonce les nouvelles versions. Ce qui manque encore sous Linux : l'export PDF et la lecture du Calendrier. Le détail est dans le [guide](docs/guide.md#carnet-sous-linux).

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
- [Ligne de commande](docs/cli.fr.md) : la référence de l'API pour les scripts.
- [Journal des modifications](CHANGELOG.md).
- [Règles du projet](docs/regles.md) : sécurité et qualité du code, et comment elles sont vérifiées.

Carnet est écrit en Rust et en TypeScript, avec Tauri 2, Svelte 5 et CodeMirror 6.

Le site est construit par `node site/construire.mjs` : sa page d'accueil est dans `site/`, le reste vient de `docs/`.

## Licence

[MIT](LICENSE).
