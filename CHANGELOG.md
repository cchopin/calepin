# Journal des modifications

**Français** | [English](CHANGELOG.en.md)

## 0.7.2 - 2026-12-26

- Chiffrement : une note vide ne bloque plus la synchronisation quand un autre poste y écrit. Elle reste désormais vide dans le dépôt, où sa taille la montrait déjà vide ; les notes vides chiffrées par une version précédente sont remplacées à la synchronisation suivante. Installez cette version sur tous vos postes.
- Export : un bloc repliable jamais fermé reste entièrement du texte, balises de son titre comprises.

## 0.7.1 - 2026-12-19

- Nouvelles versions : Carnet accepte d'avance le futur nom de son dépôt, `cchopin/carnet`, pour continuer à se mettre à jour après le changement de nom.

## 0.7.0 - 2026-12-19

- Linux : un premier portage, en paquet `.deb` et en AppImage (64 bits, x86). Les tokens et les clés de chiffrement sont rangés dans le trousseau du bureau (GNOME Keyring, KWallet), la configuration dans `~/.config/carnet`, et Ctrl tient le rôle de Cmd. L'export PDF et la lecture du Calendrier n'y sont pas encore.
- Nouvelles versions : sous Linux avec l'AppImage et sous Windows avec la version portable, Carnet télécharge la nouvelle version, vérifie son empreinte et se remplace lui-même, comme sur un Mac.

## 0.6.2 - 2026-12-19

- Blocs repliables : effacer à côté d'une carte fermée ouvre la carte, au lieu de supprimer d'un coup tout son contenu caché.
- Blocs repliables : un titre rempli de `<` jamais fermés ne ralentit plus Carnet.
- Export : un bloc repliable écrit sans lignes vides garde son contenu mis en forme, et un `<details>` jamais fermé reste du texte, comme dans l'éditeur. Les balises en majuscules sont reconnues.

## 0.6.1 - 2026-12-19

- Blocs repliables : un bloc `<details>` avec son `<summary>` s'affiche comme une carte fermée, qui s'ouvre d'un clic sur son titre. Le contenu reste du Markdown et rien n'est écrit dans la note. La palette propose « Insérer un bloc repliable », l'export HTML garde ces blocs et l'export PDF les imprime ouverts.
- Filet : les tirets d'un `---` ne se voient plus sous le trait.

## 0.6.0 - 2026-12-18

- Une seule application pour le français et l'anglais. Au premier lancement, Carnet prend la langue du système ; le menu Carnet > Langue et les réglages permettent d'en changer, sans relancer. Qui avait la version anglaise garde l'anglais.
- Interface en anglais : le compteur des actions ouvertes et le bouton qui montre la source d'un diagramme sont traduits.
- macOS : la demande d'accès au Calendrier est traduite en anglais.

## 0.5.13 - 2026-12-16

- Import d'un coffre Obsidian (menu du nom de l'espace, palette ou écran de bienvenue) : les notes et les fichiers sont copiés dans un nouvel espace, les images, les inclusions, les modèles et les notes quotidiennes sont adaptés à Carnet, et un bilan liste ce qui est à vérifier. Le coffre n'est jamais modifié.
- Liens : un chemin complet (`[[A/Note]]`) mène toujours à cette note, même écrit depuis un dossier qui contient un autre `A/Note`.

## 0.5.12 - 2026-12-15

