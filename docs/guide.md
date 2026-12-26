# Guide de Carnet

**Français** | [English](guide.en.md)

Mode d'emploi complet, suivi de notes pour qui veut compiler ou modifier l'application. La présentation générale est dans le [README](../README.md).

## Utilisation

Un **espace** est un dossier de notes (par exemple `~/Carnet/pro`). Au premier lancement, Carnet propose de créer les espaces `pro`, `perso` et `autres` dans `~/Carnet`, ou de choisir un dossier existant.

- Le nom de l'espace, en haut de la barre latérale, ouvre un menu pour changer d'espace, en ajouter un ou retirer l'espace courant de la liste (les fichiers restent sur le disque).
- Le fil d'Ariane au-dessus de la note rappelle son emplacement ; la barre du bas indique le nombre de mots et l'état de l'enregistrement.
- Clic sur une note pour l'ouvrir dans un onglet, clic sur un dossier pour le déplier. Au survol d'une ligne, un crayon la renomme et une corbeille la supprime (avec confirmation).
- L'arborescence montre les dossiers, puis les notes par ordre alphabétique. Une note nommée « Accueil » passe avant les autres notes de son dossier.
- Pour ranger à votre façon, glissez une note ou un dossier entre deux autres : un trait montre où l'élément se posera. Déposé au milieu d'un dossier, il y entre. L'ordre choisi est écrit dans `.carnet/reglages.json` : il suit l'espace sur vos autres Mac. Une note créée ensuite se place après les éléments rangés. Clic droit sur un dossier, ou sur le fond de la barre pour la racine, puis « Ranger par ordre alphabétique » rend l'ordre habituel.
- Clic droit dans l'arborescence : nouvelle note, nouveau dossier, renommer, mettre à la corbeille.
- Glisser-déposer une note ou un dossier pour le déplacer, y compris vers la racine.
- Les notes sont enregistrées automatiquement après une courte pause de frappe, au changement d'onglet et à la fermeture.
- Une note modifiée depuis un autre éditeur est rechargée automatiquement tant qu'elle n'a pas de modification en attente dans Carnet.

### Espace d'exemple

Le menu Aide > « Espace d'exemple » (ou la palette, ou le lien de l'écran de bienvenue) ouvre un espace qui sert de mode d'emploi : une note par fonction, chacune avec quelques cases « À essayer », et un petit projet fictif aux notes liées entre elles.

- Il est écrit dans `~/Carnet-exemple`, à côté de vos notes et jamais dans leur dépôt. Il n'a pas de dépôt distant : rien n'en sort.
- Les dates des actions d'exemple sont calculées le jour de la création.
- Vous pouvez le modifier librement, puis le retirer de la liste par le menu de l'espace. Tant que le dossier existe, la commande le rouvre tel que vous l'avez laissé ; supprimez le dossier pour repartir d'un exemple neuf.

### Importer un coffre Obsidian

