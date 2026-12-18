# Carnet en ligne de commande

**Français** | [English](cli.md)

Le programme de Carnet répond à des commandes, sans ouvrir de fenêtre et que Carnet soit lancé ou non. Un script, un raccourci ou un autre outil peut ainsi lire, modifier et synchroniser les notes. Cette page est la référence de ces commandes ; `carnet help` en affiche un résumé.

Les noms des commandes, les options, les clés du JSON et les messages d'erreur sont en anglais quelle que soit la langue de Carnet : un script marche partout.

- [Prise en main](#prise-en-main)
- [Appeler Carnet](#appeler-carnet)
- [Règles communes](#règles-communes)
- [Options](#options)
- [Lire](#lire)
- [Écrire](#écrire)
- [Synchroniser](#synchroniser)
- [Erreurs](#erreurs)
- [Ce que les commandes ne font jamais](#ce-que-les-commandes-ne-font-jamais)
- [Exemples](#exemples)
- [Recettes](#recettes)
- [Dépannage](#dépannage)

## Prise en main

Il n'y a rien à installer ni à activer : les commandes sont fournies avec l'application. Sur un Mac, donnez une fois un nom court au programme (ajoutez la ligne à `~/.zshrc` pour la garder) :

```sh
alias carnet=/Applications/Carnet.app/Contents/MacOS/carnet
```

Essayez ensuite quelques commandes de tous les jours. Elles marchent que Carnet soit ouvert ou non, et sans connexion :

```sh
# Noter une idée dans l'Inbox
carnet capture "rappeler Paul pour le devis"

# Ajouter une ligne au journal du jour
carnet journal --text "- version 2 livrée"

# Trouver des notes
carnet search hébergement

# Lire une note
carnet read "Projets/Atlas"

# Lister ce qui reste à faire
carnet actions

# Tout envoyer au dépôt distant
carnet sync
```

Chaque commande répond en JSON : le résultat peut aller tout droit dans `jq`, Python ou PowerShell. `carnet help` affiche la liste des commandes.

## Appeler Carnet

| Système | Programme |
|---|---|
| macOS | `/Applications/Carnet.app/Contents/MacOS/carnet` |
| Windows | `Carnet.exe`, dans le dossier où Carnet est installé |

Sur un Mac, un alias évite de taper tout le chemin :

```sh
alias carnet=/Applications/Carnet.app/Contents/MacOS/carnet
carnet help
carnet version
```

Un alias n'existe que dans votre terminal. Pour un programme trouvé partout, y compris par les scripts et les autres applications, créez plutôt un lien (macOS demande votre mot de passe) :

```sh
sudo ln -sf /Applications/Carnet.app/Contents/MacOS/carnet /usr/local/bin/carnet
```

Le lien continue de marcher après une mise à jour de Carnet.

Sous Windows, `Carnet.exe` n'écrit pas dans une fenêtre de terminal : lisez ses réponses en les redirigeant, ce que fait un script (`Carnet.exe notes | ConvertFrom-Json` dans PowerShell).

Aucun port n'est ouvert. Seule `carnet sync` parle au réseau, vers le dépôt distant de l'espace, comme le fait Carnet.

## Règles communes

**Nommer une note.** Par son chemin dans l'espace, avec ou sans `.md`, les dossiers séparés par `/`. Un chemin qui contient des espaces se met entre guillemets : `carnet read "Projets/Point Atlas"`.

**Choisir l'espace.** `--space <nom>` vise un espace par son nom ou son identifiant, sans tenir compte de la casse ni des accents. Sans cette option :

- les commandes qui visent une note ou un espace prennent l'espace affiché dans Carnet (ou le seul espace, s'il n'y en a qu'un) ;
- `search`, `actions` et `tags` parcourent tous les espaces.

**Donner le texte à écrire.** `--text "..."`, ou `--stdin` pour le lire sur l'entrée standard (UTF-8, 2 Mo au plus). Le texte écrit finit toujours par un retour à la ligne.

**Fin des options.** Après `--`, tout est pris tel quel : `carnet capture -- --pas-une-option`.

**Réponses.** Du JSON sur la sortie standard, encodé en UTF-8, sauf pour `read` (texte de la note), `help` et `version`. Les commandes qui écrivent répondent par l'espace et le chemin de ce qu'elles ont touché :

```json
{ "space": "pro", "path": "Projets/Atlas.md" }
```

D'autres clés pourront s'ajouter aux réponses : un script doit ignorer celles qu'il ne connaît pas, et ne pas compter sur l'ordre des clés.

## Options

| Option | Commandes | Effet |
|---|---|---|
| `--space <nom>` | toutes sauf `spaces`, `help` et `version` | Vise un espace, par son nom ou son identifiant |
| `--text <texte>` | `create`, `write`, `append`, `journal`, `capture` | Texte à écrire |
| `--stdin` | `create`, `write`, `append`, `journal`, `capture` | Lit le texte à écrire sur l'entrée standard |
| `--json` | `read` | Répond en JSON, avec l'espace et le chemin |
| `--limit <n>` | `search` | Nombre de notes renvoyées, 50 par défaut |
| `--date AAAA-MM-JJ` | `journal` | Note de journal d'un autre jour |
| `--template <nom>` | `create` | Modèle dont part la note |
| `--` | toutes | Fin des options : ce qui suit est pris tel quel |

Une option inconnue est une erreur : rien n'est écrit.

## Lire

### `carnet spaces`

Espaces connus de Carnet. `active` marque celui que Carnet affiche.

```json
[{ "id": "pro", "name": "Pro", "path": "/Users/moi/Carnet/pro", "active": true }]
```

### `carnet notes [dossier]`

Notes de l'espace, ou de l'un de ses dossiers (sous-dossiers compris), dans l'ordre de la barre latérale.

```json
[{ "path": "Projets/Atlas.md", "title": "Atlas" }]
```

### `carnet tree`

Dossiers et notes de l'espace, imbriqués, dans l'ordre de la barre latérale.

```json
[
  { "name": "Projets", "path": "Projets", "folder": true, "children": [
    { "name": "Atlas.md", "path": "Projets/Atlas.md", "folder": false, "children": [] }
  ] }
]
```

### `carnet read <note> [--json]`

Texte de la note, tel quel. Avec `--json` :

```json
{ "space": "pro", "path": "Suivi.md", "content": "voir [[Atlas]]\n" }
```

### `carnet search <mots> [--limit <n>]`

Recherche en texte intégral, la même que dans Carnet : la casse et les accents sont ignorés, et chaque mot doit être présent dans la note ou dans son chemin. Les meilleures notes d'abord, 50 au plus sans `--limit`.

```json
[{
  "space": "pro",
  "path": "Projets/Atlas.md",
  "matching_lines": 1,
  "excerpts": [{ "line": 2, "text": "- [ ] @paul choisir l'hébergement (2026-12-01) #infra", "marks": [[22, 33]] }]
}]
```

`matching_lines` compte les lignes de la note qui contiennent un mot cherché ; `excerpts` en montre trois au plus. `marks` donne la place des mots trouvés dans `text`, en unités UTF-16 (début, fin).

### `carnet actions`

Cases non cochées (`- [ ] ...`) des notes. `text` est l'action sans sa case ni son échéance ; `due` vaut `null` quand il n'y en a pas.

```json
[{
  "space": "pro",
  "path": "Projets/Atlas.md",
  "line": 2,
  "text": "@paul choisir l'hébergement #infra",
  "people": ["paul"],
  "due": "2026-12-01"
}]
```

### `carnet tags [tag]`

Sans argument, les tags et le nombre de notes qui les portent. Avec un tag (avec ou sans `#`), les notes qui le portent.

```json
[{ "tag": "infra", "notes": 1 }]
```

```json
[{ "space": "pro", "path": "Projets/Atlas.md" }]
```

### `carnet backlinks <note>`

Lignes des autres notes qui mènent à cette note par `[[...]]`, y compris depuis un autre espace (`[[espace:note]]`).

```json
[{ "space": "pro", "path": "Suivi.md", "line": 1, "text": "voir [[Atlas]]" }]
```

## Écrire

| Commande | Effet |
|---|---|
| `carnet create <note> [--template <nom>]` | Crée la note, et ses dossiers s'ils manquent. Échoue si la note existe déjà. |
| `carnet write <note>` | Remplace le texte de la note, créée au besoin. Demande un texte. |
| `carnet append <note>` | Ajoute le texte à la fin de la note, créée au besoin. Demande un texte. |
| `carnet journal [--date AAAA-MM-JJ]` | Ouvre la note du jour, ou celle de la date, créée à partir du modèle de journal si elle manque. Le texte donné y est ajouté. Répond par son chemin. |
| `carnet capture [texte]` | Ajoute une ligne datée à `Inbox.md`, comme la capture rapide. Le texte peut suivre la commande, sans option. |
| `carnet folder <dossier>` | Crée le dossier, et ceux qui le contiennent. |
| `carnet rename <chemin> <nom>` | Renomme une note ou un dossier. Répond par le nouveau chemin. |
| `carnet move <chemin> <dossier>` | Déplace dans un dossier existant de l'espace ; `/` est la racine. Répond par le nouveau chemin. |
| `carnet delete <chemin>` | Met la note ou le dossier à la corbeille du système. |

- **Renommer et déplacer** font ce que fait Carnet : les liens `[[...]]` des autres notes sont corrigés, et les favoris, l'ordre de la barre latérale, le modèle d'un dossier et le partage par lien suivent.
- **Si Carnet est ouvert**, il voit les changements : l'arborescence et la recherche sont mises à jour, et une note ouverte est relue, sauf si elle a des modifications pas encore enregistrées.

### `carnet create <note> [--template <nom>]`

```sh
carnet create "Projets/Atlas" --text "# Atlas"
carnet create "Personnes/Camille" --template fiche
carnet create "Rapports/2026-12-18" --stdin < rapport.md
```

Le texte donné fait la note. Sans texte, le modèle par défaut du dossier est utilisé, s'il en a un. Avec `--template`, le modèle vient d'abord et le texte ensuite. Si la note existe, la commande échoue et la note reste telle quelle :

```
carnet: this note already exists: Projets/Atlas.md
```

### `carnet write <note>` et `carnet append <note>`

```sh
# Remplacer toute la note
carnet write "Courses" --text "- pain"

# Ajouter à la fin
carnet append "Courses" --text "- café"
git log --oneline -5 | carnet append "Projets/Atlas" --stdin
```

Les deux créent la note si elle manque. `write` remplace tout.

### `carnet journal [--date AAAA-MM-JJ]`

```sh
carnet journal                                   # crée la note du jour au besoin, répond par son chemin
carnet journal --text "- appel avec la banque"   # y ajoute une ligne
carnet journal --date 2026-12-24 --text "- congé"
```

```json
{ "space": "pro", "path": "Journal/2026/2026-12-18.md" }
```

### `carnet capture [texte]`

```sh
carnet capture rappeler Paul pour le devis
pbpaste | carnet capture --stdin
```

La ligne est datée et ajoutée à `Inbox.md`, créée au besoin :

```
- 2026-12-18 08:41 : rappeler Paul pour le devis
```

### `carnet folder`, `rename`, `move` et `delete`

```sh
carnet folder "Archives/2026"
carnet rename "Notes" "Mémo"             # Notes.md devient Mémo.md
carnet move "Mémo" "Archives/2026"       # répond par Archives/2026/Mémo.md
carnet move "Archives/2026/Mémo" /       # retour à la racine de l'espace
carnet delete "Mémo"                     # à la corbeille du système
```

## Synchroniser

### `carnet status`

État du dépôt Git de l'espace.

```json
{
  "space": "pro",
  "status": {
    "repository": true,
    "remote": "git@github.com:moi/notes.git",
    "changes": 2,
    "to_push": 0,
    "conflict": false,
    "encryption": "none"
  }
}
```

`changes` compte les fichiers modifiés depuis le dernier commit, `to_push` les commits qui manquent au dépôt distant. `encryption` vaut `none`, `active` ou `locked`.

### `carnet sync`

La même synchronisation que dans Carnet : commit des modifications, récupération depuis le dépôt distant, puis envoi. La détection de secrets et le chiffrement de l'espace s'appliquent de la même façon.

```json
{ "space": "pro", "outcome": "up-to-date", "status": { "repository": true, "remote": "git@github.com:moi/notes.git", "changes": 0, "to_push": 0, "conflict": false, "encryption": "none" } }
```

`outcome` vaut `up-to-date` quand tout est envoyé et reçu, `local` quand l'espace n'a pas de dépôt distant (les modifications sont alors enregistrées dans son historique local).

Ce qu'un script ne peut pas décider est un échec, et rien n'est envoyé :

- un **conflit** : il se règle dans Carnet ;
- un **secret trouvé** dans une note : le message donne la note et la ligne (`Accès.md:3`) ; retirez-le, ou acceptez-le dans Carnet ;
- une **clé de chiffrement manquante**.

Si Carnet synchronise le même dépôt au même moment, la commande attend son tour : les deux ne travaillent jamais côte à côte. L'authentification est celle de Carnet (clé SSH, ou token confié à Git) ; un script lancé hors de votre session, par `cron` par exemple, peut ne pas avoir accès à l'agent SSH.

## Erreurs

En cas d'échec, rien n'est écrit sur la sortie standard, le message va sur la sortie d'erreur, précédé de `carnet: `, et le code de sortie est 1. En cas de réussite, le code de sortie est 0.

```
$ carnet read Absente
carnet: note not found: Absente.md
$ echo $?
1
```

## Ce que les commandes ne font jamais

- Elles ne touchent qu'aux notes `.md` et aux dossiers visibles dans Carnet. `.git`, `.carnet`, `.gitattributes`, les fichiers cachés et les pièces jointes (`assets`) sont hors d'atteinte, et aucun chemin ne sort de l'espace.
- Elles ne changent ni la liste des espaces ni les réglages.
- Un espace chiffré dont la clé manque est refusé, en lecture comme en écriture.
- Elles n'ouvrent aucun port et n'acceptent aucune connexion.
- `delete` passe par la corbeille : rien n'est effacé pour de bon.

## Exemples

```sh
# Une idée notée depuis le terminal
carnet capture "rappeler Paul pour le devis"

# La sortie d'une commande ajoutée au journal du jour
df -h | carnet journal --stdin

# Les actions en retard de l'espace pro, avec jq
carnet actions --space pro | jq -r --arg today "$(date +%F)" \
  '.[] | select(.due != null and .due < $today) | "\(.due) \(.text)"'

# Une note par rapport, puis l'envoi au dépôt distant
carnet create "Rapports/$(date +%F)" --stdin < rapport.md && carnet sync
```

```python
import json, subprocess

CARNET = "/Applications/Carnet.app/Contents/MacOS/carnet"

def carnet(*mots, entree=None):
    resultat = subprocess.run([CARNET, *mots], input=entree, capture_output=True, text=True, encoding="utf-8")
    if resultat.returncode != 0:
        raise RuntimeError(resultat.stderr.strip())
    return resultat.stdout

for trouve in json.loads(carnet("search", "hébergement")):
    print(trouve["space"], trouve["path"])

carnet("append", "Projets/Atlas", "--stdin", entree="- [ ] relire le devis (2027-01-15)\n")
```

## Recettes

### Depuis un script, dans n'importe quel langage

Appelez le programme, vérifiez le code de sortie, lisez la sortie standard comme du JSON. La fonction Python des [exemples](#exemples) suffit ; la même chose marche depuis Node.js, Ruby ou un script shell.

### PowerShell sous Windows

```powershell
$carnet = "C:\chemin\vers\Carnet.exe"

# Les notes de l'espace, sous forme d'objets
& $carnet notes | ConvertFrom-Json | Select-Object title, path

# Les actions en retard
$aujourdhui = Get-Date -Format "yyyy-MM-dd"
& $carnet actions | ConvertFrom-Json | Where-Object { $_.due -and $_.due -lt $aujourdhui }
```

### Un raccourci clavier ou l'app Raccourcis

Dans l'app Raccourcis de macOS, l'action « Exécuter un script shell » peut appeler Carnet avec le texte qu'elle reçoit. Avec l'entrée transmise « vers stdin » :

```sh
/Applications/Carnet.app/Contents/MacOS/carnet capture --stdin
```

La même ligne marche dans Raycast, Alfred, Automator ou tout outil qui lance une commande shell. Donnez le chemin complet : ces outils ne connaissent pas vos alias.

### À heure fixe

Une ligne dans `crontab -e` synchronise un espace toutes les heures :

```
0 * * * * /Applications/Carnet.app/Contents/MacOS/carnet sync --space pro
```

Une tâche lancée par `cron` n'a souvent pas accès à l'agent SSH : voir le [dépannage](#dépannage).

### Avec un assistant IA

Un assistant qui peut lancer des commandes dans un terminal peut se servir de Carnet tel quel : donnez-lui la sortie de `carnet help`, ou l'adresse de cette page. Il peut alors chercher dans vos notes, les lire et écrire ses résultats dans une note, sans rien installer de plus et sans jeton à lui confier. Les limites de [Ce que les commandes ne font jamais](#ce-que-les-commandes-ne-font-jamais) valent aussi pour lui : il ne peut ni sortir des espaces, ni changer les réglages, ni effacer une note pour de bon.

## Dépannage

| Ce que vous voyez | Quoi faire |
|---|---|
| `command not found: carnet` | L'alias manque dans ce terminal, ou l'outil ne lit pas vos alias. Donnez le chemin complet, ou créez le lien décrit dans [Appeler Carnet](#appeler-carnet). |
| Rien ne s'affiche sous Windows | `Carnet.exe` n'écrit pas dans une fenêtre de terminal. Redirigez sa réponse : `Carnet.exe notes \| ConvertFrom-Json`, ou `Carnet.exe notes > notes.json`. |
| `unknown space: ...` | `carnet spaces` liste les noms et les identifiants que `--space` accepte. |
| `note not found: ...` | Le chemin part de la racine de l'espace, dossiers compris : `carnet notes` donne les chemins exacts. |
| `this note already exists: ...` | `create` ne remplace jamais une note. Utilisez `write` pour remplacer son texte, ou `append` pour y ajouter. |
| `no text: give --text <text>, or --stdin ...` | `write` et `append` demandent un texte. |
| `locked space: the key of ... is missing` | L'espace est chiffré et cet ordinateur n'a pas sa clé : ouvrez Carnet pour la donner. |
| `carnet sync` échoue depuis `cron` mais marche dans le terminal | La tâche planifiée tourne hors de votre session et n'atteint pas votre agent SSH. Lancez plutôt la synchronisation depuis un outil qui tourne dans votre session, comme l'app Raccourcis ou un agent de lancement. |
| `carnet sync` s'arrête sur un conflit ou un secret | Rien n'a été envoyé. Ouvrez Carnet : il montre le conflit, ou la ligne où le secret a été trouvé. |