- Sécurité : un espace préparé par quelqu'un d'autre (archive, dépôt partagé) ne peut plus faire écrire Carnet hors de son dossier au moyen de liens symboliques, par exemple dans `~/.zshrc`. Un lien vers un fichier absent est refusé, comme l'était déjà un lien vers l'extérieur.
- Sécurité : Carnet ne lance plus les hooks ni `core.fsmonitor` d'un dépôt, et refuse un dépôt dont la configuration locale peut lancer un autre programme ou mener Git hors du dossier. Un réglage de ce genre qui est le vôtre (Git LFS installé pour ce seul dépôt, par exemple) se déplace dans votre configuration Git personnelle.
- Sécurité : un espace chiffré le reste. Si quelqu'un retire le réglage de chiffrement du dépôt distant, ou y met une autre clé, la synchronisation s'arrête au lieu d'envoyer les notes suivantes en clair.
- Sécurité : davantage de pièces jointes sont montrées dans le Finder au lieu d'être ouvertes (raccourcis `.inetloc` et `.fileloc`, profils de configuration, images disque, scripts Python, etc.), et un lien symbolique est jugé sur le fichier qu'il vise.
- Sécurité : une note exportée en HTML interdit les scripts.
- Sécurité : une note qui contient une très longue ligne piégée ne fige plus la recherche de citations, le plan, les tableaux ni le compte rendu.
- Sécurité : une clé de chiffrement enregistrée par-dessus un fichier existant n'est plus lisible par les autres comptes du Mac. Une adresse de dépôt qui contient un mot de passe ou un token est refusée, car elle serait écrite en clair. Le dossier `.git` est hors d'atteinte quelles que soient sa casse et sa profondeur.
- Recherche : les liens symboliques ne sont plus suivis. Des liens en boucle dans un espace bloquaient l'indexation.
- Modèles : un modèle qui est un lien symbolique vers un fichier hors de l'espace est ignoré.

## 0.5.11 - 2026-12-12

- Ligne de commande pour les scripts : le programme de Carnet répond à `carnet spaces`, `notes`, `tree`, `read`, `search`, `actions`, `tags`, `backlinks`, `create`, `write`, `append`, `journal`, `capture`, `folder`, `rename`, `move`, `delete`, `status` et `sync`, sans ouvrir de fenêtre, que Carnet soit lancé ou non. Les réponses sont en JSON, le texte à écrire peut venir de l'entrée standard, et `carnet help` donne la liste. Les commandes, leurs options, les clés du JSON et les messages d'erreur sont en anglais dans les deux versions. Aucun port n'est ouvert ; les commandes ne touchent qu'aux notes et aux dossiers des espaces, et refusent un espace chiffré dont la clé manque. `carnet sync` fait la même synchronisation que Carnet, détection de secrets comprise, et s'arrête sur un conflit, qui se règle dans Carnet. La référence est dans `docs/cli.md`.
- Synchronisation : un verrou par dépôt, partagé entre l'application et la ligne de commande, empêche deux synchronisations de se croiser.

## 0.5.10 - 2026-12-11

- Éditeur : une section se replie d'un clic sur le chevron qui apparaît devant son titre, ou avec Cmd+Option+R. Le contenu caché est remplacé par « ... ». Le menu Affichage replie ou déplie toutes les sections.
- Journal : un calendrier (Cmd+Maj+J, ou le bouton à droite de « Journal du jour ») ouvre ou crée la note d'une autre date, passée ou à venir. Les jours qui ont déjà une note y sont marqués. Une note créée après coup se range à sa date, même dans un dossier rangé à la main.
- Tableaux : une cellule où l'on écrit une barre déjà échappée (`\|`) n'est plus coupée en deux à l'enregistrement.
- Éditeur : coller une adresse sur un texte qui finit par une barre oblique inverse, ou qui contient des crochets déjà échappés, donne un lien correct.

## 0.5.9 - 2026-12-11

- Actions ouvertes : le texte d'une action est mis en forme comme dans la note. Un lien montre son libellé et s'ouvre d'un clic ; le gras, l'italique, le barré et le code sont rendus. Il en va de même des extraits du panneau des rétroliens, où les liens ne se cliquent pas.

## 0.5.8 - 2026-12-10

- Éditeur : le clic droit dans le texte d'une note propose d'insérer un tableau ou un diagramme, de mettre en forme la sélection, et de couper, copier ou coller. Ce qui est inséré va à l'endroit du clic.
- Éditeur : un tableau ou un diagramme inséré depuis un menu ne coupe plus la phrase où se trouve le curseur ; il se place après la ligne.

## 0.5.7 - 2026-12-10

