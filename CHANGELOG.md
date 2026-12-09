# Journal des modifications

## Non publié

### Jalon 4 : diagrammes Mermaid

- Rendu en direct des blocs `mermaid`, avec bascule entre le source et le diagramme.
- Message d'erreur lisible en cas de syntaxe invalide, sans effet sur le reste de la note.
- Export des diagrammes en SVG et en PNG.
- Modèles : organigramme, séquence, Gantt, entités et relations, états.
- Diagrammes accordés au thème clair ou sombre.
- Boîtes de dialogue du système en français.
- Correction : les clics et les flèches du clavier tombaient une ligne trop bas sous un titre de niveau 1.

### Interface et images

- Nouvel habillage : barre de titre intégrée, sélecteur d'espace avec pastille de couleur, icônes dans l'arborescence et les onglets, fil d'Ariane, barre d'état (mots, caractères, enregistrement), écran d'accueil et écran vide plus complets.
- Rendu des notes affiné : titres, citations, cases à cocher, code en ligne, tableaux.
- Glisser-déposer d'images depuis le Finder dans une note.

### Jalon 3 : tableaux

- Édition visuelle des tableaux Markdown : navigation au clavier, ajout de lignes avec Tab ou Entrée.
- Menu contextuel : insérer, déplacer, supprimer lignes et colonnes, alignement des colonnes.
- Tri par colonne depuis l'en-tête.
- Coller intelligent depuis Excel, Outlook, Teams ou le web (HTML ou texte tabulé).
- Commande « Insérer un tableau » avec choix des dimensions.
- Source Markdown réaligné à chaque modification et à l'enregistrement.

### Jalon 2 : éditeur en live preview

- Rendu en place des titres, du gras, de l'italique, du barré, du code en ligne, des listes, des citations, des filets et des liens ; la syntaxe réapparaît sur la ligne active.
- Cases à cocher cliquables.
- Liens cliquables vers le navigateur ou vers une autre note de l'espace.
- Blocs de code colorés (SQL, PowerShell, Bash, Python, JSON, YAML, TOML, Dockerfile, diff) avec bouton de copie.
- Images affichées dans la note ; une capture collée est enregistrée dans `assets/` avec un nom horodaté.
- Front matter YAML reconnu.

### Jalon 1 : squelette, espaces et arborescence

- Application Tauri 2 avec interface Svelte 5 et éditeur CodeMirror 6 (Markdown brut pour l'instant).
- Espaces : création des espaces par défaut, ajout d'un dossier existant ou nouveau, retrait, sélecteur.
- Arborescence : création, renommage, déplacement par glisser-déposer, mise à la corbeille macOS.
- Onglets de notes ouvertes, sauvegarde automatique avec écriture atomique.
- Rechargement des notes modifiées hors de Carnet.
- Barre de menus en français, thème clair ou sombre selon le réglage macOS.
