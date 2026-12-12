# Carnet command line

The Carnet program answers commands, without opening a window and whether Carnet is running or not. A script, a shortcut or another tool can read, change and sync notes this way. This page is the reference for these commands; `carnet help` prints a summary.

The command names, the options, the JSON keys and the error messages are in English in both editions of Carnet, French and English.

- [Calling Carnet](#calling-carnet)
- [Common rules](#common-rules)
- [Read](#read)
- [Write](#write)
- [Sync](#sync)
- [Errors](#errors)
- [What the commands never do](#what-the-commands-never-do)
- [Examples](#examples)

## Calling Carnet

| System | Program |
|---|---|
| macOS | `/Applications/Carnet.app/Contents/MacOS/carnet` |
| Windows | `Carnet.exe`, in the folder where Carnet is installed |

On a Mac, an alias saves typing the whole path:

```sh
alias carnet=/Applications/Carnet.app/Contents/MacOS/carnet
carnet help
carnet version
```

On Windows, `Carnet.exe` does not write to a terminal window: read its answers by redirecting them, which is what a script does (`Carnet.exe notes | ConvertFrom-Json` in PowerShell).

No port is opened. Only `carnet sync` talks to the network, to the remote repository of the space, as Carnet does.

## Common rules

**Naming a note.** By its path in the space, with or without `.md`, folders separated by `/`. A path that contains spaces goes between quotes: `carnet read "Projects/Atlas check-in"`.

**Choosing the space.** `--space <name>` targets a space by its name or its identifier, ignoring case and accents. Without this option:

- commands that target a note or a space use the space shown in Carnet (or the only space, if there is just one);
- `search`, `actions` and `tags` go through every space.

**Giving the text to write.** `--text "..."`, or `--stdin` to read it from standard input (UTF-8, 2 MB at most). The written text always ends with a line break.

**End of options.** After `--`, everything is taken as is: `carnet capture -- --not-an-option`.

**Answers.** JSON on standard output, encoded in UTF-8, except `read` (text of the note), `help` and `version`. Commands that write answer with the space and the path of what they touched:

```json
{ "space": "pro", "path": "Projects/Atlas.md" }
```

More keys may be added to the answers later: a script should ignore the ones it does not know.

## Read

### `carnet spaces`

Spaces known to Carnet. `active` marks the one Carnet shows.

```json
[{ "id": "pro", "name": "Pro", "path": "/Users/me/Carnet/pro", "active": true }]
```

### `carnet notes [folder]`

Notes of the space, or of one of its folders (subfolders included), in the order of the sidebar.

```json
[{ "path": "Projects/Atlas.md", "title": "Atlas" }]
```

### `carnet tree`

Folders and notes of the space, nested, in the order of the sidebar.

```json
[
  { "name": "Projects", "path": "Projects", "folder": true, "children": [
    { "name": "Atlas.md", "path": "Projects/Atlas.md", "folder": false, "children": [] }
  ] }
]
```

### `carnet read <note> [--json]`

Text of the note, as is. With `--json`:

```json
{ "space": "pro", "path": "Follow-up.md", "content": "see [[Atlas]]\n" }
```

### `carnet search <words> [--limit <n>]`

Full-text search, the same as in Carnet: case and accents are ignored, and every word must be present in the note or in its path. Best notes first, 50 at most without `--limit`.

```json
[{
  "space": "pro",
  "path": "Projects/Atlas.md",
  "matching_lines": 1,
  "excerpts": [{ "line": 2, "text": "- [ ] @paul choose the hosting (2026-12-01) #infra", "marks": [[23, 30]] }]
}]
```

`matching_lines` counts the lines of the note that contain a searched word; `excerpts` shows three of them at most. `marks` gives the place of the found words in `text`, in UTF-16 units (start, end).

### `carnet actions`

Unchecked boxes (`- [ ] ...`) of the notes. `text` is the action without its box or its due date; `due` is `null` when there is none.

```json
[{
  "space": "pro",
  "path": "Projects/Atlas.md",
  "line": 2,
  "text": "@paul choose the hosting #infra",
  "people": ["paul"],
  "due": "2026-12-01"
}]
```

### `carnet tags [tag]`

Without an argument, the tags and the number of notes that carry them. With a tag (with or without `#`), the notes that carry it.

```json
[{ "tag": "infra", "notes": 1 }]
```

```json
[{ "space": "pro", "path": "Projects/Atlas.md" }]
```

### `carnet backlinks <note>`

Lines of the other notes that link to this note with `[[...]]`, including from another space (`[[space:note]]`).

```json
[{ "space": "pro", "path": "Follow-up.md", "line": 1, "text": "see [[Atlas]]" }]
```

## Write

| Command | Effect |
|---|---|
| `carnet create <note> [--template <name>]` | Creates the note, and its folders if they are missing. Fails if the note already exists. |
| `carnet write <note>` | Replaces the text of the note, created if needed. Requires a text. |
| `carnet append <note>` | Appends the text to the end of the note, created if needed. Requires a text. |
| `carnet journal [--date YYYY-MM-DD]` | Opens today's note, or the note of the date, created from the journal template if it is missing. The given text is appended to it. Answers with its path. |
| `carnet capture [text]` | Appends a dated line to `Inbox.md`, like the quick capture. The text may follow the command, without an option. |
| `carnet folder <folder>` | Creates the folder, and the ones that contain it. |
| `carnet rename <path> <name>` | Renames a note or a folder. Answers with the new path. |
| `carnet move <path> <folder>` | Moves into an existing folder of the space; `/` is the root. Answers with the new path. |
| `carnet delete <path>` | Moves the note or the folder to the system trash. |

- **Text of a created note**: the given text makes the note. Without a text, the default template of the folder is used, if it has one. With `--template`, the template comes first and the text after it.
- **Rename and move** do what Carnet does: the `[[...]]` links of the other notes are fixed, and favorites, the sidebar order, the template of a folder and sharing by link follow.
- **If Carnet is open**, it sees the changes: the tree and the search are updated, and an open note is read again, unless it has changes that are not saved yet.

## Sync

### `carnet status`

State of the Git repository of the space.

```json
{
  "space": "pro",
  "status": {
    "repository": true,
    "remote": "git@github.com:me/notes.git",
    "changes": 2,
    "to_push": 0,
    "conflict": false,
    "encryption": "none"
  }
}
```

`changes` counts the files changed since the last commit, `to_push` the commits missing from the remote repository. `encryption` is `none`, `active` or `locked`.

### `carnet sync`

The same sync as in Carnet: commit of the changes, pull from the remote repository, then push. Secret detection and the encryption of the space apply in the same way.

```json
{ "space": "pro", "outcome": "up-to-date", "status": { "repository": true, "remote": "git@github.com:me/notes.git", "changes": 0, "to_push": 0, "conflict": false, "encryption": "none" } }
```

`outcome` is `up-to-date` when everything is sent and received, `local` when the space has no remote repository (the changes are then recorded in its local history).

What a script cannot decide is a failure, and nothing is sent:

- a **conflict**: it is settled in Carnet;
- a **secret found** in a note: the message gives the note and the line (`Access.md:3`); remove it, or accept it in Carnet;
- a **missing encryption key**.

If Carnet syncs the same repository at the same time, the command waits for its turn: the two never work side by side. Authentication is the one Carnet uses (SSH key, or token handed to Git); a script started outside your session, for instance by `cron`, may not have access to the SSH agent.

## Errors

On failure, nothing is written to standard output, the message goes to standard error, prefixed with `carnet: `, and the exit code is 1. On success, the exit code is 0.

```
$ carnet read Missing
carnet: note not found: Missing.md
$ echo $?
1
```

## What the commands never do

- They only touch `.md` notes and the folders visible in Carnet. `.git`, `.carnet`, `.gitattributes`, hidden files and attachments (`assets`) are out of reach, and no path leaves the space.
- They change neither the list of spaces nor the settings.
- An encrypted space whose key is missing is refused, for reading and for writing.
- They open no port and accept no connection.
- `delete` goes through the trash: nothing is erased for good.

## Examples

```sh
# An idea noted from the terminal
carnet capture "call Paul back about the quote"

# The output of a command appended to today's journal
df -h | carnet journal --stdin

# Overdue actions of the pro space, with jq
carnet actions --space pro | jq -r --arg today "$(date +%F)" \
  '.[] | select(.due != null and .due < $today) | "\(.due) \(.text)"'

# One note per report, then the push to the remote repository
carnet create "Reports/$(date +%F)" --stdin < report.md && carnet sync
```

```python
import json, subprocess

CARNET = "/Applications/Carnet.app/Contents/MacOS/carnet"

def carnet(*words, stdin=None):
    result = subprocess.run([CARNET, *words], input=stdin, capture_output=True, text=True, encoding="utf-8")
    if result.returncode != 0:
        raise RuntimeError(result.stderr.strip())
    return result.stdout

for found in json.loads(carnet("search", "hosting")):
    print(found["space"], found["path"])

carnet("append", "Projects/Atlas", "--stdin", stdin="- [ ] review the quote (2027-01-15)\n")
```