- Anglais : les espaces par défaut s'appellent `work`, `personal` et `other`. Sans réglage, les notes de réunion vont dans l'espace nommé « pro » ou « work ». Les espaces déjà créés ne changent pas.
- Sécurité : dans une note exportée en HTML ou en PDF, un lien `javascript:` ou `data:` écrit dans la note n'est plus cliquable. Seuls les liens vers le web, le mail ou une adresse relative sont gardés.
- Sécurité : Git n'accepte plus que les transports `https`, `ssh` et `file`, même si un dépôt reçu en demandait un autre.
- Sécurité : la bibliothèque `p521`, utilisée par le chiffrement, passe à la version qui corrige l'avis RUSTSEC-2026-0662.
- Règles du projet : `docs/regles.md` décrit les règles de sécurité et de qualité, vérifiées par des tests (`src/lib/regles.test.ts`), par clippy et par un flux GitHub « Contrôle » qui audite aussi les dépendances. `SECURITY.md` dit comment signaler une faille.

## 0.5.6 - 2026-12-10

- Anglais : Carnet est publié en deux versions, française et anglaise, à télécharger au choix (les fichiers de la version anglaise finissent par `-en`). En anglais : l'interface, les menus, les messages d'erreur, les modèles fournis et l'espace d'exemple. La langue se change ensuite dans les réglages, avec effet au lancement suivant, et chaque version se met à jour avec l'archive de sa langue. En anglais, les notes de réunion vont dans `Meetings` et la note d'accueil d'un dossier peut s'appeler `Home`. Un README en anglais accompagne le README français.
- Nouvelles versions : à l'installation, la version est redemandée à GitHub au lieu d'être reprise de ce que l'interface avait reçu.
- Espaces : une icône au trait peut remplacer l'initiale dans la pastille d'un espace (menu de l'espace > « Nom et icône de l'espace... »).

## 0.5.5 - 2026-12-10

- Nouvelles versions : au lancement, Carnet demande à GitHub s'il existe une version plus récente et l'annonce en bas de la barre latérale. Sur Mac (Apple Silicon), un clic la télécharge, vérifie son empreinte et sa signature, remplace l'application et propose de relancer. Ailleurs, le dialogue ouvre la page de téléchargement. Rien ne s'installe sans accord ; la recherche se désactive dans les réglages et se lance aussi par le menu Aide.
- Espace d'exemple : un mode d'emploi fait de notes (écriture, rangement, liens, tags, actions, modèles, tableaux, diagrammes, synchronisation, clé SSH et tokens, chiffrement, partage), avec un petit projet fictif. Il s'ouvre par le menu Aide, la palette ou l'écran de bienvenue, et reste sur l'ordinateur.
- Barre latérale : une étoile au survol d'une note l'ajoute aux favoris ou l'en retire, à côté du crayon et de la corbeille.
- Barre latérale : la section « Favoris » se replie, et ses notes portent l'icône des notes.
- Modèles : sept modèles fournis de plus (décision, mise en production, point individuel, post-mortem, procédure, projet, revue hebdomadaire).
- Tags, actions ouvertes et recherche : les vues s'ouvrent sur l'espace affiché au lieu de tous les espaces. La pastille des actions qui pressent ne compte que l'espace affiché. « Tous les espaces » reste au choix dans chaque vue.

## 0.5.4 - 2026-12-10

- Windows : premier portage. Archive portable et installateur, produits et testés par GitHub Actions. L'export PDF et la lecture du Calendrier n'y sont pas encore.
- Tableaux : le code entre accents graves, le gras, l'italique et le barré sont mis en forme dans les cellules. Les signes Markdown réapparaissent dans la cellule en cours de saisie.
- Modèles : un modèle fourni s'ouvre dans un onglet comme les autres, au lieu d'une fenêtre d'aperçu. Au premier clic, il est copié dans l'espace.

## 0.5.3 - 2026-12-10

- Barre latérale : les notes et les dossiers se rangent à la main. Glisser un élément entre deux autres le place là ; l'ordre est gardé dans les réglages de l'espace et suit la synchronisation. « Ranger par ordre alphabétique », au clic droit sur un dossier ou sur le fond de la barre, rend l'ordre habituel.
- Barre latérale : la note « Accueil » d'un dossier s'affiche avant les autres notes, au lieu de se ranger à la lettre A.

## 0.5.2 - 2026-12-10

