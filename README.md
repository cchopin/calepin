# Carnet

Application macOS de prise de notes. Les notes sont des fichiers Markdown standards, rangés dans des dossiers et (à terme) synchronisés avec GitHub par Git. Tout est intégré d'office : aucune extension à installer.

État actuel : jalon 5 sur 10 (espaces, arborescence, onglets, sauvegarde automatique, éditeur en live preview, tableaux visuels, diagrammes Mermaid, synchronisation Git, détection de secrets). Voir `CHANGELOG.md`.

## Prérequis

- macOS 12 ou plus récent (Apple Silicon en priorité)
- Rust stable (`rustup`)
- Node.js 20 ou plus récent
- Outils en ligne de commande Xcode (`xcode-select --install`), qui fournissent aussi `git`

## Installation et lancement

```sh
npm install
npm run tauri dev
```

## Compilation

```sh
npm run tauri build
```

L'application est produite dans `src-tauri/target/release/bundle/macos/Carnet.app`, avec une signature ad hoc.

## Tests

```sh
npm test                       # logique de l'interface (Vitest)
npm run check                  # types TypeScript et Svelte
(cd src-tauri && cargo test)   # logique métier Rust
```

## Utilisation

Un **espace** est un dossier de notes (par exemple `~/Carnet/pro`). Au premier lancement, Carnet propose de créer les espaces `pro`, `perso` et `autres` dans `~/Carnet`, ou de choisir un dossier existant.

- Le nom de l'espace, en haut de la barre latérale, ouvre un menu pour changer d'espace, en ajouter un ou retirer l'espace courant de la liste (les fichiers restent sur le disque).
- Le fil d'Ariane au-dessus de la note rappelle son emplacement ; la barre du bas indique le nombre de mots et l'état de l'enregistrement.
- Clic sur une note pour l'ouvrir dans un onglet, clic sur un dossier pour le déplier.
- Clic droit dans l'arborescence : nouvelle note, nouveau dossier, renommer, mettre à la corbeille.
- Glisser-déposer une note ou un dossier pour le déplacer, y compris vers la racine.
- Les notes sont enregistrées automatiquement après une courte pause de frappe, au changement d'onglet et à la fermeture.
- Une note modifiée depuis un autre éditeur est rechargée automatiquement tant qu'elle n'a pas de modification en attente dans Carnet.

### Éditeur

Le Markdown est rendu en place : titres, gras, italique, barré, code en ligne, listes, citations, filets, liens et images. La syntaxe d'un élément réapparaît dès que le curseur arrive sur sa ligne. Le fichier reste du Markdown standard, rien n'est ajouté.