« Importer un coffre Obsidian... » (menu du nom de l'espace, palette, ou écran de bienvenue) copie un coffre dans un nouvel espace. Le coffre est seulement lu : il reste tel quel, et Obsidian peut continuer à s'en servir.

- **Repris sans changement** : le texte, les liens `[[note]]`, les tags, l'en-tête YAML, les dates de modification.
- **Images et fichiers** : `![[image.png]]` devient une image Markdown, `![[document.pdf]]` un lien vers le fichier. Les tailles (`|300`) sont retirées. Un dossier qui ne contient aucune note est rangé dans un dossier `assets`, et les adresses suivent.
- **Notes incluses** : `![[note]]` devient le lien `[[note]]`, Carnet n'affichant pas une note dans une autre.
- **Notes quotidiennes** : celles nommées `AAAA-MM-JJ`, dans le dossier réglé dans Obsidian (la racine sans réglage), vont dans le journal. Les autres formats de date restent à leur place.
- **Modèles** : ceux du module Modèles d'Obsidian deviennent des modèles de l'espace, avec leurs variables (`{{title}}`, `{{date}}`, `{{time}}`). Ceux de Templater ne sont pas convertis.
- **Laissés tels quels dans le texte** : encadrés `> [!note]`, surlignage `==texte==`, commentaires `%%texte%%`, requêtes Dataview. Les fichiers `.canvas` et `.base` sont copiés, mais Carnet ne les ouvre pas.
- **Non copiés** : les fichiers cachés (dont `.obsidian`, la corbeille et l'historique Git) et les liens symboliques.

Un bilan s'affiche à la fin, avec la liste des images absentes du coffre. Si l'import échoue, la copie commencée est retirée.

### Éditeur

Le Markdown est rendu en place : titres, gras, italique, barré, code en ligne, listes, citations, filets, liens et images. La syntaxe d'un élément réapparaît dès que le curseur arrive sur sa ligne. Le fichier reste du Markdown standard, rien n'est ajouté.

- **Cases à cocher** : `- [ ] tâche` affiche une case cliquable.
- **Liens** : un clic ouvre le lien (navigateur pour `http`, `https` et `mailto`, nouvel onglet pour une note `.md` de l'espace). Sur la ligne en cours d'édition, le clic place le curseur et Cmd+clic ouvre le lien.
- **Blocs de code** : coloration pour SQL (T-SQL par défaut, `postgres`, `mysql`, `plsql`), PowerShell, Bash, Python, JSON, YAML, TOML, Dockerfile et diff. Le bouton « Copier » apparaît au survol de la première ligne du bloc.
- **Images** : glisser une image depuis le Finder la copie dans `assets/` sous son nom d'origine et insère le lien à l'endroit du dépôt. Coller une capture d'écran l'enregistre dans le dossier `assets/` voisin de la note, sous un nom horodaté (`capture-AAAAMMJJ-HHMMSS.png`), et insère le lien. Seules les images locales de l'espace sont affichées ; une image distante reste sous forme de lien.
- **Pièces jointes** : glisser tout autre fichier (script SQL, PDF, archive, 50 Mo au plus) le copie aussi dans `assets/` et insère un lien `[nom](assets/nom)`. Un clic l'ouvre dans son application habituelle ; un fichier que macOS exécuterait (script, application, fichier exécutable) est seulement montré dans le Finder.
- **Coller un lien** : coller une adresse `https://...` ou `mailto:...` sur un texte sélectionné en fait un lien Markdown.
- **Front matter** : l'en-tête YAML entre `---` est reconnu et affiché en retrait.
- **Mise en forme** : menu Format, ou Cmd+B (gras), Cmd+I (italique), Cmd+E (code), Cmd+Maj+X (barré). Le même raccourci retire la mise en forme. Sans sélection, les marques sont posées autour du curseur.
- **Case à cocher au clavier** : Cmd+Entrée coche ou décoche la case de la ligne, ou en crée une si la ligne n'en a pas.
- **Rechercher dans la note** : Cmd+F ouvre la recherche en haut de la note, avec remplacement, casse, mot entier et expression régulière. Cmd+G passe à l'occurrence suivante.
- **Plan de la note** : Cmd+Maj+O liste les titres de la note dans l'ordre ; Entrée y conduit.
- **Replier une section** : un chevron apparaît devant un titre au survol ; un clic cache ce qui suit, jusqu'au prochain titre de même niveau ou de niveau supérieur, et laisse « ... » à la place. Un clic sur le chevron ou sur « ... » le montre à nouveau. Cmd+Option+R fait de même pour la section du curseur ; le menu Affichage replie ou déplie toutes les sections. Rien n'est écrit dans la note : le repli vaut pour l'onglet ouvert et s'oublie à sa fermeture. Une section se déplie d'elle-même quand on y arrive par une recherche, un lien ou le plan.
- **Bloc repliable** : un bloc `<details>`, avec son titre dans `<summary>`, s'affiche comme une carte fermée ; un clic sur le titre montre ou cache son contenu, qui reste du Markdown. Pratique pour les réponses d'un quiz. Chaque balise s'écrit sur sa ligne, avec une ligne vide après `<summary>` et avant `</details>` ; la palette propose « Insérer un bloc repliable ». `<details open>` s'affiche ouvert. Les balises réapparaissent quand le curseur est sur leur ligne. Rien n'est écrit dans la note : à sa prochaine ouverture, les blocs sont de nouveau fermés. Le menu Affichage, qui replie ou déplie toutes les sections, ferme ou ouvre aussi tous les blocs. L'export HTML garde les blocs repliables, l'export PDF les imprime ouverts. GitHub et les sites de documentation affichent ces balises de la même façon.
- **Onglets** : Ctrl+Tab et Ctrl+Maj+Tab passent d'un onglet à l'autre, Cmd+1 à Cmd+8 vont à un onglet précis, Cmd+9 au dernier. Une note ouverte d'un simple clic s'affiche dans un onglet de passage, au titre en italique : la note suivante prend sa place. Cliquer dans la note, y écrire, double-cliquer sur la note ou sur son onglet le garde ouvert. Les onglets ouverts sont retrouvés au lancement suivant. Un clic droit sur un onglet propose de le fermer, de fermer les autres, ceux de droite ou tous, et de montrer la note dans la barre latérale.
- **Affichage** : Cmd+Option+S masque ou affiche la barre latérale. Son bord droit se glisse pour changer sa largeur ; un double-clic dessus revient à la largeur d'origine. Cmd+Plus, Cmd+Moins et Cmd+0 règlent la taille de l'affichage.
- **Note illisible** : un fichier `.md` qui n'est pas du texte UTF-8 n'est pas ouvert, et n'est jamais modifié.

### Tableaux

Un tableau Markdown s'affiche comme une grille éditable. Chaque modification réécrit le source, colonnes alignées.

- **Saisie** : clic dans une cellule, Tab et Maj+Tab pour passer d'une cellule à l'autre. Tab dans la dernière cellule ajoute une ligne. Entrée en fin de ligne insère une ligne en dessous ; ailleurs, Entrée descend d'une ligne. Les flèches haut et bas changent de ligne, Échap sort du tableau.
- **Clic droit** : insérer, déplacer ou supprimer une ligne ou une colonne, aligner la colonne à gauche, au centre ou à droite, supprimer le tableau.
- **Tri** : la flèche qui apparaît au survol d'un en-tête trie la colonne, puis inverse le tri. Les nombres sont triés comme des nombres, les cellules vides restent en bas.
- **Coller** : un tableau copié depuis Excel, Outlook, Teams ou une page web devient un tableau Markdown. La première ligne sert d'en-tête. Dans un bloc de code, le texte est collé tel quel.
- **Insérer** : menu Insertion > Tableau (Cmd+Option+T), ou clic droit dans le texte de la note puis « Tableau... », avec le nombre de lignes et de colonnes.
- **Largeur des colonnes** : glisser le bord droit d'un en-tête ; un double-clic sur ce bord rend à la colonne sa largeur naturelle. Les largeurs sont gardées sur ce Mac, par note et par tableau (reconnu à ses en-têtes) : elles ne sont pas écrites dans le Markdown et ne suivent donc pas la note sur un autre Mac.
- Un tableau écrit à la main ou venu d'un autre éditeur est réaligné à l'enregistrement.

Dans une cellule, les liens `[[note]]`, le code entre accents graves, le gras, l'italique et le barré sont mis en forme ; les signes Markdown réapparaissent dans la cellule où l'on écrit.

Limites connues : les liens Markdown `[texte](adresse)` et les images restent en texte brut dans les cellules, et un tableau imbriqué dans une liste reste en Markdown brut.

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

- **Automatique** : au lancement, chaque espace récupère le dépôt distant (rebase). Après 5 minutes sans modification, et à la fermeture, les changements sont enregistrés dans un commit `notes: mise à jour du AAAA-MM-JJ HH:MM` puis envoyés. Le délai se règle dans les réglages (Cmd+,).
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

- Pendant la frappe, une ligne qui contient un secret est surlignée en rouge dans l'éditeur, avec la règle en infobulle : inutile d'attendre la synchronisation pour le voir.
- « Ouvrir la note » place le curseur sur la ligne concernée.
- « Ignorer ce secret » l'accepte durablement. Seule une empreinte est consignée, dans `.carnet/secrets-ignores.json`, jamais la valeur.

Un mot de passe n'est signalé que s'il en a l'allure (au moins 8 caractères, lettres mêlées de chiffres ou de symboles) : « mot de passe : inchangé » ne bloque rien.

### Chiffrement d'un espace

Fichier > « Chiffrement de l'espace... » (aussi dans la palette et par clic droit sur l'indicateur de synchronisation) chiffre un espace avec [age](https://age-encryption.org). Sur ce Mac, rien ne change : les notes restent des fichiers Markdown lisibles. Dans le dépôt Git, donc sur GitHub, le contenu des notes et des images est chiffré. Un cadenas apparaît dans l'indicateur de synchronisation.

Ce qui reste visible sur le dépôt distant : les noms des fichiers et des dossiers, les dates et messages des commits, la taille approximative des fichiers, et trois fichiers en clair (`.gitattributes`, `.gitignore`, `.carnet/chiffrement.json` qui contient la clé publique).

**La clé.** Elle est créée sur ce Mac et rangée dans le Trousseau de macOS (élément `app.carnet.chiffrement`), jamais dans un fichier de l'espace. Le même dialogue permet de l'afficher, de la copier ou de l'enregistrer dans un fichier. Sauvegardez-la dès l'activation, par exemple dans un gestionnaire de mots de passe : sans elle, la copie de vos notes sur GitHub est illisible et aucun autre Mac ne peut ouvrir l'espace. Le fichier exporté n'est pas protégé par un mot de passe.

**Sur un autre Mac.** Ajoutez l'espace à partir de son dépôt distant. Carnet le signale comme « Espace verrouillé » et demande la clé (collée, ou lue dans le fichier exporté). Tant qu'elle manque, les notes sont illisibles et rien n'est synchronisé.

**Depuis un script.** Pour préparer un Mac sans ouvrir l'application, clonez le dépôt avec `git`, puis donnez la clé sur l'entrée standard : `/Applications/Carnet.app/Contents/MacOS/carnet deverrouiller ~/Carnet`. La clé est vérifiée, rangée dans le Trousseau, et les notes sont remises en clair. Elle n'est jamais passée en argument.

**Sans Carnet.** Les fichiers du dépôt sont des fichiers age ordinaires. Avec l'outil `age` (version 1.3 ou plus récente, pour les clés post-quantiques) et le fichier de clé exporté : `age -d -i cle-carnet.txt note.md`.

**Activation sur un espace déjà synchronisé.** Si rien n'a encore été envoyé, l'historique repart d'un commit chiffré ; les anciennes versions en clair restent sur ce Mac sous la référence `refs/carnet/avant-chiffrement`, qui n'est jamais envoyée. Si des notes ont déjà été envoyées en clair, Carnet prévient et demande confirmation : seules les versions à venir sont chiffrées, les anciennes restent lisibles dans l'historique du dépôt distant. Pour un historique entièrement chiffré, repartez d'un dépôt distant vide.

**Mécanisme retenu.** Des filtres Git (clean et smudge, comme git-crypt), plutôt qu'un dépôt miroir chiffré : un seul dépôt, un historique normal par fichier, et Git lui-même garantit que ce qui entre dans le dépôt passe par le chiffrement. Le filtre est l'application elle-même (`carnet filtre`), il n'y a rien d'autre à installer. Carnet l'inscrit aussi dans la configuration du dépôt, si bien que `git` dans un terminal chiffre, déchiffre et affiche les différences en clair.

- Chaque fichier est chiffré pour une clé age hybride résistante à l'ordinateur quantique (ML-KEM-768 et X25519).
- age ne produit jamais deux fois le même chiffré. Pour qu'une note inchangée ne paraisse pas modifiée, Carnet retient dans `.git/carnet/chiffres` quel objet Git correspond à quel contenu (des empreintes seulement, aucun contenu).
- Deux Mac qui modifient des passages différents d'une même note sont fusionnés ligne à ligne : un pilote de fusion déchiffre, fusionne et rechiffre. Les vrais conflits passent par le dialogue habituel.
- Avant chaque envoi, Carnet vérifie que tout ce qui part est chiffré. Un commit fait à la main sans le filtre est refait chiffré ; à défaut, l'envoi est refusé.
- Une note vide reste vide dans le dépôt : il n'y a rien à chiffrer, et sa taille la montrait déjà vide. Git tient pour modifié un fichier vide dont la version du dépôt ne l'est pas, et refuserait alors de récupérer ce qu'un autre Mac y a écrit. Les notes vides chiffrées par une version antérieure à la 0.7.2 sont remplacées à la synchronisation suivante.

Limites :

- Le chiffrement ne se désactive pas depuis Carnet.
- La clé est rangée dans le Trousseau par l'outil `security` de macOS. Elle est donc lisible par les programmes lancés sous votre session sans demande de confirmation, comme le sont déjà les notes en clair sur le disque. Ce choix évite une demande d'autorisation à chaque nouvelle version de l'application, signée ad hoc.
- La détection de secrets continue d'examiner les notes en clair avant chaque commit.

### Notes de réunion

Cmd+Maj+M, même quand Carnet est en arrière-plan, ou menu Fichier > Note de réunion.

- Carnet lit dans le Calendrier de macOS (où votre compte Exchange ou Outlook est configuré) la réunion en cours et celles qui commencent dans l'heure. Une seule : la note est créée aussitôt. Plusieurs : vous choisissez. Aucune : la note est vierge.
- La note est créée dans `Réunions/AAAA-MM-JJ - <titre>.md`, avec la date, l'heure et les participants dans l'en-tête, le lien Teams de l'invitation, et les sections Ordre du jour, Notes, Décisions, Actions. Refaire le raccourci pour la même réunion rouvre la note existante.
- Si une note du même titre existe à une date antérieure, un lien « Réunion précédente » y conduit.
- **Espace** : l'espace nommé « pro » (ou « work »), sinon l'espace affiché. Les réglages (Cmd+,) permettent d'en imposer un autre.
- **Raccourci** : il se change ou se retire dans les réglages (Cmd+,), avec effet immédiat. Attention : Cmd+Maj+M est aussi le raccourci du micro dans Teams ; tant que Carnet est ouvert, c'est Carnet qui le reçoit.
- **Modèle** : un fichier `.carnet/modeles/réunion.md` dans l'espace remplace le modèle fourni. Variables : `{{date}}`, `{{heure}}`, `{{titre}}`, `{{participants}}`, `{{lien_teams}}`, `{{precedente}}`. Une ligne dont le lien Teams ou la réunion précédente est vide disparaît.
- **Accès au Calendrier** : macOS le demande au premier usage. En cas de refus, la note est vierge ; l'accès se rétablit dans Réglages Système > Confidentialité et sécurité > Calendriers. Carnet ne fait que lire, et seulement les événements du moment.

### Actions ouvertes

Une action s'écrit `- [ ] @personne tâche (AAAA-MM-JJ)` ; la personne et l'échéance sont facultatives.

La vue « Actions ouvertes » (barre latérale, ou Cmd+Maj+A) rassemble les cases non cochées de l'espace affiché (ou de tous les espaces, par le menu en haut à droite), de l'échéance la plus proche à la plus lointaine, les retards en évidence. Elle se filtre par espace, par personne et par échéance. Un clic sur une action ouvre sa note à la bonne ligne. Les cases écrites dans un bloc de code ou dans l'en-tête ne comptent pas.

La pastille rouge à côté de « Actions ouvertes » compte ce qui est à faire aujourd'hui ou en retard ; la vue s'ouvre alors sur le filtre « Aujourd'hui et en retard ». Chaque matin à partir de 8 heures (ou au premier lancement de la journée), une notification de macOS annonce ce nombre. Elle se désactive dans les réglages. macOS peut demander d'autoriser les notifications de Carnet.

### Compte rendu par mail

Sur une note de réunion, le bouton « Compte rendu par mail » (ou menu Fichier > Compte rendu par mail, pour n'importe quelle note) prépare un brouillon : objet, décisions, actions avec leurs échéances. Le texte reste modifiable, puis s'ouvre dans la messagerie par défaut ou se copie dans le presse-papiers. Rien n'est envoyé par Carnet, et les destinataires restent à ajouter.

### Palette de commandes

Cmd+K ouvre la palette : tapez quelques lettres, flèches pour choisir, Entrée pour valider, Échap pour fermer.

- **Ouvrir une note** de n'importe quel espace, par son titre, son dossier ou son espace. Les accents et les majuscules ne comptent pas.
- **Notes récentes** : sans rien taper, les dernières notes ouvertes sont en tête de liste. Cmd+Option+Gauche et Droite reviennent à la note précédente ou repartent vers la suivante.
- **Créer** : la dernière ligne propose de créer une note portant le texte tapé, dans le dossier courant.
- **Déplacer** : « Déplacer la note vers... » liste les dossiers de l'espace de la note ouverte.
- **Changer d'espace** et lancer les commandes des menus (journal, note de réunion, synchronisation, recherche, capture rapide...).

### Recherche

Cmd+Maj+F, ou « Rechercher » dans la barre latérale. La recherche porte sur le texte et le chemin de toutes les notes, dans l'espace affiché d'abord, ou dans tous les espaces par le menu de la recherche.

- Tous les mots tapés doivent se trouver dans la note. Des guillemets cherchent une expression exacte.
- Les accents et les majuscules ne comptent pas, et un fragment suffit : `sys.datab` trouve `sys.databases`.
- Chaque résultat montre jusqu'à trois lignes, mots trouvés en évidence. Un clic sur une ligne ouvre la note à cet endroit.

L'index est construit en mémoire au lancement et suit les modifications, y compris celles faites hors de Carnet. Rien n'est écrit sur le disque.

### Journal quotidien

Cmd+J, ou « Journal du jour » dans la barre latérale, ouvre la note du jour de l'espace affiché : `Journal/AAAA/AAAA-MM-JJ.md`, créée au besoin avec la date en titre.

Pour une autre date, passée ou à venir : Cmd+Maj+J, ou le petit calendrier à droite de « Journal du jour ». Un point marque les jours qui ont déjà une note ; un clic sur un jour ouvre sa note, créée au besoin au même endroit que les autres. Les flèches changent de jour, Page précédente et Page suivante de mois, Entrée valide. Les notes du journal se rangent par date dans la barre latérale, y compris celles créées après coup.

Un fichier `.carnet/modeles/journal.md` dans l'espace remplace ce modèle (variables `{{titre}}`, `{{date}}`, `{{heure}}`).

### Capture rapide

Une icône de carnet est présente dans la barre de menus de macOS tant que Carnet est ouvert. Pour qu'elle soit toujours là, cochez « Lancer Carnet à l'ouverture de session » dans les réglages.

- Un clic ouvre une petite fenêtre de saisie. Cmd+Entrée ajoute le texte à la fin de `Inbox.md` de l'espace choisi, daté, sous forme de puce. Échap ou un clic ailleurs referme la fenêtre ; le texte en cours est gardé.
- L'espace choisi est mémorisé pour la fois suivante.
- Un clic droit sur l'icône propose aussi la note de réunion, l'ouverture de Carnet et la fermeture.

### Réglages

Menu Carnet > « Réglages... » (Cmd+,) :

- le délai sans modification avant la synchronisation automatique ;
- le raccourci global de la note de réunion (cliquez « Modifier » puis tapez le raccourci) ;
- l'espace qui reçoit les notes de réunion ;
- la recherche des nouvelles versions au lancement ;
- le lancement à l'ouverture de session. Carnet démarre alors sans fenêtre et reste dans la barre de menus. Fermer la fenêtre la cache seulement, après enregistrement et envoi ; un clic sur l'icône du Dock la rouvre, Cmd+Q quitte. Carnet installe pour cela un agent de lancement dans `~/Library/LaunchAgents/app.carnet.bureau.plist`, retiré quand la case est décochée. macOS peut signaler l'ajout d'un élément d'arrière-plan.

### Langue

Carnet contient le français et l'anglais : interface, menus, messages d'erreur, modèles fournis et espace d'exemple. Au premier lancement, il prend la langue du système, ou l'anglais si le système n'est ni en français ni en anglais. Le menu Carnet > Langue et les réglages (Cmd+,) permettent de choisir « Français », « English » ou « Langue du système ». Le changement est immédiat : Carnet enregistre les notes ouvertes et recharge la fenêtre.

- Jusqu'à la 0.5.13, Carnet était publié en deux versions, une par langue. En passant à la version unique, Carnet garde la langue choisie dans les réglages ; sans choix, il la reconnaît aux espaces par défaut ou à l'espace d'exemple, et sinon suit le système.
- En anglais, les espaces par défaut s'appellent `work`, `personal` et `other` au lieu de `pro`, `perso` et `autres`. Les espaces déjà créés gardent leur nom.
- Les boîtes de dialogue de macOS, comme le choix d'un dossier, suivent la langue du système.
- Les notes ne sont jamais traduites : seuls les textes de l'application changent.
- Les modèles fournis portent un nom par langue (« réunion » et « meeting », par exemple). Un modèle que vous avez modifié reste tel quel dans son espace.
- En anglais, les notes de réunion vont dans le dossier `Meetings`. Si l'espace a déjà un dossier `Réunions` et pas de dossier `Meetings`, Carnet continue d'y ranger les notes, et inversement.
- L'espace d'exemple anglais est rangé dans `~/Carnet-example`, à côté de l'exemple français (`~/Carnet-exemple`).

### Nouvelles versions

Au lancement, Carnet demande à GitHub quelle est la dernière version publiée. S'il y en a une plus récente, « Version X disponible » apparaît en bas de la barre latérale. Le menu Aide > « Chercher une nouvelle version... » fait la même recherche à la demande.

- **Sur un Mac Apple Silicon** : « Installer » télécharge l'archive depuis la page des versions du dépôt, compare son empreinte SHA-256 à celle que GitHub annonce, vérifie la signature et le numéro de version de l'application reçue, puis la met à la place de celle qui tourne. « Relancer Carnet » enregistre les notes, envoie ce qui attend, quitte et rouvre la nouvelle version. « Plus tard » ne change rien.
- **Sous Linux avec l'AppImage, sous Windows avec la version portable** : « Installer » télécharge le nouveau fichier de la même façon, compare son empreinte, puis le met à la place de celui qui tourne. Il n'y a ni signature ni numéro de version à lire dans ces fichiers : l'empreinte annoncée par GitHub fait foi. « Relancer Carnet » ouvre la nouvelle version une fois l'ancienne arrêtée. Sous Windows, l'ancien programme est gardé à côté sous le nom `Carnet.ancienne` jusqu'au lancement suivant.
- **Ailleurs** (paquet `.deb`, installation Windows, Mac Intel) : le dialogue ouvre la page de téléchargement.
- Rien ne s'installe sans un clic. La demande à GitHub ne porte ni token ni donnée de vos notes. La case « Chercher les nouvelles versions au lancement » des réglages la supprime.
- Limite : l'application est signée ad hoc, sans clé de signature propre à Carnet. L'authenticité d'une version repose donc sur GitHub (connexion https, compte qui publie). macOS peut redemander certaines autorisations après une mise à jour.
- Si Carnet n'a pas le droit d'écrire dans le dossier de l'application, l'installation est refusée avec un message et rien n'est modifié.

### Favoris

L'étoile qui apparaît au survol d'une note dans la barre latérale (ou clic droit > « Ajouter aux favoris », la palette, le menu Fichier) l'épingle en haut de la barre latérale. Les favoris sont propres à chaque espace, rangés dans `.carnet/reglages.json` : ils suivent l'espace sur vos autres Mac, et les renommages.

### Nom et icône d'un espace

Sélecteur d'espace > « Nom et icône de l'espace... ». Une icône, choisie parmi une vingtaine de dessins au trait, remplace l'initiale dans la pastille de l'espace ; la première case rend l'initiale. Dans un dépôt qui contient plusieurs espaces, l'icône est notée avec leur liste et suit donc sur vos autres ordinateurs.

Pour le nom, seul le nom affiché change : le dossier sur le disque et le dépôt distant restent les mêmes. Les liens `[[ancien nom:Titre]]` sont corrigés dans tous les espaces. Si l'espace s'appelait « pro », les notes de réunion continuent d'y aller.

### Renommer

F2 renomme l'élément sélectionné dans l'arborescence. Dans l'éditeur, F2 (ou un double-clic sur le titre au-dessus de la note, ou Fichier > « Renommer la note... ») renomme la note ouverte. Les liens `[[...]]` des autres notes suivent, y compris les liens `[[Dossier/Titre]]` quand un dossier est renommé ou déplacé.

### Liens internes et rétroliens

- `[[Titre de la note]]` crée un lien vers une note du même espace. `[[Titre|texte affiché]]` change le texte, `[[Dossier/Titre]]` précise le dossier quand deux notes portent le même titre. La casse et les accents ne comptent pas.
- `[[espace:Titre]]` désigne une note d'un autre espace, nommé par son nom ou son identifiant (par exemple `[[perso:Courses]]`). L'autocomplétion propose aussi ces notes, et elles apparaissent dans les rétroliens de la note visée. Limite : renommer une note ne corrige pas les liens écrits dans un autre espace.
- Taper `[[` propose les notes de l'espace ; Entrée complète le lien.
- Un clic suit le lien (Cmd+clic sur la ligne en cours d'édition). Si la note n'existe pas, le lien est en pointillés et le clic la crée à côté de la note courante.
- **Rétroliens** : le bas de la fenêtre indique combien de notes citent la note ouverte. Un clic sur ce compteur (ou Cmd+Maj+B) ouvre la liste, avec la ligne de chaque citation.
- **Citations sans lien** : sous les rétroliens, les lignes des autres notes de l'espace qui écrivent le titre de la note ouverte sans lien (casse et accents ignorés, hors blocs de code et adresses). « Lier » transforme la citation en lien `[[...]]` dans la note qui cite. Les titres de moins de trois caractères ne sont pas cherchés.
- Renommer ou déplacer une note met à jour les liens qui la désignent. Renommer ou déplacer un dossier met à jour les liens écrits avec ce dossier (`[[Dossier/Titre]]`).

Ces liens restent du texte ordinaire ailleurs : GitHub les affiche tels quels, entre crochets.

### Tags

Un tag s'écrit `#projet` dans le texte (ou `#projet/alpha` pour un sous-tag), ou dans l'en-tête de la note : `tags: [projet, prod]`. Taper `#` suivi d'une lettre propose les tags déjà employés.

La vue « Tags » (barre latérale, ou Cmd+Maj+T) liste les tags de l'espace affiché, avec le nombre de notes ; le menu en haut à droite passe à un autre espace ou à tous les espaces ; un tag choisi montre ses notes, sous-tags compris. Un clic sur un tag dans une note ouvre cette vue.

### Modèles

Les modèles sont des fichiers Markdown rangés dans `.carnet/modeles/` d'un espace, et ils servent dans tous les espaces. Si deux espaces ont un modèle du même nom, celui de l'espace affiché l'emporte, puis le premier dans l'ordre des espaces. Un modèle créé est rangé dans l'espace affiché ; il se modifie et se supprime depuis n'importe lequel. Onze sont fournis : note simple, réunion, incident, journal, décision, mise en production, point individuel, post-mortem, procédure, projet, revue hebdomadaire.

- **Section « Modèles »** : en bas de la barre latérale, la liste des modèles, communs à tous les espaces. Un clic sur un modèle l'ouvre dans un onglet pour le lire ou le modifier, sans créer de note. Un modèle fourni n'a pas de fichier tant qu'on ne l'a pas ouvert : au premier clic, il est copié dans `.carnet/modeles/` de l'espace, où il se modifie comme les autres. Au survol d'une ligne : créer une note depuis ce modèle, le renommer (crayon), le mettre à la corbeille. Renommer un modèle le garde comme modèle par défaut des dossiers qui s'en servaient. Le « + » du titre crée un modèle.
- **Créer depuis un modèle** : la flèche à côté du bouton « Nouvelle note », le clic droit sur un dossier (« Nouvelle note depuis un modèle... »), le menu Fichier ou la palette.
- **Modèle par défaut d'un dossier** : clic droit sur le dossier, « Modèle par défaut... ». Toute note créée dans ce dossier ou ses sous-dossiers le reçoit (par exemple le modèle d'incident pour `Incidents/`). La palette propose aussi « Modèle par défaut de l'espace... ». Ces choix sont notés dans `.carnet/reglages.json`, donc synchronisés avec l'espace.
- **Modifier ou créer un modèle** : « Modifier un modèle... » dans la palette. Un modèle fourni est d'abord copié dans l'espace ; taper un nouveau nom crée un modèle.
- **Variables** : `{{titre}}`, `{{date}}`, `{{heure}}`, et pour les notes de réunion `{{participants}}`, `{{lien_teams}}`, `{{precedente}}`. Une ligne dont le lien Teams ou la réunion précédente est vide disparaît.

### Historique d'une note

Fichier > « Historique de la note... » (Cmd+Maj+H, ou la palette) liste les versions enregistrées de la note ouverte, de la plus récente à la plus ancienne. Une version locale est enregistrée après une minute sans modification, sans rien envoyer, et à chaque synchronisation de l'espace.

- Un clic sur une version, ou les flèches haut et bas, la compare à la note actuelle : les deux textes sont côte à côte, les lignes qui diffèrent sont surlignées.
- « Restaurer cette version » remplace le texte de la note. Le texte actuel est d'abord enregistré dans l'historique : il reste récupérable de la même façon.
- L'historique suit la note quand elle a été renommée ou déplacée.
- Dans un espace chiffré, les versions sont déchiffrées à la lecture. Les versions d'avant l'activation du chiffrement restent consultables sur le Mac où il a été activé.

### Export HTML, PDF et Markdown

Fichier > « Exporter en HTML... », « Exporter en PDF... » et « Exporter en Markdown... » (aussi dans la palette) exportent la note ouverte à l'emplacement de votre choix.

- **HTML** : un seul fichier autonome. Les styles, les images de l'espace et les diagrammes Mermaid (en SVG) y sont inclus ; il s'ouvre dans n'importe quel navigateur, sans Carnet et sans réseau.
- **PDF** : le même rendu, mis en pages A4 par le système d'impression de macOS.
- **Markdown** : un seul fichier `.md` lisible hors de Carnet. Les liens `[[...]]` deviennent leur texte et les images de l'espace sont incluses dans le fichier ; l'en-tête YAML, le code et les diagrammes Mermaid restent tels quels.
- En HTML et en PDF, l'en-tête YAML n'est pas exporté. Les liens internes apparaissent par leur libellé. Les images distantes restent des liens vers leur adresse.
- Le HTML écrit dans une note est exporté comme du texte, jamais interprété : une note ne peut pas glisser de script dans le fichier produit.
- Les diagrammes sont rendus en thème clair, quel que soit le thème de l'application.

### Partage par un lien

Le bouton « Partager », en haut à droite de la note ouverte (ou Fichier > « Partager par un lien... », ou la palette), publie une copie de la note ouverte dans un gist secret de votre compte GitHub et vous en donne l'adresse. GitHub l'affiche mise en forme : titres, tableaux, cases à cocher, code, diagrammes Mermaid.

- **Savoir si une note est partagée** : le bouton devient « Partagée », en couleur. Un clic ouvre le dialogue qui copie le lien, le met à jour ou arrête le partage.
- **Qui peut lire** : toute personne qui a l'adresse, sans compte GitHub. Un gist secret n'est pas répertorié, mais il n'est pas privé.
- **Ce qui part** : le texte de la note, en clair, hors du chiffrement de l'espace. Les liens `[[...]]` deviennent leur texte. Les images de la note sont publiées dans un second gist secret, à part pour que la page du lien ne montre que la note ; elles sont en clair elles aussi, sous un nom qui ne reprend pas celui du fichier (PNG, JPEG, GIF, WebP, SVG, AVIF, BMP ; 10 Mo par image, 30 au plus). Une image introuvable, trop lourde ou d'un autre format est remplacée par une mention ; les images du web restent. Une image retirée de la note quitte le lien à la mise à jour suivante, mais reste dans l'historique du gist jusqu'à l'arrêt du partage.
- **Secrets** : si la note contient ce que la détection de secrets reconnaît, elle n'est pas publiée.
- **Mise à jour** : le lien suit la note. À chaque synchronisation de l'espace, une note partagée dont le texte a changé est republiée à la même adresse ; « Mettre à jour » le fait tout de suite. Tant que le bouton affiche « Partagée », ce que vous écrivez dans la note finit donc sur le lien. Les versions précédentes restent visibles dans l'historique du gist. Si un secret est détecté, ou si le gist a été supprimé sur GitHub, rien ne part et Carnet le signale. Un Mac sans token ne met rien à jour.
- **Arrêt** : « Arrêter le partage » supprime le gist et celui de ses images, l'adresse ne répond plus. Supprimer une note partagée dans Carnet, ou un dossier qui en contient, arrête son partage. Si le lien n'a pas pu être supprimé (pas de réseau, pas de token sur ce Mac, note supprimée hors de Carnet), Carnet le signale et le dialogue le liste encore, avec les autres notes partagées de l'espace, pour l'arrêter.
- **Token** : au premier partage, Carnet demande un token GitHub limité au droit « gist » (token classique), ou « Gists » en lecture et écriture (token à droits fins). Il est vérifié puis rangé dans le Trousseau, et n'est écrit nulle part ailleurs. « Retirer le token » l'en enlève.
- La liste des notes partagées est dans `.carnet/partages.json` : elle suit l'espace d'un Mac à l'autre, et suit les notes renommées ou déplacées. Sur un autre Mac, il suffit de donner un token pour mettre à jour ou arrêter un lien.

### Ligne de commande pour les scripts

Le programme de Carnet répond aussi à des commandes, sans ouvrir de fenêtre et que Carnet soit lancé ou non : un script, un raccourci ou un autre outil peut ainsi lire, modifier et synchroniser les notes. Aucun port n'est ouvert. Les réponses sont en JSON.

```sh
alias carnet=/Applications/Carnet.app/Contents/MacOS/carnet
carnet capture "rappeler Paul pour le devis"
df -h | carnet journal --stdin
carnet search hébergement --space pro
carnet sync
```

- **Lire** : `spaces`, `notes`, `tree`, `read`, `search`, `actions`, `tags`, `backlinks`.
- **Écrire** : `create`, `write`, `append`, `journal`, `capture`, `folder`, `rename`, `move`, `delete` (vers la corbeille).
- **Synchroniser** : `status`, `sync`. Un conflit ou un secret trouvé arrête la commande, et se règle dans Carnet.

Les noms des commandes, leurs options, les clés du JSON et les messages d'erreur sont en anglais quelle que soit la langue de Carnet : un script marche partout. `carnet help` résume les commandes. La référence complète, avec le format de chaque réponse, les erreurs et des exemples, est dans [cli.fr.md](cli.fr.md).

### Raccourcis

| Raccourci | Action |
|---|---|
| Cmd+K | Palette de commandes |
| Cmd+Maj+F | Rechercher dans les notes |
| Cmd+J | Journal du jour |
| Cmd+Maj+J | Journal à une date, choisie dans un calendrier |
| Cmd+N | Nouvelle note |
| Cmd+Maj+N | Nouveau dossier |
| Cmd+S | Enregistrer tout de suite |
| Cmd+W | Fermer l'onglet |
| Cmd+Maj+S | Synchroniser l'espace maintenant |
| Cmd+Maj+M | Note de réunion (raccourci global, réglable) |
| Cmd+Maj+A | Actions ouvertes |
| Cmd+Maj+T | Tags |
| Cmd+Maj+B | Rétroliens de la note ouverte |
| Cmd+Maj+H | Historique de la note ouverte |
| Cmd+Option+Gauche / Droite | Note précédente / suivante du parcours |
| Cmd+Option+T | Insérer un tableau |
| Cmd+clic | Ouvrir un lien sur la ligne en cours d'édition |
| Cmd+, | Réglages |
| Cmd+F / Cmd+G | Rechercher dans la note / occurrence suivante |
| Cmd+Maj+O | Plan de la note |
| Cmd+Option+R | Replier ou déplier la section du curseur |
| Cmd+B / Cmd+I / Cmd+E / Cmd+Maj+X | Gras / italique / code / barré |
| Cmd+Entrée | Cocher, décocher ou créer une case |
| Ctrl+Tab / Ctrl+Maj+Tab | Onglet suivant / précédent |
| Cmd+1 à Cmd+9 | Aller à un onglet (Cmd+9 : le dernier) |
| Cmd+Option+S | Afficher ou masquer la barre latérale |
| Cmd+Plus / Cmd+Moins / Cmd+0 | Agrandir, réduire, taille normale |
| F2 | Renommer l'élément sélectionné dans l'arborescence, ou la note ouverte depuis l'éditeur |
| Entrée / Échap | Valider ou annuler un renommage |

Le menu Aide > « Raccourcis clavier » affiche cette liste dans l'application.

## Carnet sous Windows

Le portage pour Windows est récent. Il est compilé et testé par GitHub Actions (`.github/workflows/windows.yml`) : les tests Rust, dont la synchronisation Git et le chiffrement de bout en bout, y tournent sur Windows.

- **Prérequis** : Windows 10 ou 11 en 64 bits, [Git pour Windows](https://git-scm.com/download/win) et WebView2 (fourni avec Windows 11 et les Windows 10 à jour). Carnet ne télécharge rien lui-même.
- **Deux formes** : une archive portable, qui ne contient que `Carnet.exe`, et un installateur pour l'utilisateur courant. Les deux rangent la configuration dans `%APPDATA%\Carnet`.
- **Raccourcis** : Ctrl tient le rôle de Cmd, Alt celui d'Option. Le menu Aide > « Raccourcis clavier » les affiche tels qu'ils sont sous Windows.
- **Secrets** : la clé de chiffrement d'un espace et le token de partage sont rangés dans le Gestionnaire d'identification de Windows, jamais dans un fichier. Le token d'un dépôt https est confié à l'assistant d'identification de Git pour Windows.
- **Clé SSH** : Carnet emploie le `ssh` de Windows (`System32\OpenSSH`) quand il est présent. La clé doit être chargée dans l'agent SSH de Windows (service « OpenSSH Authentication Agent », puis `ssh-add`).
- **Fins de ligne** : Carnet demande à Git de ne pas les convertir. Si vous utilisez aussi Git à la main dans le dossier des notes, réglez `git config core.autocrlf false` dans ce dépôt, surtout s'il est chiffré.
- **Noms de fichiers** : Windows refuse `\ / : * ? " < > |`, les noms qui finissent par un point et quelques noms réservés (`CON`, `NUL`...). Une note créée sur un Mac avec un tel nom ne peut pas être récupérée sous Windows.
- **Lancement à l'ouverture de session** : il passe par la clé `Run` du registre de l'utilisateur.
- **Ligne de commande** : `Carnet.exe` n'écrit pas dans la fenêtre d'un terminal. Ses réponses se lisent en les redirigeant, ce que fait un script : `Carnet.exe notes | ConvertFrom-Json` sous PowerShell.
- **Nouvelles versions** : la version portable se met à jour depuis Carnet ; la version installée annonce la version et ouvre sa page.
- **Ce qui manque** : l'export PDF et la lecture du Calendrier (notes de réunion préremplies).

Pour compiler sous Windows : Rust, Node.js 20 ou plus récent, puis `npm install` et `npm run tauri build -- --bundles nsis`.

## Carnet sous Linux

Le portage pour Linux est récent. Il est compilé et testé par GitHub Actions (`.github/workflows/linux.yml`) : les tests Rust, dont la synchronisation Git et le chiffrement de bout en bout, y tournent sur Ubuntu.

- **Prérequis** : un Linux 64 bits (x86) avec un bureau, Git et curl. Le paquet `.deb` demande aussi WebKitGTK 4.1 et la bibliothèque des icônes de notification, que le gestionnaire de paquets installe avec lui ; l'AppImage les contient.
- **Deux formes** : un paquet `.deb` et une AppImage. Les deux rangent la configuration dans `~/.config/carnet` (ou `$XDG_CONFIG_HOME/carnet`).
- **Raccourcis** : Ctrl tient le rôle de Cmd, Alt celui d'Option. Le menu Aide > « Raccourcis clavier » les affiche tels qu'ils sont sous Linux.
- **Secrets** : la clé de chiffrement d'un espace, le token de partage et le token d'un dépôt https sont rangés dans le trousseau du bureau (GNOME Keyring, KWallet), par le Secret Service. Sans trousseau ouvert, Carnet le dit et ne garde rien : il n'écrit jamais un secret dans un fichier.
- **Token d'un dépôt https** : aucun assistant d'identification de Git n'est installé sur tous les Linux, Carnet tient donc ce rôle lui-même. Quand il lance Git, il lui indique la commande `carnet identifiants`, qui lit et range le token dans le trousseau. Git lancé à la main dans un terminal ne s'en sert pas.
- **Clé SSH** : Carnet emploie le `ssh` du système et l'agent SSH de la session.
- **Icône de la zone de notification** : selon le bureau, un clic ouvre son menu plutôt que la capture rapide. Sous GNOME, il faut une extension qui affiche ces icônes.
- **Raccourci global** de la note de réunion : il dépend du bureau et peut rester sans effet sous Wayland.
- **Lancement à l'ouverture de session** : il passe par un fichier `~/.config/autostart/app.carnet.bureau.desktop`.
- **Nouvelles versions** : l'AppImage se met à jour depuis Carnet ; le paquet `.deb` annonce la version et ouvre sa page.
- **Ce qui manque** : l'export PDF et la lecture du Calendrier (notes de réunion préremplies).

Pour compiler sous Linux : Rust, Node.js 20 ou plus récent, les bibliothèques `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libxdo-dev` et `libdbus-1-dev`, puis `npm install` et `npm run tauri build -- --bundles deb,appimage`.

## Données

- Configuration : `~/Library/Application Support/Carnet/config.json` (liste des espaces), `%APPDATA%\Carnet\config.json` sous Windows, `~/.config/carnet/config.json` sous Linux. La variable `CARNET_CONFIG_DIR` permet d'utiliser un autre dossier pour des essais, `CARNET_EVENEMENTS_ESSAI` de remplacer le Calendrier par un fichier JSON d'événements, `CARNET_TROUSSEAU_ESSAI` de remplacer le Trousseau par un dossier (les clés y sont en clair : pour les essais seulement), `CARNET_EXEMPLE_ESSAI` de déplacer le dossier de l'espace d'exemple, `CARNET_EXPORTS_ESSAI` d'écrire les fichiers exportés dans un dossier sans passer par la boîte de dialogue, et `CARNET_LANCEMENT_ESSAI` de remplacer `~/Library/LaunchAgents` par un dossier, et `CARNET_RAPPEL_ESSAI` d'écrire le rappel des actions dans un fichier au lieu d'une notification.
- Dans chaque espace : un dossier `.carnet/` pour les réglages et modèles, un `.gitignore` qui exclut les fichiers système macOS, et le dépôt Git (`.git/`).

Aucune télémétrie. Les seuls accès réseau sont celui de Git vers le dépôt distant que vous avez indiqué, la recherche d'une nouvelle version sur GitHub au lancement (désactivable dans les réglages) et, si vous partagez une note par un lien, l'API de GitHub ; les images distantes ne sont pas chargées. La variable `CARNET_GITHUB_API_ESSAI` remplace l'adresse de cette API pour des essais.

## Compiler Carnet

### Prérequis

- macOS 12 ou plus récent (Apple Silicon en priorité)
- Rust stable (`rustup`)
- Node.js 20 ou plus récent
- Outils en ligne de commande Xcode (`xcode-select --install`), qui fournissent aussi `git`

### Installation et lancement

```sh
npm install
npm run tauri dev
```

### Produire l'application

```sh
npm run tauri build
```

L'application est produite dans `src-tauri/target/release/bundle/macos/Carnet.app`, avec une signature ad hoc.

### Tests

```sh
npm test                       # logique de l'interface (Vitest)
npm run check                  # types TypeScript et Svelte
(cd src-tauri && cargo test)   # logique métier Rust, et chiffrement de bout en bout avec le vrai filtre Git
```

`src-tauri/tests/robustesse.rs` rassemble les cas hors des sentiers battus : note qui n'est pas du texte, noms de fichiers inhabituels ou trop longs, réglages et configuration abîmés, verrou Git laissé par un arrêt brutal, dépôt abîmé.

Les tests du chiffrement utilisent un faux Trousseau (un dossier temporaire) : ils ne touchent pas au Trousseau de macOS.

## Structure du projet

- `src/` : interface (Svelte 5, TypeScript, CodeMirror 6)
- `src-tauri/` : backend Rust (Tauri 2)