- Tableaux : la largeur des colonnes se règle en glissant le bord droit d'un en-tête ; un double-clic rend à la colonne sa largeur naturelle. Les largeurs sont gardées sur ce Mac, sans toucher au Markdown.
- Tableaux : un mot n'est plus coupé en deux dans une colonne étroite tant qu'il tient dans la colonne.
- Diagrammes Mermaid : un libellé long sans espace (nom de table, de vue) n'est plus coupé au milieu.
- Notes récentes : leur mise à jour ne se relance plus en boucle à chaque changement d'onglet.

## 0.5.1 - 2026-12-10

- Modèles : un clic sur un modèle l'ouvre sans créer de note (aperçu pour un modèle fourni). Au survol : créer une note, renommer, mettre à la corbeille.
- Barre latérale : crayon et corbeille au survol d'une note ou d'un dossier.
- Onglets de passage : une note ouverte d'un simple clic s'affiche dans un onglet au titre en italique, remplacé par la note suivante. Cliquer dans la note, y écrire ou double-cliquer la garde ouverte.
- Barre latérale redimensionnable : glisser son bord droit, double-clic pour revenir à la largeur d'origine.
- Clic droit sur un onglet : fermer cet onglet, les autres, ceux de droite ou tous, et montrer la note dans la barre latérale.
- Ajouter un espace : dans le dépôt qui réunit vos espaces, le dialogue ne demande plus d'adresse de dépôt. Il indique le dépôt que l'espace suivra.

## 0.5.0 - 2026-12-10

- Citations sans lien : sous les rétroliens, les notes qui écrivent le titre de la note ouverte sans lien, avec un bouton « Lier ».
- Un lien avec libellé écrit dans un tableau (`[[note\|libellé]]`) est compté dans les rétroliens et suit le renommage de la note.
- Ajouter un espace : quand un dépôt réunit déjà vos espaces, le nouveau y est proposé d'office. Il est synchronisé avec les autres et apparaît sur les autres Mac, sans adresse de dépôt à donner ; le dialogue prévient si le dossier choisi est hors du dépôt.
- Citations sans lien : les tags, chemins, adresses, mots composés et libellés de liens Markdown ne sont pas pris pour des citations.
- Modèles communs à tous les espaces : un modèle rangé dans un espace sert dans les autres.
- Modèles : une section de la barre latérale les liste (clic pour créer une note, crayon pour modifier), et le bouton « Nouvelle note » propose le choix d'un modèle.

## 0.4.0 - 2026-12-10

- Plusieurs espaces dans un même dépôt : le dépôt déclare ses espaces (`.carnet/espaces.json`). Un autre Mac qui le clone les retrouve tous, avec leurs noms ; un espace ajouté, renommé ou retiré sur un Mac suit sur les autres.
- Les liens `[[note]]` s'affichent et s'ouvrent aussi dans les tableaux.

## 0.3.1 - 2026-12-10

- Supprimer une note partagée, ou un dossier qui en contient, arrête son partage : le lien et ses images disparaissent de GitHub. Si GitHub est injoignable ou le token absent, Carnet le signale et le lien reste listé pour être arrêté.

## 0.3.0 - 2026-12-10

- Le lien de partage suit la note : une note partagée est republiée à chaque synchronisation de l'espace, seulement si son texte a changé. Aucun lien n'est créé ni recréé sans geste, et la détection de secrets retient toujours l'envoi.
- Les images de la note partagée sont publiées dans un second gist secret et s'affichent dans la note (PNG, JPEG, GIF, WebP, SVG, AVIF, BMP ; 10 Mo par image, 30 images au plus). Une image retirée de la note quitte le lien à la mise à jour suivante.

## 0.2.1 - 2026-12-10

- Bouton de partage en haut de la note ouverte : « Partager » crée le lien, « Partagée » signale qu'un lien existe et ouvre de quoi le copier, le mettre à jour ou l'arrêter.

## 0.2.0 - 2026-12-09

- Partage d'une note par un lien : Fichier > « Partager par un lien... » publie la note dans un gist secret de GitHub, donne son adresse, et permet de la mettre à jour ou d'arrêter le partage. Token GitHub limité au droit « gist », rangé dans le Trousseau. Une note qui contient un secret détecté n'est pas publiée.