- **Cases à cocher** : `- [ ] tâche` affiche une case cliquable.
- **Liens** : un clic ouvre le lien (navigateur pour `http`, `https` et `mailto`, nouvel onglet pour une note `.md` de l'espace). Sur la ligne en cours d'édition, le clic place le curseur et Cmd+clic ouvre le lien.
- **Blocs de code** : coloration pour SQL (T-SQL par défaut, `postgres`, `mysql`, `plsql`), PowerShell, Bash, Python, JSON, YAML, TOML, Dockerfile et diff. Le bouton « Copier » apparaît au survol de la première ligne du bloc.
- **Images** : glisser une image depuis le Finder la copie dans `assets/` sous son nom d'origine et insère le lien à l'endroit du dépôt. Coller une capture d'écran l'enregistre dans le dossier `assets/` voisin de la note, sous un nom horodaté (`capture-AAAAMMJJ-HHMMSS.png`), et insère le lien. Seules les images locales de l'espace sont affichées ; une image distante reste sous forme de lien.
- **Front matter** : l'en-tête YAML entre `---` est reconnu et affiché en retrait.

### Tableaux

Un tableau Markdown s'affiche comme une grille éditable. Chaque modification réécrit le source, colonnes alignées.

- **Saisie** : clic dans une cellule, Tab et Maj+Tab pour passer d'une cellule à l'autre. Tab dans la dernière cellule ajoute une ligne. Entrée en fin de ligne insère une ligne en dessous ; ailleurs, Entrée descend d'une ligne. Les flèches haut et bas changent de ligne, Échap sort du tableau.
- **Clic droit** : insérer, déplacer ou supprimer une ligne ou une colonne, aligner la colonne à gauche, au centre ou à droite, supprimer le tableau.
- **Tri** : la flèche qui apparaît au survol d'un en-tête trie la colonne, puis inverse le tri. Les nombres sont triés comme des nombres, les cellules vides restent en bas.
- **Coller** : un tableau copié depuis Excel, Outlook, Teams ou une page web devient un tableau Markdown. La première ligne sert d'en-tête. Dans un bloc de code, le texte est collé tel quel.
- **Insérer** : menu Insertion > Tableau (Cmd+Option+T), avec le nombre de lignes et de colonnes.
- Un tableau écrit à la main ou venu d'un autre éditeur est réaligné à l'enregistrement.

Limites connues : le contenu des cellules est affiché en texte brut (pas de gras ni de liens rendus), et un tableau imbriqué dans une liste reste en Markdown brut.

### Diagrammes Mermaid

Un bloc ```` ```mermaid ```` est remplacé par son diagramme.

- **Source et rendu** : au survol du diagramme, « Afficher le source » place le curseur dans le bloc (un double-clic sur le diagramme fait de même). Le source s'affiche alors au-dessus du diagramme, qui se redessine pendant la frappe. « Masquer le source », ou simplement sortir le curseur du bloc, revient au diagramme seul.
- **Erreurs** : une syntaxe invalide affiche un message avec le numéro de ligne. Le dernier diagramme valide reste visible, estompé, et le reste de la note n'est pas affecté.
- **Export** : les boutons « SVG » et « PNG » enregistrent le diagramme à l'emplacement de votre choix. Le PNG est en double résolution, sur le fond du thème en cours.
- **Modèles** : menu Insertion > Diagramme (organigramme, séquence, Gantt, entités et relations, états).
- Les diagrammes suivent le thème clair ou sombre de macOS.

Les libellés sont rendus en texte SVG simple, pour que les exports s'ouvrent partout ; le HTML dans les libellés n'est pas pris en charge.

Limite connue : déplacer une note ne déplace pas encore ses images.

Seuls les dossiers et les fichiers `.md` sont affichés. Les éléments cachés et les dossiers `assets` sont masqués.

### Synchronisation Git

Chaque espace est un dépôt Git local, avec ou sans dépôt distant. Carnet utilise le `git` du système.

- **Automatique** : au lancement, chaque espace récupère le dépôt distant (rebase). Après 5 minutes sans modification, et à la fermeture, les changements sont enregistrés dans un commit `notes: mise à jour du AAAA-MM-JJ HH:MM` puis envoyés. Le délai se règle par `inactivite_minutes` dans `config.json`.
- **À la demande** : menu Fichier > Synchroniser maintenant (Cmd+Maj+S), ou un clic sur l'indicateur.
- **Indicateur**, en haut à droite : à jour, modifications locales, synchronisation en cours, erreur, conflit, envoi bloqué par un secret, ou « Enregistré sur ce Mac » quand l'espace n'a pas de dépôt distant. Le survol donne le détail, le clic droit les autres actions.
- **Dépôt distant** : menu Fichier > Dépôt distant, ou champ « Dépôt distant » de l'assistant d'ajout d'espace. Avec une adresse, l'assistant clone le dépôt si le dossier est vide ; sinon il relie le dossier existant au dépôt et réunit les notes des deux côtés.
- **Authentification** : une adresse SSH (`git@github.com:compte/notes.git`) passe par vos clés et l'agent SSH. Une adresse `https://` peut utiliser un token GitHub, saisi dans le dialogue et rangé dans le Trousseau de macOS ; Carnet ne l'écrit dans aucun fichier.
- **Conflits** : quand une note a changé ici et dans le dépôt distant, rien n'est écrasé. Les deux versions s'affichent côte à côte, différences en évidence, et vous gardez celle de ce Mac, celle du dépôt, ou les deux (la version de ce Mac est alors conservée dans une copie « note (version locale date) »). En attendant votre choix, la note reste telle qu'elle était sur ce Mac. « Annuler la synchronisation » revient à l'état d'avant.

Si plusieurs commits attendaient l'envoi au moment d'un conflit, ils sont regroupés en un seul pour ne poser la question qu'une fois.

Un dossier situé dans le dépôt Git d'un autre projet n'est pas synchronisé : Carnet ne touche pas à ce dépôt.

Limites connues : pas de récupération périodique en cours de session (seulement au lancement et à chaque envoi) ; une application lancée depuis le Finder ne voit pas un agent SSH défini seulement dans la configuration du shell (dans ce cas, déclarez-le par `IdentityAgent` dans `~/.ssh/config`).

### Détection de secrets

Avant chaque commit, les fichiers ajoutés ou modifiés sont examinés : tokens GitHub, clés AWS et Azure, clés privées, chaînes de connexion SQL Server avec mot de passe, mots de passe et clés d'API écrits en clair. Si un secret est trouvé, rien n'est enregistré dans l'historique ni envoyé, et un dialogue indique la note et la ligne.

- « Ouvrir la note » place le curseur sur la ligne concernée.
- « Ignorer ce secret » l'accepte durablement. Seule une empreinte est consignée, dans `.carnet/secrets-ignores.json`, jamais la valeur.

Un mot de passe n'est signalé que s'il en a l'allure (au moins 8 caractères, lettres mêlées de chiffres ou de symboles) : « mot de passe : inchangé » ne bloque rien.

### Raccourcis

| Raccourci | Action |
|---|---|
| Cmd+N | Nouvelle note |
| Cmd+Maj+N | Nouveau dossier |
| Cmd+S | Enregistrer tout de suite |
| Cmd+W | Fermer l'onglet |
| Cmd+Maj+S | Synchroniser l'espace maintenant |
| Cmd+Option+T | Insérer un tableau |
| Cmd+clic | Ouvrir un lien sur la ligne en cours d'édition |
| F2 | Renommer l'élément sélectionné dans l'arborescence |
| Entrée / Échap | Valider ou annuler un renommage |

## Données

- Configuration : `~/Library/Application Support/Carnet/config.json` (liste des espaces). La variable `CARNET_CONFIG_DIR` permet d'utiliser un autre dossier pour des essais.
- Dans chaque espace : un dossier `.carnet/` pour les réglages et modèles, un `.gitignore` qui exclut les fichiers système macOS, et le dépôt Git (`.git/`).

Aucune télémétrie. Le seul accès réseau est celui de Git vers le dépôt distant que vous avez indiqué ; les images distantes ne sont pas chargées.

## Structure du projet

- `src/` : interface (Svelte 5, TypeScript, CodeMirror 6)
- `src-tauri/` : backend Rust (Tauri 2)
