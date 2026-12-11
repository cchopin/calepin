// Messages venus de Rust : modèle français à trous (`{0}`, `{1}`...), puis traduction.
// Les modèles les plus précis viennent d'abord : le premier qui reconnaît le message l'emporte.

export const ERREURS_EN: [string, string][] = [
  // --- Valeurs insérées dans d'autres messages ---
  ["Trousseau", "Keychain"],
  ["Gestionnaire d'identification", "Credential Manager"],
  ["ce Mac", "this Mac"],
  ["ce PC", "this PC"],

  // --- Fichiers et noms ---
  ["accès au fichier impossible : {0}", "the file cannot be accessed: {0}"],
  ["configuration illisible : {0}", "unreadable configuration: {0}"],
  ["chemin hors de l'espace : {0}", "path outside the space: {0}"],
  ["chemin de note invalide", "invalid note path"],
  ["chemin invalide", "invalid path"],
  ["le nom est vide", "the name is empty"],
  ["le nom est trop long", "the name is too long"],
  ["le nom ne peut pas commencer par un point", "the name cannot start with a dot"],
  ["le nom ne peut pas finir par un point", "the name cannot end with a dot"],
  ["le nom ne peut pas contenir « / » ni « : »", "the name cannot contain “/” or “:”"],
  ['le nom ne peut pas contenir \\ < > " | ? ni *', 'the name cannot contain \\ < > " | ? or *'],
  ["ce nom est réservé par Windows", "this name is reserved by Windows"],
  ["cette note n'est pas un texte lisible : son encodage n'est pas UTF-8", "this note is not readable text: its encoding is not UTF-8"],
  ["dossier introuvable : {0}", "folder not found: {0}"],
  ["dossier introuvable", "folder not found"],
  ["fichier introuvable : {0}", "file not found: {0}"],
  ["élément introuvable : {0}", "item not found: {0}"],
  ["élément introuvable", "item not found"],
  ["un élément porte déjà ce nom à cet endroit", "an item already has this name in this place"],
  ["impossible de déplacer un dossier dans lui-même", "a folder cannot be moved into itself"],
  ["ces deux éléments ne se rangent pas l'un à côté de l'autre", "these two items cannot be placed next to each other"],
  ["mise à la corbeille impossible : {0}", "could not move to the trash: {0}"],
  ["ouverture impossible : {0}", "could not open: {0}"],
  ["emplacement inutilisable : {0}", "unusable location: {0}"],
  ["dossier de destination invalide", "invalid destination folder"],
  ["dossier personnel introuvable", "home folder not found"],
  ["dossier temporaire inutilisable", "unusable temporary folder"],
  ["programme introuvable : {0}", "program not found: {0}"],
  ["fichier manquant", "missing file"],
  ["rien à ajouter", "nothing to add"],
  ["valeur inattendue dans la requête", "unexpected value in the request"],

  // --- Images et pièces jointes ---
  ["image sans extension", "image without an extension"],
  ["format d'image non pris en charge : {0}", "unsupported image format: {0}"],
  ["image vide ou trop volumineuse", "empty or oversized image"],
  ["image trop volumineuse pour être incluse", "image too large to be included"],
  ["pièce jointe trop volumineuse (50 Mo au plus)", "attachment too large (50 MB at most)"],
  ["image attendue en données brutes", "image expected as raw data"],
  ["fichier attendu en données brutes", "file expected as raw data"],
  ["contenu attendu en données brutes", "content expected as raw data"],

  // --- Espaces ---
  ["espace inconnu : {0}", "unknown space: {0}"],
  ["le nom de l'espace est vide", "the name of the space is empty"],
  ["le chemin de l'espace doit être absolu", "the path of the space must be absolute"],
  ["ce chemin désigne un fichier, pas un dossier", "this path is a file, not a folder"],
  ["ce dossier est déjà un espace", "this folder is already a space"],
  ["un espace porte déjà ce nom", "a space already has this name"],
  ["un autre espace porte déjà ce nom", "another space already has this name"],
  ["le nom d'un espace ne peut contenir ni « : » ni « / »", "the name of a space cannot contain “:” or “/”"],
  ["cette icône n'existe pas", "this icon does not exist"],
  [
    "les réglages de l'espace sont illisibles : corrigez ou supprimez le fichier .carnet/reglages.json",
    "the settings of the space cannot be read: fix or delete the file .carnet/reglages.json",
  ],

  // --- Réglages ---
  ["langue inconnue", "unknown language"],
  ["le délai d'inactivité va de 1 à 240 minutes", "the inactivity delay goes from 1 to 240 minutes"],
  ["raccourci refusé ({0}) : {1}", "shortcut refused ({0}): {1}"],
  ["registre inaccessible : {0}", "the registry cannot be reached: {0}"],
  ["inscription au registre refusée : {0}", "the registry entry was refused: {0}"],

  // --- Modèles, journal, réunions ---
  ["modèle introuvable : {0}", "template not found: {0}"],
  ["un modèle fourni ne se renomme pas", "a built-in template cannot be renamed"],
  ["le nom du modèle est vide", "the name of the template is empty"],
  ["un modèle porte déjà ce nom", "a template already has this name"],
  ["note du jour non créée : {0}", "today's note was not created: {0}"],
  ["date de journal invalide : {0}", "invalid journal date: {0}"],
  ["note de réunion non créée : {0}", "the meeting note was not created: {0}"],
  ["la demande d'accès au Calendrier est restée sans réponse", "the request for access to Calendar got no answer"],
  ["cette ligne a changé depuis, le lien n'a pas été créé", "this line has changed since, the link was not created"],

  // --- Git et synchronisation ---
  ["git introuvable : {0}", "git not found: {0}"],
  ["impossible de lancer git : {0}", "could not run git: {0}"],
  ["git a échoué sans message", "git failed without a message"],
  [
    "adresse de dépôt non reconnue : attendu https://..., ssh://... ou git@serveur:chemin",
    "repository address not recognized: expected https://..., ssh://... or git@server:path",
  ],
  [
    "ce dossier fait partie du dépôt Git d'un autre projet : Carnet ne le synchronise pas",
    "this folder is part of the Git repository of another project: Carnet does not sync it",
  ],
  ["un token ne sert que pour une adresse https://", "a token is only used with an https:// address"],
  ["token invalide", "invalid token"],
  ["le {0} n'a pas conservé le token", "the {0} did not keep the token"],
  ["le token n'a pas pu être enregistré dans le {0}", "the token could not be saved in the {0}"],
  ["réglez d'abord le conflit de synchronisation en cours", "first settle the sync conflict in progress"],
  ["ce fichier n'est pas en conflit : {0}", "this file is not in conflict: {0}"],
  ["la reprise de la synchronisation n'aboutit pas", "the sync could not be resumed"],
  ["version inconnue", "unknown version"],
  ["cette version de la note est introuvable", "this version of the note cannot be found"],
  ["cette version n'est pas du texte lisible", "this version is not readable text"],
  [
    "accès refusé par le serveur : la clé SSH n'est pas acceptée ou l'agent SSH est vide",
    "access refused by the server: the SSH key is not accepted or the SSH agent is empty",
  ],
  ["serveur du dépôt injoignable (réseau ou nom d'hôte)", "the repository server cannot be reached (network or host name)"],
  ["authentification requise : ajoutez un token GitHub pour ce dépôt", "authentication required: add a GitHub token for this repository"],
  [
    "authentification refusée : le token GitHub est absent, expiré ou sans droit sur ce dépôt",
    "authentication refused: the GitHub token is missing, expired or has no rights on this repository",
  ],
  ["dépôt distant introuvable, ou accès refusé", "remote repository not found, or access refused"],
  ["le serveur du dépôt ne répond pas", "the repository server does not answer"],
  [
    "clé d'hôte SSH inconnue : connectez-vous une fois au serveur depuis un terminal",
    "unknown SSH host key: connect to the server once from a terminal",
  ],
  [
    "le dépôt distant a changé pendant l'envoi : relancez la synchronisation",
    "the remote repository changed during the push: run the sync again",
  ],
  [
    "un verrou Git est resté dans l'espace : une autre opération Git est en cours ou s'est interrompue. Si rien d'autre ne tourne, supprimez le fichier .git/index.lock de l'espace",
    "a Git lock was left in the space: another Git operation is running or was interrupted. If nothing else is running, delete the file .git/index.lock of the space",
  ],
  ["le disque est plein : rien n'a été enregistré dans l'historique", "the disk is full: nothing was saved in the history"],
  ["GitHub refuse un fichier de plus de 100 Mo : retirez-le de l'espace", "GitHub refuses a file larger than 100 MB: remove it from the space"],
  [
    "la branche du dépôt distant est protégée : l'envoi direct est refusé",
    "the branch of the remote repository is protected: direct push is refused",
  ],
  [
    "envoi refusé : le token GitHub n'a pas le droit d'écrire dans ce dépôt",
    "push refused: the GitHub token is not allowed to write to this repository",
  ],
  [
    "certificat du serveur refusé : vérifiez le réseau (proxy d'entreprise ?)",
    "server certificate refused: check the network (corporate proxy?)",
  ],
  ["le dépôt distant et l'espace n'ont pas d'historique commun", "the remote repository and the space have no common history"],

  // --- Chiffrement ---
  [
    "clé de chiffrement invalide : elle commence par AGE-SECRET-KEY-PQ-1",
    "invalid encryption key: it starts with AGE-SECRET-KEY-PQ-1",
  ],
  ["clé publique de chiffrement invalide", "invalid public encryption key"],
  ["clé de chiffrement au format inattendu", "encryption key in an unexpected format"],
  ["chiffrement impossible : {0}", "could not encrypt: {0}"],
  ["déchiffrement impossible : {0}", "could not decrypt: {0}"],
  ["cette clé secrète ne correspond pas à la clé publique", "this secret key does not match the public key"],
  ["cette clé n'est pas celle de cet espace", "this key is not the key of this space"],
  ["la clé n'a pas pu être enregistrée dans le {0}", "the key could not be saved in the {0}"],
  ["espace sans réglage de chiffrement (.carnet/chiffrement.json)", "space without an encryption setting (.carnet/chiffrement.json)"],
  [
    "la clé de chiffrement de cet espace n'est pas dans le {0} : importez-la dans Carnet",
    "the encryption key of this space is not in the {0}: import it into Carnet",
  ],
  ["la clé de cet espace n'est pas dans le {0} de {1}", "the key of this space is not in the {0} of {1}"],
  ["cet espace n'est pas chiffré", "this space is not encrypted"],
  ["cet espace est déjà chiffré", "this space is already encrypted"],
  ["ce fichier est trop gros pour être une clé", "this file is too big to be a key"],
  ["ce fichier ne contient pas de clé", "this file contains no key"],
  ["aucune clé fournie", "no key given"],
  ["aucune clé trouvée : elle commence par AGE-SECRET-KEY-", "no key found: it starts with AGE-SECRET-KEY-"],
  [
    "vérification du chiffrement impossible : réponse de git inattendue",
    "could not check the encryption: unexpected answer from git",
  ],
  ["le filtre de chiffrement ne s'applique pas : rien n'est envoyé", "the encryption filter does not apply: nothing is sent"],
  ["espace chiffré : sa clé manque sur {0}, rien n'est envoyé", "encrypted space: its key is missing on {0}, nothing is sent"],
  ["envoi refusé : {0} fichier(s) ne sont pas chiffrés ({1})", "push refused: {0} file(s) are not encrypted ({1})"],
  [
    "le chiffrement ne s'applique pas à {0} fichier(s) ({1}) : rien n'a été changé",
    "encryption does not apply to {0} file(s) ({1}): nothing was changed",
  ],
  ["dialogue de filtre Git inattendu", "unexpected Git filter dialogue"],
  ["commande de filtre inconnue : {0}", "unknown filter command: {0}"],
  ["mode de filtre inconnu : {0}", "unknown filter mode: {0}"],
  ["fusion : arguments inattendus", "merge: unexpected arguments"],
  ["en-tête manquant : {0}", "missing header: {0}"],
  ["en-tête invalide : {0}", "invalid header: {0}"],
  ["empreinte invalide", "invalid fingerprint"],
  [
    "usage : carnet deverrouiller <dossier de l'espace>, la clé sur l'entrée standard",
    "usage: carnet deverrouiller <space folder>, the key on standard input",
  ],

  // --- Coffre de secrets du système ---
  ["Trousseau inaccessible : {0}", "the Keychain cannot be reached: {0}"],
  ["lecture du Trousseau refusée : {0}", "reading the Keychain was refused: {0}"],
  ["Gestionnaire d'identification inaccessible : {0}", "Credential Manager cannot be reached: {0}"],
  ["lecture du Gestionnaire d'identification refusée : {0}", "reading Credential Manager was refused: {0}"],
  ["écriture dans le Gestionnaire d'identification refusée : {0}", "writing to Credential Manager was refused: {0}"],
  ["aucun coffre de secrets n'est pris en charge sur ce système", "no secret store is supported on this system"],

  // --- Détection de secrets ---
  ["Clé privée", "Private key"],
  ["Token GitHub", "GitHub token"],
  ["Clé d'accès AWS", "AWS access key"],
  ["Clé secrète AWS", "AWS secret key"],
  ["Clé de compte de stockage Azure", "Azure storage account key"],
  ["Signature d'accès partagé Azure", "Azure shared access signature"],
  ["Jeton Slack", "Slack token"],
  ["Clé d'API", "API key"],
  ["Chaîne de connexion avec mot de passe", "Connection string with a password"],

  // --- Partage par un lien ---
  ["seule une note peut être partagée", "only a note can be shared"],
  ["cette note est vide : il n'y a rien à partager", "this note is empty: there is nothing to share"],
  ["cette note est trop longue pour être partagée par un lien", "this note is too long to be shared by link"],
  [
    "cette note a plus de {0} images : elle ne peut pas être partagée par un lien",
    "this note has more than {0} images: it cannot be shared by link",
  ],
  ["« {0} » n'est pas une image que le lien peut montrer", "“{0}” is not an image the link can show"],
  ["l'image « {0} » dépasse 10 Mo : elle ne peut pas être partagée", "the image “{0}” is over 10 MB: it cannot be shared"],
  [
    "la ligne {0} contient ce qui ressemble à un secret ({1}) : retirez-le avant de partager la note",
    "line {0} contains what looks like a secret ({1}): remove it before sharing the note",
  ],
  [
    "la liste des notes partagées est illisible : corrigez ou supprimez le fichier .carnet/partages.json",
    "the list of shared notes cannot be read: fix or delete the file .carnet/partages.json",
  ],
  [
    "ce texte ne ressemble pas à un token GitHub : il commence par ghp_ ou github_pat_",
    "this text does not look like a GitHub token: it starts with ghp_ or github_pat_",
  ],
  [
    "aucun token GitHub pour le partage : donnez-en un dans le dialogue de partage",
    "no GitHub token for sharing: give one in the sharing dialog",
  ],
  ["ce token n'a pas le droit « gist » : créez-en un qui l'a", "this token lacks the “gist” scope: create one that has it"],
  ["GitHub refuse ce token : il est faux, expiré ou révoqué", "GitHub refuses this token: it is wrong, expired or revoked"],
  [
    "GitHub limite le nombre de requêtes : réessayez dans quelques minutes",
    "GitHub is limiting the number of requests: try again in a few minutes",
  ],
  ["GitHub refuse de {0} : le token doit avoir le droit « gist »", "GitHub refuses to {0}: the token must have the “gist” scope"],
  ["GitHub n'a pas pu {0} (réponse {1} : {2})", "GitHub could not {0} (response {1}: {2})"],
  ["GitHub n'a pas pu {0} (réponse {1})", "GitHub could not {0} (response {1})"],
  ["reconnaître ce token", "recognize this token"],
  ["mettre à jour le lien", "update the link"],
  ["créer le lien", "create the link"],
  ["GitHub n'a pas accepté les images de la note ({0})", "GitHub did not accept the images of the note ({0})"],
  ["GitHub est injoignable : vérifiez la connexion, puis réessayez", "GitHub cannot be reached: check the connection, then try again"],
  ["réponse de GitHub incompréhensible", "the answer from GitHub could not be understood"],
  ["curl introuvable : {0}", "curl not found: {0}"],

  // --- Nouvelles versions ---
  ["aucune version plus récente n'est publiée", "no newer version is published"],
  [
    "Carnet ne tourne pas depuis une application installée : téléchargez la version à la main",
    "Carnet is not running from an installed app: download the version by hand",
  ],
  [
    "cette version ne s'installe pas depuis Carnet : téléchargez-la depuis sa page",
    "this version cannot be installed from Carnet: download it from its page",
  ],
  ["cette version n'est pas installable", "this version cannot be installed"],
  ["emplacement de l'application inconnu", "unknown app location"],
  ["impossible d'écrire dans {0} ({1}) : installez la version à la main", "cannot write to {0} ({1}): install the version by hand"],
  [
    "le fichier téléchargé ne correspond pas à l'empreinte annoncée par GitHub : rien n'a été installé",
    "the downloaded file does not match the fingerprint announced by GitHub: nothing was installed",
  ],
  [
    "l'archive ne contient pas l'application attendue : rien n'a été installé",
    "the archive does not contain the expected app: nothing was installed",
  ],
  [
    "l'application téléchargée est abîmée (signature invalide) : rien n'a été installé",
    "the downloaded app is damaged (invalid signature): nothing was installed",
  ],
  [
    "l'archive ne contient pas la version annoncée : rien n'a été installé",
    "the archive does not contain the announced version: nothing was installed",
  ],

  // --- Export ---
  ["impression impossible : {0}", "could not print: {0}"],
  ["l'export PDF n'est pas encore disponible sur ce système", "PDF export is not available on this system yet"],
  ["le fichier PDF n'a pas été produit", "the PDF file was not produced"],

  // --- Modèle très général, en dernier ---
  ["{0} a échoué : {1}", "{0} failed: {1}"],
];