## 0.1.1 - 2026-12-09

- Espace chiffré : un `.gitignore` placé dans un sous-dossier ne bloque plus l'envoi.
- Plusieurs espaces dans un même dépôt : un espace peut être un dossier d'un dépôt Carnet (reconnu à son dossier `.carnet`). Il se synchronise avec ce dépôt, partage son chiffrement et sa clé, et garde son historique et ses conflits. Avant, la synchronisation échouait.
- `carnet deverrouiller <dossier>` : un script d'installation peut remettre la clé d'un espace chiffré déjà cloné, lue sur l'entrée standard, sans ouvrir l'application.

- README réécrit pour présenter l'application ; le mode d'emploi détaillé passe dans `docs/guide.md`.
- Licence MIT.
- Guide pas à pas pour synchroniser sur plusieurs Mac (`docs/synchronisation.md`).

## 0.1.0 - 2026-12-09

### Export en Markdown et corrections

- Fichier > « Exporter en Markdown... » : un fichier `.md` autonome, liens internes remplacés par leur texte et images de l'espace incluses.
- Une note s'ouvre en haut, et chaque onglet retrouve son défilement quand on y revient.
- Une note seulement consultée n'est plus réécrite : ses tableaux ne sont réalignés que si elle a été modifiée.

### Renommer un espace

- Menu des espaces > « Renommer cet espace... » : seul le nom affiché change, le dossier et le dépôt distant restent les mêmes. Les liens `[[ancien nom:Titre]]` sont corrigés dans tous les espaces, et les notes de réunion continuent d'aller dans l'espace qui s'appelait « pro ».

### Confort d'écriture et robustesse

- Rechercher et remplacer dans la note (Cmd+F), en français.
- Menu Format : gras, italique, code, barré, case à cocher (Cmd+Entrée).
- Plan de la note (Cmd+Maj+O) pour aller à un titre.
- Onglets au clavier (Ctrl+Tab, Cmd+1 à Cmd+9), rouverts au lancement suivant.
- Barre latérale masquable (Cmd+Option+S), taille de l'affichage (Cmd+Plus, Cmd+Moins, Cmd+0), étoile des favoris dans le fil d'Ariane.
- Aide > « Raccourcis clavier ».
- Un dialogue ouvert garde le clavier : la frappe ne part plus dans la note restée derrière. Une commande du menu referme la palette.
- Corrections : nom de fichier trop long refusé avec un message clair ; réglages d'un espace abîmés signalés au lieu d'être écrasés ; configuration illisible mise de côté avec un avertissement ; note qui n'est pas du texte UTF-8 expliquée en français ; liens entre espaces résolus par l'identifiant avant le nom.
- Messages de synchronisation plus clairs : verrou Git laissé par un arrêt brutal, disque plein, fichier de plus de 100 Mo, branche protégée, accès refusé, certificat, historiques sans rapport.
- Batterie de tests de robustesse (`src-tauri/tests/robustesse.rs`).

### Confort d'usage, lot C

- Actions : pastille des actions à faire aujourd'hui ou en retard, filtre « Aujourd'hui et en retard », notification de macOS le matin (désactivable).
- Pièces jointes : tout fichier glissé dans une note est copié dans `assets/` et lié ; un clic l'ouvre, sauf s'il est exécutable (il est alors montré dans le Finder).
- Coller une adresse sur une sélection en fait un lien Markdown.
- Liens entre espaces : `[[espace:Titre]]`, avec autocomplétion et rétroliens.

### Confort d'usage, lot B

- Réglages (Cmd+,) : délai de synchronisation, raccourci global de la note de réunion (pris en compte tout de suite), espace des réunions.
- Lancement à l'ouverture de session : Carnet démarre sans fenêtre et reste dans la barre de menus, la capture rapide est toujours disponible. Fermer la fenêtre la cache.
- Favoris : notes épinglées en haut de la barre latérale, par espace, synchronisées avec lui.
- Renommer la note ouverte depuis l'éditeur (F2, double-clic sur le titre, menu Fichier).
- Renommer ou déplacer un dossier corrige les liens `[[Dossier/Titre]]`.

