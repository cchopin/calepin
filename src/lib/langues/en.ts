// Dictionnaire anglais : texte français du code, puis sa traduction.
// Les textes sont écrits pour macOS ; `plateforme.ts` y remplace le vocabulaire sous Windows.

export const EN: Record<string, string> = {
  // --- Exemples de saisie ---
  "#projet": "#project",
  "- [ ] @personne tâche (AAAA-MM-JJ)": "- [ ] @person task (YYYY-MM-DD)",
  "[[titre de la note]]": "[[note title]]",
  "tags: [projet, prod]": "tags: [project, prod]",
  "AGE-SECRET-KEY-PQ-1...": "AGE-SECRET-KEY-PQ-1...",
  "ghp_... ou github_pat_...": "ghp_... or github_pat_...",
  "git@github.com:compte/notes.git": "git@github.com:account/notes.git",
  pro: "work",

  // --- Mots courants ---
  Ajouter: "Add",
  Annuler: "Cancel",
  Aucun: "None",
  Choisir: "Choose",
  Copier: "Copy",
  "Copié": "Copied",
  Dossier: "Folder",
  Enregistrer: "Save",
  "Enregistré": "Saved",
  Espace: "Space",
  Fermer: "Close",
  Installer: "Install",
  "Insérer": "Insert",
  Lier: "Link",
  Message: "Message",
  Modifier: "Change",
  Nom: "Name",
  Notes: "Notes",
  Objet: "Subject",
  Ouvrir: "Open",
  Partager: "Share",
  "Partagée": "Shared",
  "Plus tard": "Later",
  Rechercher: "Search",
  Renommer: "Rename",
  Retirer: "Remove",
  "Réessayer": "Retry",
  "Réglages": "Settings",
  Tags: "Tags",
  Versions: "Versions",
  "Arrêter": "Stop",
  "Actualiser": "Refresh",
  "Déverrouiller": "Unlock",
  "Mettre à jour": "Update",
  "Préparation...": "Preparing...",

  // --- Genres de la palette ---
  Commande: "Command",
  Note: "Note",
  "Récente": "Recent",
  Titre: "Heading",
  "Modèle": "Template",
  "Créer": "Create",

  // --- Accueil et fenêtre principale ---
  "Bienvenue dans Carnet": "Welcome to Carnet",
  "Vos notes sont de simples fichiers Markdown, rangés dans des espaces. Un espace est un dossier de votre Mac, par exemple un pour le travail et un pour le reste.":
    "Your notes are plain Markdown files, kept in spaces. A space is a folder on your Mac, for example one for work and one for everything else.",
  "Créer les espaces par défaut": "Create the default spaces",
  "Choisir un dossier": "Choose a folder",
  "Les espaces par défaut sont pro, perso et autres, rangés dans ~/Carnet.":
    "The default spaces are work, personal and other, kept in ~/Carnet.",
  "Pour découvrir l'application :": "To get to know the app:",
  "ouvrir l'espace d'exemple": "open the example space",
  ", un mode d'emploi fait de notes.": ", a user guide made of notes.",
  "Aucune note ouverte": "No note open",
  "Choisissez une note dans la barre latérale ou commencez-en une nouvelle.":
    "Pick a note in the sidebar or start a new one.",
  "Enregistrement et envoi des notes...": "Saving and sending the notes...",
  "Carnet se ferme juste après. Quittez de nouveau pour ne pas attendre.":
    "Carnet closes right after. Quit again if you would rather not wait.",

  // --- Capture rapide ---
  "Une idée, une tâche, un lien...": "An idea, a task, a link...",
  "Inbox de": "Inbox of",
  "Aucun espace : ouvrez Carnet pour en créer un.": "No space: open Carnet to create one.",
  "Cmd Entrée": "Cmd Enter",

  // --- Barre d'état ---
  "Erreur d'enregistrement": "Save error",
  "Modifications en attente": "Changes pending",
  mot: "word",
  "caractère": "character",
  "rétrolien": "backlink",
  citation: "unlinked mention",
  ", {0} sans lien": ", {0}",
  "Notes qui citent celle-ci (Cmd+Maj+B)": "Notes that mention this one (Cmd+Shift+B)",

  // --- Barre latérale ---
  "Largeur de la barre latérale": "Sidebar width",
  "Glisser pour changer la largeur, double-clic pour la largeur d'origine":
    "Drag to change the width, double-click for the original width",
  "Changer d'espace": "Switch space",
  "Recherche dans toutes les notes (Cmd+Maj+F)": "Search all notes (Cmd+Shift+F)",
  "Note du jour (Cmd+J)": "Today's note (Cmd+J)",
  "Journal du jour": "Today's journal",
  "Journal à une date": "Journal for a date",
  "Journal à une date...": "Journal for a date...",
  "Journal à une date, choisie dans un calendrier": "Journal for a date, picked in a calendar",
  "Journal à une date, choisie dans un calendrier (Cmd+Maj+J)": "Journal for a date, picked in a calendar (Cmd+Shift+J)",
  "Mois précédent": "Previous month",
  "Mois suivant": "Next month",
  "Revenir à aujourd'hui": "Back to today",
  "{0}, note déjà écrite": "{0}, note already written",
  "Un point marque les jours qui ont déjà une note. Les autres sont créés à l'ouverture.": "A dot marks the days that already have a note. The others are created when opened.",
  "Replier la section": "Fold the section",
  "Déplier la section": "Unfold the section",
  "Replier ou déplier la section": "Fold or unfold the section",
  "Replier ou déplier la section du curseur": "Fold or unfold the section under the cursor",
  "Replier toutes les sections": "Fold all sections",
  "Déplier toutes les sections": "Unfold all sections",
  "Toutes les cases non cochées (Cmd+Maj+A)": "All unchecked boxes (Cmd+Shift+A)",
  "Actions ouvertes": "Open actions",
  "À faire aujourd'hui ou en retard": "Due today or overdue",
  "Notes par tag (Cmd+Maj+T)": "Notes by tag (Cmd+Shift+T)",
  Favoris: "Favorites",
  "Replier les favoris": "Collapse favorites",
  "Déplier les favoris": "Expand favorites",
  "Nouvelle note (Cmd+N)": "New note (Cmd+N)",
  "Nouvelle note": "New note",
  "Nouvelle note depuis un modèle": "New note from a template",
  "Nouvelle note depuis un modèle...": "New note from a template...",
  "Nouveau dossier (Cmd+Maj+N)": "New folder (Cmd+Shift+N)",
  "Nouveau dossier": "New folder",
  "Notes de l'espace": "Notes of the space",
  "Cet espace est vide.": "This space is empty.",
  "Créer une note": "Create a note",
  "Voir et installer la nouvelle version": "See and install the new version",
  "Version {0} disponible": "Version {0} available",
  "Modèles": "Templates",
  "Replier les modèles": "Collapse templates",
  "Déplier les modèles": "Expand templates",
  "Nouveau modèle": "New template",
  "Nouveau nom du modèle": "New template name",
  "Ouvrir le modèle": "Open the template",
  "Nouvelle note depuis ce modèle": "New note from this template",
  "Renommer le modèle": "Rename the template",
  "Revenir au modèle fourni": "Revert to the built-in template",
  "Mettre le modèle à la corbeille": "Move the template to the trash",
  "Mettre à la corbeille le modèle {0}": "Move the template {0} to the trash",
  "Nouveau nom": "New name",
  "Retirer des favoris": "Remove from favorites",
  "Ajouter aux favoris": "Add to favorites",
  "Retirer {0} des favoris": "Remove {0} from favorites",
  "Ajouter {0} aux favoris": "Add {0} to favorites",
  "Renommer (F2)": "Rename (F2)",
  "Renommer {0}": "Rename {0}",
  "Mettre à la corbeille": "Move to trash",
  "Mettre {0} à la corbeille": "Move {0} to the trash",

  // --- Menus contextuels ---
  "Garder cet onglet ouvert": "Keep this tab open",
  "Fermer cet onglet": "Close this tab",
  "Fermer les autres onglets": "Close the other tabs",
  "Fermer les onglets à droite": "Close the tabs to the right",
  "Fermer tous les onglets": "Close all tabs",
  "Montrer dans la barre latérale": "Show in the sidebar",
  "Ajouter un espace": "Add a space",
  "Ajouter un espace...": "Add a space...",
  "Dépôt distant...": "Remote repository...",
  "Chiffrement de l'espace...": "Space encryption...",
  "Nom et icône de l'espace...": "Space name and icon...",
  "Retirer cet espace de Carnet": "Remove this space from Carnet",
  "Ranger par ordre alphabétique": "Sort alphabetically",
  "Nouvelle note ici": "New note here",
  "Nouveau dossier ici": "New folder here",
  "Modèle par défaut...": "Default template...",
  "Note vierge": "Blank note",
  "Retirer l'espace": "Remove the space",
  "Retirer l'espace « {0} » de Carnet ? Les fichiers restent dans {1}.":
    "Remove the space “{0}” from Carnet? The files stay in {1}.",
  "Mettre le dossier « {0} » et son contenu à la corbeille ?": "Move the folder “{0}” and its contents to the trash?",
  "Mettre le modèle « {0} » à la corbeille ?": "Move the template “{0}” to the trash?",
  "Mettre la note « {0} » à la corbeille ?": "Move the note “{0}” to the trash?",
  "Sans titre": "Untitled",
  "Carnet est à jour.": "Carnet is up to date.",
  "Carnet n'a pas accès au Calendrier : la note est vierge. L'accès se règle dans Réglages Système, Confidentialité et sécurité, Calendriers.":
    "Carnet has no access to Calendar: the note is blank. Access is set in System Settings, Privacy & Security, Calendars.",
  "Note exportée : {0}": "Note exported: {0}",

  // --- Onglets et fil d'Ariane ---
  "Fermer l'onglet (Cmd+W)": "Close tab (Cmd+W)",
  "Fermer l'onglet": "Close tab",
  "Emplacement de la note": "Note location",
  "Nouveau nom de la note": "New note name",
  "Double-clic ou F2 pour renommer": "Double-click or F2 to rename",
  "Préparer un mail avec les décisions et les actions": "Prepare an email with the decisions and the actions",
  "Cette note est lisible par un lien : le copier, le mettre à jour ou arrêter le partage":
    "This note can be read through a link: copy it, update it or stop sharing",
  "Partager cette note par un lien": "Share this note by link",

  // --- Synchronisation ---
  Synchronisation: "Sync",
  "État pas encore connu.": "Status not known yet.",
  "Synchronisation en cours": "Syncing",
  "Espace verrouillé": "Space locked",
  "Cet espace est chiffré et sa clé manque sur ce Mac. Cliquez pour l'importer.":
    "This space is encrypted and its key is missing on this Mac. Click to import it.",
  "Conflit à résoudre": "Conflict to resolve",
  "Une note a changé ici et dans le dépôt distant. Cliquez pour choisir la version à garder.":
    "A note changed here and in the remote repository. Click to choose the version to keep.",
  "Envoi bloqué : secret détecté": "Push blocked: secret detected",
  "{0}. Cliquez pour voir les notes concernées.": "{0}. Click to see the notes concerned.",
  "secret détecté": "secret detected",
  "secrets détectés": "secrets detected",
  "Erreur de synchronisation": "Sync error",
  "Non synchronisé": "Not synced",
  "Cliquez pour synchroniser cet espace.": "Click to sync this space.",
  "fichier modifié": "file changed",
  "fichiers modifiés": "files changed",
  "commit à envoyer": "commit to push",
  "commits à envoyer": "commits to push",
  "Modifications locales": "Local changes",
  "Enregistré sur ce Mac": "Saved on this Mac",
  "Aucun dépôt distant : les versions sont conservées sur ce Mac uniquement.":
    "No remote repository: versions are kept on this Mac only.",
  "{0}\nContenu chiffré sur le dépôt distant.": "{0}\nContent encrypted on the remote repository.",
  "À jour": "Up to date",
  "Synchroniser maintenant": "Sync now",
  "Clic droit : autres actions.": "Right-click: more actions.",
  "Reprise de la synchronisation...": "Resuming sync...",

  // --- Dépôt distant et nouvel espace ---
  "Dépôt distant de l'espace {0}": "Remote repository of the space {0}",
  "Adresse du dépôt": "Repository address",
  "Token GitHub (facultatif)": "GitHub token (optional)",
  "Token GitHub": "GitHub token",
  "Le token est rangé dans le Trousseau de macOS. Carnet ne l'écrit dans aucun fichier.":
    "The token is kept in the macOS Keychain. Carnet does not write it to any file.",
  "Une adresse SSH utilise vos clés habituelles, par l'agent SSH. Une adresse https:// permet d'utiliser un token GitHub. Laissez le champ vide pour ne garder les versions que sur ce Mac.":
    "An SSH address uses your usual keys, through the SSH agent. An https:// address lets you use a GitHub token. Leave the field empty to keep versions on this Mac only.",
  "Enregistrer et synchroniser": "Save and sync",
  "Dossier de l'espace": "Space folder",
  "Le dossier est créé s'il n'existe pas. Un dossier contenant déjà des notes est repris tel quel.":
    "The folder is created if it does not exist. A folder that already holds notes is used as it is.",
  "Cet espace est rangé dans le dépôt de vos notes": "This space is kept in your notes repository",
  ": il est synchronisé avec les autres espaces et apparaîtra sur vos autres Mac. Aucune adresse à donner.":
    ": it is synced with the other spaces and will appear on your other Macs. No address to give.",
  "Ce dossier est hors du dépôt de vos notes ({0}) : l'espace restera sur ce Mac, sauf si vous lui donnez son propre dépôt distant.":
    "This folder is outside your notes repository ({0}): the space will stay on this Mac, unless you give it its own remote repository.",
  "Dépôt distant (facultatif)": "Remote repository (optional)",
  "Avec une adresse, le dépôt est cloné si le dossier est vide ; sinon le dossier est relié au dépôt et les notes des deux côtés sont réunies. Sans adresse, les versions restent sur ce Mac.":
    "With an address, the repository is cloned if the folder is empty; otherwise the folder is linked to the repository and the notes from both sides are merged. Without an address, versions stay on this Mac.",

  // --- Nom et icône de l'espace ---
  "Nom et icône de l'espace": "Space name and icon",
  "Seul le nom affiché change : le dossier et le dépôt distant restent les mêmes. Les liens écrits avec l'ancien nom sont corrigés dans tous les espaces.":
    "Only the displayed name changes: the folder and the remote repository stay the same. Links written with the old name are fixed in every space.",
  "Icône": "Icon",
  "Icône de l'espace": "Space icon",
  "Initiale du nom": "Initial of the name",
  Maison: "Home",
  Travail: "Work",
  Personne: "Person",
  Livre: "Book",
  Carnet: "Notebook",
  "Étoile": "Star",
  "Idée": "Idea",
  Laboratoire: "Lab",
  Graphique: "Chart",
  Globe: "Globe",
  Code: "Code",
  Terminal: "Terminal",
  "Base de données": "Database",
  Serveur: "Server",
  "Sécurité": "Security",
  Cadenas: "Padlock",

  // --- Chiffrement ---
  "Chiffrement de l'espace {0}": "Encryption of the space {0}",
  "Une fois le chiffrement activé, le contenu de vos notes et de vos images est chiffré avant d'être envoyé sur le dépôt distant. Sur ce Mac, rien ne change : les notes restent des fichiers Markdown lisibles.":
    "Once encryption is on, the content of your notes and images is encrypted before being sent to the remote repository. On this Mac, nothing changes: notes remain readable Markdown files.",
  "Les noms des fichiers et des dossiers restent visibles sur le dépôt distant.":
    "File and folder names remain visible on the remote repository.",
  "La clé est créée sur ce Mac et rangée dans le Trousseau. Pensez à la sauvegarder.":
    "The key is created on this Mac and kept in the Keychain. Remember to back it up.",
  "Le chiffrement ne se désactive pas depuis Carnet.": "Encryption cannot be turned off from Carnet.",
  "Des notes de cet espace ont déjà été envoyées en clair. Leurs anciennes versions resteront lisibles dans l'historique du dépôt distant : seules les versions à venir seront chiffrées. Pour un historique entièrement chiffré, repartez d'un dépôt distant vide.":
    "Notes of this space have already been sent unencrypted. Their earlier versions will remain readable in the history of the remote repository: only future versions will be encrypted. For a fully encrypted history, start again from an empty remote repository.",
  "J'ai compris que les versions déjà envoyées restent lisibles":
    "I understand that the versions already sent remain readable",
  "Chiffrement activé. Sauvegardez la clé maintenant : sans elle, la copie de vos notes sur le dépôt distant est illisible, et aucun autre Mac ne pourra ouvrir cet espace.":
    "Encryption is on. Back up the key now: without it, the copy of your notes on the remote repository cannot be read, and no other Mac will be able to open this space.",
  "Cet espace est chiffré : son contenu est illisible sur le dépôt distant. La clé est dans le Trousseau de ce Mac.":
    "This space is encrypted: its content cannot be read on the remote repository. The key is in the Keychain of this Mac.",
  "Clé publique (visible sur le dépôt distant)": "Public key (visible on the remote repository)",
  "Clé secrète (à ne montrer à personne)": "Secret key (show it to no one)",
  "Afficher la clé": "Show the key",
  "Masquer la clé": "Hide the key",
  "Copier la clé": "Copy the key",
  "Enregistrer dans un fichier...": "Save to a file...",
  "Pour ouvrir cet espace sur un autre Mac, ajoutez-le dans Carnet à partir de son dépôt distant, puis donnez cette clé quand Carnet la demande.":
    "To open this space on another Mac, add it in Carnet from its remote repository, then give this key when Carnet asks for it.",
  "Cet espace est chiffré et sa clé n'est pas dans le Trousseau de ce Mac. Tant qu'elle manque, les notes sont illisibles et rien n'est synchronisé.":
    "This space is encrypted and its key is not in the Keychain of this Mac. As long as it is missing, the notes cannot be read and nothing is synced.",
  "Clé de l'espace": "Space key",
  "Lire un fichier de clé...": "Read a key file...",
  "Activer le chiffrement": "Turn on encryption",
  "Clé copiée. Collez-la dans votre gestionnaire de mots de passe, puis videz le presse-papiers.":
    "Key copied. Paste it into your password manager, then clear the clipboard.",
  "Enregistrer la clé de chiffrement": "Save the encryption key",
  "Clé enregistrée. Rangez ce fichier hors de ce Mac, il n'est pas protégé par un mot de passe.":
    "Key saved. Keep this file away from this Mac, it is not protected by a password.",
  "Espace déverrouillé : les notes sont de nouveau lisibles sur ce Mac.":
    "Space unlocked: the notes can be read again on this Mac.",
  "Choisir le fichier de la clé": "Choose the key file",

  // --- Compte rendu ---
  "Compte rendu par mail": "Email summary",
  "Le brouillon reprend les sections « Décisions » et « Actions » de la note. Rien n'est envoyé : la messagerie s'ouvre sur un brouillon, à vous d'ajouter les destinataires.":
    "The draft takes the “Decisions” and “Actions” sections of the note. Nothing is sent: your mail app opens on a draft, and you add the recipients.",
  "Ouvrir dans la messagerie": "Open in the mail app",
  "Brouillon copié dans le presse-papiers.": "Draft copied to the clipboard.",
  "La copie a échoué.": "The copy failed.",
  "La messagerie n'a pas pu être ouverte : {0}": "The mail app could not be opened: {0}",
  "Compte rendu : {0}": "Summary: {0}",
  "Compte rendu : {0} ({1})": "Summary: {0} ({1})",
  "Bonjour,": "Hello,",
  "Voici le compte rendu de la réunion « {0} » du {1}.": "Here is the summary of the meeting “{0}” of {1}.",
  "Voici le compte rendu de la réunion « {0} ».": "Here is the summary of the meeting “{0}”.",
  "Décisions :": "Decisions:",
  "Décisions : aucune.": "Decisions: none.",
  "Actions :": "Actions:",
  "Actions : aucune.": "Actions: none.",
  "Bonne journée": "Have a good day",
  "échéance : {0}": "due: {0}",
  fait: "done",

  // --- Conflits ---
  "Conflit de synchronisation": "Sync conflict",
  "Aucun conflit en attente.": "No pending conflicts.",
  "{0} sur {1}": "{0} of {1}",
  "(espace {0}) a été modifié sur ce Mac et dans le dépôt distant. Rien n'est écrasé tant que vous n'avez pas choisi.":
    "(space {0}) was changed on this Mac and in the remote repository. Nothing is overwritten until you have chosen.",
  "Sur ce Mac": "On this Mac",
  "Dans le dépôt distant": "In the remote repository",
  "Fichier supprimé de ce côté.": "File deleted on this side.",
  "Fichier non textuel : son contenu ne peut pas être affiché.": "Not a text file: its content cannot be shown.",
  "Garder cette version": "Keep this version",
  "L'espace revient à son état d'avant la synchronisation. Le conflit se représentera à la prochaine.":
    "The space goes back to its state before the sync. The conflict will come up again at the next one.",
  "Annuler la synchronisation": "Cancel the sync",
  "La version du dépôt distant garde le nom de la note ; celle de ce Mac est conservée dans une copie à côté.":
    "The version from the remote repository keeps the name of the note; the one from this Mac is kept in a copy next to it.",
  "Garder les deux": "Keep both",

  // --- Historique ---
  "Historique de la note": "Note history",
  "Historique de {0}": "History of {0}",
  "Cette note n'a pas encore de version enregistrée. Une version est créée à chaque synchronisation de l'espace.":
    "This note has no saved version yet. A version is created at each sync of the space.",
  "Version actuelle": "Current version",
  "Version du {0}": "Version of {0}",
  "Version du {0} restaurée.": "Version of {0} restored.",
  "{0} à {1}": "{0} at {1}",
  "Cette version est identique à la note actuelle.": "This version is identical to the current note.",
  "{0} lignes diffèrent.": "{0} lines differ.",
  "{0} ligne diffère.": "{0} line differs.",
  "Le texte actuel est d'abord enregistré dans l'historique, puis remplacé par cette version.":
    "The current text is first saved in the history, then replaced by this version.",
  "Restaurer cette version": "Restore this version",

  // --- Nouvelle version ---
  "Nouvelle version de Carnet": "New version of Carnet",
  "La version {0} est installée. Elle sera utilisée au prochain lancement.":
    "Version {0} is installed. It will be used at the next launch.",
  "La version {0} est disponible. Vous utilisez la version {1}.":
    "Version {0} is available. You are using version {1}.",
  "Carnet la télécharge depuis GitHub, vérifie le fichier reçu, puis remplace l'application. Vos notes et vos réglages ne sont pas touchés. Le système peut redemander certaines autorisations après l'installation.":
    "Carnet downloads it from GitHub, checks the file received, then replaces the app. Your notes and settings are untouched. The system may ask again for some permissions after the installation.",
  "Cette version ne s'installe pas depuis Carnet sur ce système : téléchargez-la depuis sa page.":
    "This version cannot be installed from Carnet on this system: download it from its page.",
  "Téléchargement et vérification en cours...": "Downloading and checking...",
  "Voir les nouveautés": "See what's new",
  "Ouvrir la page de téléchargement": "Open the download page",
  "Relancer Carnet": "Restart Carnet",
  "Relancer enregistre d'abord les notes et envoie ce qui attend, comme à la fermeture.":
    "Restarting first saves the notes and sends what is pending, as on closing.",
  "Chercher une nouvelle version": "Check for a new version",

  // --- Partage par un lien ---
  "Partager « {0} » par un lien": "Share “{0}” by link",
  "Notes partagées par un lien": "Notes shared by link",
  "Partager la note par un lien": "Share the note by link",
  "Carnet publie la note dans un gist secret de votre compte GitHub et vous donne son adresse. Il lui faut pour cela un token GitHub limité au droit « gist », rangé dans le Trousseau de ce Mac.":
    "Carnet publishes the note in a secret gist of your GitHub account and gives you its address. For this it needs a GitHub token limited to the “gist” scope, kept in the Keychain of this Mac.",
  "Carnet publie une copie de cette note dans un gist secret de votre compte GitHub et vous donne son adresse.":
    "Carnet publishes a copy of this note in a secret gist of your GitHub account and gives you its address.",
  "Créer un token sur GitHub": "Create a token on GitHub",
  "Token classique : cochez seulement « gist ».": "Classic token: tick “gist” only.",
  "Token à droits fins : autorisez « Gists » en lecture et écriture.":
    "Fine-grained token: allow “Gists” for reading and writing.",
  "Enregistrer le token": "Save the token",
  "Retirer le token": "Remove the token",
  "Token enregistré dans le Trousseau (compte {0}).": "Token saved in the Keychain (account {0}).",
  "Token enregistré dans le Trousseau.": "Token saved in the Keychain.",
  "Token retiré du Trousseau. Les liens déjà créés restent en ligne.":
    "Token removed from the Keychain. The links already created stay online.",
  "Toute personne qui a le lien peut lire la note, sans compte GitHub.":
    "Anyone with the link can read the note, without a GitHub account.",
  "La copie est en clair sur GitHub, hors du chiffrement de l'espace.":
    "The copy is unencrypted on GitHub, outside the encryption of the space.",
  "Les images de la note partent avec elle, en clair aussi. Les liens vers d'autres notes deviennent du texte.":
    "The images of the note go with it, unencrypted too. Links to other notes become plain text.",
  "Le lien suit la note : vos modifications y arrivent à chaque synchronisation, jusqu'à l'arrêt du partage.":
    "The link follows the note: your changes reach it at each sync, until sharing is stopped.",
  "Créer le lien": "Create the link",
  "Lien de partage": "Share link",
  "Cette note est partagée. Dernière publication : {0}.": "This note is shared. Last published: {0}.",
  "Copier le lien": "Copy the link",
  "Arrêter le partage": "Stop sharing",
  "Le lien suit la note : il est mis à jour à chaque synchronisation de l'espace, ou tout de suite avec « Mettre à jour ». Les versions publiées avant restent consultables dans l'historique du gist, jusqu'à l'arrêt du partage.":
    "The link follows the note: it is updated at each sync of the space, or right away with “Update”. The versions published before remain viewable in the history of the gist, until sharing is stopped.",
  "Autres notes partagées de cet espace": "Other shared notes of this space",
  "Notes partagées de cet espace": "Shared notes of this space",
  "Aucune note de cet espace n'est partagée. Ouvrez une note pour la partager.":
    "No note of this space is shared. Open a note to share it.",
  "(note supprimée, lien toujours en ligne)": "(note deleted, link still online)",
  "la note a été fermée : rouvrez-la pour la partager": "the note was closed: reopen it to share it",
  "L'ancien lien n'existait plus sur GitHub : un nouveau lien le remplace.":
    "The old link no longer existed on GitHub: a new link replaces it.",
  "Lien créé.": "Link created.",
  "Lien mis à jour : il affiche la note telle qu'elle est maintenant.": "Link updated: it shows the note as it is now.",
  "Il est copié dans le presse-papiers.": "It is copied to the clipboard.",
  "Son image est jointe.": "Its image is attached.",
  "Ses {0} images sont jointes.": "Its {0} images are attached.",
  "Une image n'a pas pu être jointe (introuvable, trop lourde ou d'un format non pris en charge).":
    "One image could not be attached (not found, too large or in an unsupported format).",
  "{0} images n'ont pas pu être jointes (introuvables, trop lourdes ou d'un format non pris en charge).":
    "{0} images could not be attached (not found, too large or in an unsupported format).",
  "Partage arrêté : le lien ne fonctionne plus.": "Sharing stopped: the link no longer works.",
  "le presse-papiers est inaccessible : sélectionnez le lien pour le copier":
    "the clipboard cannot be reached: select the link to copy it",
  "Lien copié.": "Link copied.",
  "image non partagée : {0}": "image not shared: {0}",
  "Le lien de « {0} » n'existe plus sur GitHub : recréez-le ou arrêtez le partage depuis le bouton « Partagée ».":
    "The link of “{0}” no longer exists on GitHub: create it again or stop sharing from the “Shared” button.",
  "Le lien de « {0} » n'a pas été mis à jour : {1}": "The link of “{0}” was not updated: {1}",
  "Cette note était partagée : son lien est supprimé.": "This note was shared: its link is deleted.",
  "{0} notes supprimées étaient partagées : leurs liens sont supprimés.":
    "{0} deleted notes were shared: their links are deleted.",
  "Arrêtez-le depuis Fichier, Partager par un lien ({0}).": "Stop it from File, Share by link ({0}).",
  "Arrêtez-les depuis Fichier, Partager par un lien ({0}).": "Stop them from File, Share by link ({0}).",
  "Cette note était partagée et son lien est toujours en ligne. {0}":
    "This note was shared and its link is still online. {0}",
  "Le lien d'une note supprimée est toujours en ligne. {0}": "The link of a deleted note is still online. {0}",
  "Les liens de {0} notes supprimées sont toujours en ligne. {1}":
    "The links of {0} deleted notes are still online. {1}",

  // --- Raccourcis clavier ---
  "Raccourcis clavier": "Keyboard shortcuts",
  "Aller et venir": "Getting around",
  "Palette : ouvrir une note, lancer une commande": "Palette: open a note, run a command",
  "Plan de la note : aller à un titre": "Note outline: go to a heading",
  "Rechercher dans toutes les notes": "Search all notes",
  "Rechercher dans la note, Cmd+G pour la suite": "Find in the note, Cmd+G for the next match",
  "Note précédente / suivante": "Previous / next note",
  "Onglet suivant, avec Maj le précédent": "Next tab, with Shift the previous one",
  "Aller à un onglet, Cmd+9 au dernier": "Go to a tab, Cmd+9 to the last one",
  "Afficher ou masquer la barre latérale": "Show or hide the sidebar",
  "Écrire": "Writing",
  Gras: "Bold",
  Italique: "Italic",
  "Barré": "Strikethrough",
  "Cocher, décocher ou créer une case": "Check, uncheck or create a box",
  "Insérer un tableau": "Insert a table",
  "Lien vers une note, avec suggestions": "Link to a note, with suggestions",
  "Tag, avec suggestions": "Tag, with suggestions",
  "Note de réunion": "Meeting note",
  "Aucun raccourci": "No shortcut",
  "Note de réunion, depuis n'importe quelle application": "Meeting note, from any app",
  "Renommer la note ouverte ou l'élément sélectionné": "Rename the open note or the selected item",
  "Enregistrer tout de suite": "Save right away",
  "Vues et espace": "Views and space",
  "Rétroliens": "Backlinks",
  "Agrandir, réduire, taille normale": "Zoom in, zoom out, normal size",

  // --- Réglages ---
  "Synchronisation automatique après": "Automatic sync after",
  "minutes sans modification": "minutes without a change",
  "Raccourci de la note de réunion": "Meeting note shortcut",
  "Tapez le raccourci": "Type the shortcut",
  "Il fonctionne même quand Carnet est en arrière-plan, et passe alors avant celui des autres applications.":
    "It works even when Carnet is in the background, and then takes precedence over that of other apps.",
  "Espace des notes de réunion": "Space for meeting notes",
  "Automatique (espace pro, sinon l'espace affiché)": "Automatic (the work space, otherwise the displayed space)",
  "Lancer Carnet à l'ouverture de session": "Launch Carnet at login",
  "Carnet démarre alors sans fenêtre et reste dans la barre de menus : la capture rapide est toujours disponible. Fermer la fenêtre ne quitte plus Carnet, Cmd+Q le quitte.":
    "Carnet then starts without a window and stays in the menu bar: quick capture is always available. Closing the window no longer quits Carnet, Cmd+Q quits it.",
  "Rappeler le matin les actions du jour et en retard": "Remind me in the morning of actions due today and overdue",
  "Une notification de macOS, une fois par jour à partir de 8 heures, si Carnet est lancé.":
    "A macOS notification, once a day from 8 a.m., if Carnet is running.",
  "Chercher les nouvelles versions au lancement": "Check for new versions at launch",
  "Carnet interroge alors GitHub, sans rien envoyer d'autre que la demande, et propose l'installation. Rien ne s'installe sans votre accord. Le menu Aide permet aussi de chercher à la demande.":
    "Carnet then asks GitHub, sending nothing but the request, and offers the installation. Nothing is installed without your consent. The Help menu also lets you check on demand.",
  "Le délai va de 1 à 240 minutes.": "The delay goes from 1 to 240 minutes.",
  Langue: "Language",
  "La langue change au prochain lancement de Carnet.": "The language changes the next time Carnet starts.",

  // --- Note de réunion ---
  "Plusieurs réunions sont en cours ou commencent dans l'heure. Laquelle voulez-vous noter ?":
    "Several meetings are in progress or start within the hour. Which one do you want to take notes for?",
  "En cours depuis {0}": "In progress since {0}",
  "À {0}": "At {0}",
  ", {0} participants": ", {0} participants",
  ", 1 participant": ", 1 participant",

  // --- Secrets ---
  "Les notes de l'espace {0} ne sont ni enregistrées dans l'historique ni envoyées tant que ces secrets sont présents. Retirez-les des notes, ou ignorez ceux qui n'en sont pas.":
    "The notes of the space {0} are neither saved in the history nor sent as long as these secrets are present. Remove them from the notes, or ignore those that are not secrets.",
  "ligne {0}": "line {0}",
  "Ouvrir la note": "Open the note",
  "Ce secret ne bloquera plus l'envoi. Seule son empreinte est consignée, jamais sa valeur.":
    "This secret will no longer block the push. Only its fingerprint is recorded, never its value.",
  "Ignorer ce secret": "Ignore this secret",
  "Plus aucun secret signalé.": "No more secrets reported.",
  "Secret détecté ({0}). La synchronisation sera bloquée tant qu'il est là.":
    "Secret detected ({0}). Sync will be blocked as long as it is there.",

  // --- Tableau ---
  Colonnes: "Columns",
  Lignes: "Rows",
  "La ligne d'en-tête s'ajoute aux lignes demandées.": "The header row is added to the rows requested.",
  "Glisser pour changer la largeur, double-clic pour la largeur naturelle":
    "Drag to change the width, double-click for the natural width",
  "Trier selon cette colonne": "Sort by this column",
  "Insérer une ligne au-dessus": "Insert a row above",
  "Insérer une ligne en dessous": "Insert a row below",
  "Insérer une colonne à gauche": "Insert a column to the left",
  "Insérer une colonne à droite": "Insert a column to the right",
  "Déplacer la ligne vers le haut": "Move the row up",
  "Déplacer la ligne vers le bas": "Move the row down",
  "Déplacer la colonne vers la gauche": "Move the column to the left",
  "Déplacer la colonne vers la droite": "Move the column to the right",
  "Aligner à gauche": "Align left",
  Centrer: "Center",
  "Aligner à droite": "Align right",
  "Supprimer la ligne": "Delete the row",
  "Supprimer la colonne": "Delete the column",
  "Supprimer le tableau": "Delete the table",

  // --- Éditeur ---
  "Remplacer par": "Replace with",
  Suivant: "Next",
  "Précédent": "Previous",
  "Tout sélectionner": "Select all",
  "Respecter la casse": "Match case",
  "Mot entier": "Whole word",
  "Expression régulière": "Regular expression",
  Remplacer: "Replace",
  "Tout remplacer": "Replace all",
  "résultat courant": "current match",
  "$ remplacements faits": "replaced $ matches",
  "remplacement fait ligne $": "replaced match on line $",
  "Aller à la ligne": "Go to line",
  Aller: "Go",
  "« {0} » ne peut pas être joint : seuls les fichiers le sont, pas les dossiers.":
    "“{0}” cannot be attached: only files can be, not folders.",
  "Tâche terminée": "Task done",
  "Tâche à faire": "Task to do",
  "Copier le bloc de code": "Copy the code block",
  "Image introuvable : {0}": "Image not found: {0}",
  "format d'image non pris en charge": "unsupported image format",
  "Erreur de syntaxe à la ligne {0}": "Syntax error on line {0}",
  "Erreur de syntaxe": "Syntax error",
  "Diagramme invalide": "Invalid diagram",
  "Diagramme vide": "Empty diagram",
  "conversion du diagramme en image impossible": "the diagram could not be converted to an image",
  "diagramme sans dimensions exploitables": "diagram without usable dimensions",
  "Exporter le diagramme en SVG": "Export the diagram as SVG",
  "Exporter le diagramme en PNG": "Export the diagram as PNG",

  // --- Palette ---
  "Palette de commandes": "Command palette",
  "Rechercher dans les notes": "Search the notes",
  "Capture rapide": "Quick capture",
  "Déplacer la note vers...": "Move the note to...",
  "Masquer les rétroliens": "Hide the backlinks",
  "Afficher les rétroliens": "Show the backlinks",
  "Note précédente": "Previous note",
  "Note suivante": "Next note",
  "Plan de la note": "Note outline",
  "Rechercher dans la note": "Find in the note",
  "Renommer la note": "Rename the note",
  "Retirer la note des favoris": "Remove the note from favorites",
  "Ajouter la note aux favoris": "Add the note to favorites",
  "Exporter la note en HTML": "Export the note as HTML",
  "Exporter la note en PDF": "Export the note as PDF",
  "Exporter la note en Markdown": "Export the note as Markdown",
  "Modifier un modèle...": "Edit a template...",
  "Modèle par défaut de l'espace...": "Default template of the space...",
  "Ouvrir l'espace d'exemple": "Open the example space",
  "Changer d'espace : {0}": "Switch space: {0}",
  personnel: "personal",
  "fourni, modifié": "built-in, modified",
  fourni: "built-in",
  "Racine de l'espace": "Root of the space",
  "Aucun modèle": "No template",
  "choix actuel": "current choice",
  "Créer le modèle « {0} »": "Create the template “{0}”",
  "Créer la note « {0} »": "Create the note “{0}”",
  "Déplacer « {0} » vers...": "Move “{0}” to...",
  "Aller à un titre de la note...": "Go to a heading of the note...",
  "Nouvelle note depuis le modèle...": "New note from the template...",
  "Modèle à modifier, ou nom d'un nouveau modèle...": "Template to edit, or name of a new template...",
  "Modèle des nouvelles notes de l'espace...": "Template for the new notes of the space...",
  "Modèle des nouvelles notes de « {0} »...": "Template for the new notes of “{0}”...",
  "Ouvrir une note, lancer une commande, créer une note...": "Open a note, run a command, create a note...",
  "Aucun résultat.": "No results.",

  // --- Recherche ---
  "Tous les espaces": "All spaces",
  "Tous les mots tapés doivent être dans la note. Les accents et les majuscules ne comptent pas ; des guillemets cherchent une expression exacte.":
    "Every word typed must be in the note. Accents and capitals do not matter; quotation marks search for an exact phrase.",
  "Aucune note ne contient ces mots.": "No note contains these words.",
  "{0} lignes": "{0} lines",
  "Ouvrir la note à cette ligne": "Open the note at this line",

  // --- Rétroliens ---
  "Masquer les rétroliens (Cmd+Maj+B)": "Hide the backlinks (Cmd+Shift+B)",
  "Aucune autre note ne cite celle-ci. Un lien s'écrit": "No other note mentions this one. A link is written",
  "Citations sans lien": "Unlinked mentions",
  "Transformer cette citation en lien vers la note ouverte": "Turn this mention into a link to the open note",

  // --- Actions et tags ---
  "Tout le monde": "Everyone",
  "Échéance": "Due date",
  "Toutes les échéances": "All due dates",
  "En retard": "Overdue",
  "Aujourd'hui": "Today",
  "Aujourd'hui et en retard": "Today and overdue",
  "Dans les 7 jours": "Within 7 days",
  "Sans échéance": "No due date",
  "Relire les notes": "Read the notes again",
  "Aucune action ouverte.": "No open actions.",
  "Aucune action ne correspond à ces filtres.": "No action matches these filters.",
  "Une action s'écrit": "An action is written",
  "dans une note.": "in a note.",
  "Aucun tag pour le moment.": "No tags yet.",
  "Un tag s'écrit": "A tag is written",
  "dans le texte, ou": "in the text, or",
  "dans l'en-tête de la note.": "in the header of the note.",
};