### Confort d'usage, lot A

- Versions locales : l'état de l'espace entre dans l'historique après une minute sans modification, sans envoi. L'historique d'une note a des étapes rapprochées.
- Parcours des notes : note précédente et suivante (Cmd+Option+Gauche et Droite), comme dans un navigateur.
- Palette : sans rien taper, les notes récemment ouvertes sont proposées en tête.
- Secrets signalés pendant la frappe : la ligne est surlignée dans l'éditeur avant toute synchronisation.

### Jalon 10 : historique d'une note et exports

- Historique d'une note (Cmd+Maj+H) : liste des versions, comparaison côte à côte avec la note actuelle, restauration sans perte du texte remplacé. Les renommages sont suivis, les espaces chiffrés sont pris en charge.
- Export d'une note en page HTML autonome : styles, images et diagrammes Mermaid inclus dans le fichier.
- Export d'une note en PDF, mis en pages par le système d'impression de macOS.
- Message de confirmation discret après un export ou une restauration.

### Jalon 9 : chiffrement par espace

- Chiffrement optionnel d'un espace avec age : les notes restent en clair sur le Mac, leur contenu est chiffré dans le dépôt Git et sur GitHub.
- Filtres Git clean et smudge servis par l'application elle-même, pilote de fusion qui garde la fusion ligne à ligne, différences en clair dans un terminal.
- Clé créée sur le Mac et rangée dans le Trousseau de macOS ; affichage, copie et export dans un fichier pour la sauvegarder.
- Espace chiffré ouvert sur un autre Mac : état « Espace verrouillé » et import de la clé.
- Contrôle avant chaque envoi : rien de lisible ne part, un commit fait sans le filtre est rechiffré.
- Avertissement à l'activation si des notes ont déjà été envoyées en clair.

### Jalon 8 : liens internes, tags et modèles

- Liens internes `[[note]]` avec autocomplétion, création de la note manquante au clic, et panneau de rétroliens.
- Les liens suivent le renommage et le déplacement d'une note.
- Tags dans le texte (`#tag`) et dans l'en-tête, autocomplétion, vue par tag.
- Modèles par espace dans `.carnet/modeles/`, modèle par défaut par dossier, modèles fournis : note simple, réunion, incident, journal.

### Jalon 7 : navigation et capture

- Palette de commandes (Cmd+K) : ouvrir, créer et déplacer une note, changer d'espace, lancer une commande.
- Recherche plein texte (Cmd+Maj+F) dans tous les espaces ou un seul, avec extraits et ouverture à la ligne.
- Journal quotidien (Cmd+J) dans `Journal/AAAA/AAAA-MM-JJ.md`.
- Capture rapide depuis la barre de menus de macOS, ajoutée à `Inbox.md` de l'espace choisi.

### Jalon 6 : notes de réunion et actions ouvertes

- Note de réunion préremplie depuis le Calendrier de macOS, par un raccourci global (Cmd+Maj+M, réglable).
- Modèle de note de réunion, lien Teams de l'invitation, lien vers la réunion précédente du même titre.
- Vue « Actions ouvertes » sur tous les espaces, filtrable par espace, personne et échéance.
- Compte rendu par mail : brouillon avec décisions et actions, ouvert dans la messagerie ou copié.
- Correction : les liens web des notes ne s'ouvraient pas, faute d'autorisation dans la configuration.

### Jalon 5 : synchronisation Git et détection de secrets

- Chaque espace est un dépôt Git : récupération au lancement, commit et envoi automatiques après 5 minutes d'inactivité et à la fermeture.
- Indicateur d'état dans la barre de titre, synchronisation à la demande (Cmd+Maj+S).
- Conflits présentés côte à côte, avec le choix de garder une version ou les deux, sans jamais rien écraser.
- Assistant d'ajout d'espace avec dépôt distant : clonage ou rattachement d'un dossier existant.
- Authentification par l'agent SSH ou par un token GitHub rangé dans le Trousseau.
- Détection de secrets avant chaque commit, avec indication de la note et de la ligne, et possibilité d'ignorer.
- Quitter (Cmd+Q) enregistre désormais les notes en cours avant de fermer.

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
