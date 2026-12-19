# Carnet

[Français](README.md) | **English**

**Your notes in Markdown, on your computer, synced by Git. Nothing else between you and your files.**

Carnet is a macOS note-taking app designed for technical jobs: database administration, operations, security. Everything needed day to day is built in, with no extension to install and no account to create.

![Carnet in English: the example space, its folders and its home note](docs/captures/accueil-en.png)

Carnet speaks French and English: it follows the language of the system, and a menu lets you change it at any time. The other screenshots on this page show the French version.

Website: [carnet.tely.info](https://carnet.tely.info/en/)

## Why Carnet

- **Your notes belong to you.** They are plain `.md` files in folders. They can be read with any editor, today and in ten years.
- **Git does the syncing.** Each space is a repository: full history, rollback, several Macs, no third-party service.
- **Nothing leaves without you.** No telemetry, no server. The only network accesses are Git to the repository you chose, GitHub when you decide to share a note by link, and the check for a new version on GitHub at launch, which can be turned off in the settings.
- **Everything from the keyboard.** A command palette, shortcuts for every gesture, and a help screen that lists them.

## What you can do

### Write without leaving the text

- Markdown is rendered in place: headings, lists, checkboxes, links and images are shown as you type, and the syntax comes back on the line where the cursor is.
- **Visual tables**: edit the cells directly, sort, add rows and columns; the file keeps a clean Markdown table.
- **Highlighted code blocks**: SQL (T-SQL, PostgreSQL, MySQL, PL/SQL), PowerShell, Bash, Python, JSON, YAML and others, with a copy button.
- **Mermaid diagrams** rendered live, exportable as SVG and PNG.
- **Images and attachments**: paste a screenshot or drag a file, it is stored next to the note and linked.
- Find and replace in the note, note outline, sections folded by heading, keyboard formatting.

| Tables edited like a grid | Highlighted code, ready to copy |
|---|---|
| ![A Markdown table shown as a grid, with code and formatting in the cells](docs/captures/tableaux-en.png) | ![Highlighted SQL, Bash, PowerShell and JSON code blocks](docs/captures/code.png) |

![Two Mermaid diagrams rendered in the note: a flowchart and a sequence diagram](docs/captures/diagrammes.png)

### Find and link

- **Command palette** (Cmd+K): open a note, create one, run any command.
- **Full-text search** in all spaces or in a single one.
- **Links between notes** `[[Title]]`, including from one space to another, with suggestions as you type. Renaming a note or a folder fixes the links that lead to it.
- **Backlinks**: each note shows the ones that mention it, and the ones that write its title without a link, to be linked in one click.
- **Tags**, favorites, recent notes, and back / forward navigation as in a browser.

| The palette: everything is a few letters away | Backlinks: what mentions this note |
|---|---|
| ![The command palette offers notes, commands and the creation of a note](docs/captures/palette.png) | ![The backlinks panel lists the notes that mention the open note](docs/captures/retroliens.png) |

### Keep track of what is to be done

- **Open actions**: every unchecked box of a space, or of all of them, in a single view, sorted by due date, filterable by person, overdue ones highlighted.
- **Morning reminder**: a macOS notification for the actions due today and the overdue ones.
- **Meeting notes**: a global shortcut, from any app, creates the note of the meeting in progress from Calendar, with its participants.
- **Email summary** prepared from the note.
- **Daily journal** (Cmd+J), with a calendar to open or create the note of another date, and **quick capture** from the menu bar, to write down an idea without opening the window.
- Note **templates**, per folder if needed: eleven are built in (meeting, incident, decision, project, procedure...).

![The open actions view: each unchecked box with its person, its due date and its note](docs/captures/actions-en.png)

### Sync with confidence

- **Automatic sync** after a few minutes without typing and on closing, or on demand. Authentication goes through your SSH key or through a token kept in the macOS Keychain, never in plain text.
- **Conflicts resolved in the app**, version by version, without a command line.
- **Secret detection**: a password, a token or a connection string in a note is highlighted as you type, and the push is blocked until you have decided.
- **Per-space encryption** with [age](https://age-encryption.org): notes stay readable on your computer, but leave encrypted for the repository. The key lives in the Keychain.
- **Note history**: compare two versions side by side and restore one, without losing anything.

### Share

- Export a note as **standalone HTML**, **PDF** or **Markdown** readable outside Carnet, images and diagrams included.
- **Sharing by link**: a note becomes a web page at an unlisted address (a secret gist of your GitHub account), which follows the note at each sync and which you stop from Carnet.

### Automate from a script

The Carnet program also answers commands: a command-line API to read, change and sync your notes from a script, a shortcut or another tool. It works whether Carnet is open or not, opens no port and answers in JSON.

```sh
alias carnet=/Applications/Carnet.app/Contents/MacOS/carnet

carnet capture "call Paul back about the quote"    # a dated line in Inbox.md
df -h | carnet journal --stdin                     # the output of a command in today's journal
carnet search hosting --space work                 # full-text search, in JSON
carnet actions | jq '.[] | select(.due != null)'   # unchecked boxes that have a due date
carnet sync                                        # commit, pull and push, as in Carnet
```

- **Read**: `spaces`, `notes`, `tree`, `read`, `search`, `actions`, `tags`, `backlinks`.
- **Write**: `create`, `write`, `append`, `journal`, `capture`, `folder`, `rename`, `move`, `delete` (to the trash). Renaming or moving fixes the links, as in Carnet.
- **Sync**: `status`, `sync`, with secret detection and the encryption of the space. A conflict stops the command and is settled in Carnet.
- **Safeguards**: the commands only touch the notes and folders of the spaces, never `.git`, the settings or attachments, and refuse an encrypted space whose key is missing.

The commands, their options, the JSON keys and the error messages are in English whatever the language of Carnet. `carnet help` summarizes them; the [reference](docs/cli.md) describes each command and the format of its answer.

## Try it in five minutes

At first launch, open the **example space** (link on the welcome screen, or the Help menu). It is a user guide made of notes: each feature is explained in a note that uses it, with a few "Try it" boxes, and a small fictitious project shows notes linked to each other. It exists in French and in English, stays on your computer, and is removed in one click.

## Coming from Obsidian

"Import an Obsidian vault" (welcome screen, space name menu or palette) copies a vault into a new space. Links, tags and note headers are kept as they are; images, attachments, templates and daily notes are adapted to Carnet. The vault is never changed, and a report lists what needs a look.

| Choose the vault | Read the report |
|---|---|
| ![The import window: the vault, the name of the space and its folder](docs/captures/import-obsidian.png) | ![The import report: notes, images, templates, rewritten links and one image missing from the vault](docs/captures/import-obsidian-bilan-en.png) |

What is converted and what is not is detailed in the [guide](docs/guide.en.md#importing-an-obsidian-vault).

## Install

You need an Apple Silicon Mac running macOS 12 or later.

1. Download the archive of the [latest version](https://github.com/cchopin/calepin/releases/latest): `Carnet-<version>-macos-arm64.zip`.
2. Unzip it and drag `Carnet.app` into Applications.
3. At first launch, macOS refuses to open the app, because it is not signed by an identified developer. Allow it in System Settings > Privacy & Security > "Open Anyway".

Carnet then offers to create your first spaces, to open an existing folder of notes, to import an Obsidian vault or to discover the app in the example space. When a new version is released, Carnet announces it and installs it if you ask.

### Windows

A first port exists for Windows 10 and 11 (64-bit). It passes the automated tests on Windows, but it is young: expect visual flaws.

1. Install [Git for Windows](https://git-scm.com/download/win), which Carnet uses to sync.
2. Download the portable archive (`Carnet.exe`, nothing to install) or the installer.
3. At first launch, Windows warns that the publisher is unknown: "More info", then "Run anyway".

The portable version updates itself from Carnet. Still missing on Windows: PDF export and reading the Calendar. Details are in the [guide](docs/guide.en.md#carnet-on-windows).

### Linux

A first port exists for Linux (64-bit, x86). It passes the automated tests on Ubuntu and has been tried in a virtual desktop, not yet on a real machine: expect visual flaws.

1. Install Git and curl, which Carnet uses to sync and share.
2. Download the `.deb` package (Debian, Ubuntu and derivatives) or the `.AppImage` file, which runs as is once made executable.
3. A keyring must be open in the session (GNOME Keyring or KWallet): Carnet keeps tokens and encryption keys there, never in a file.

The AppImage updates itself from Carnet; the `.deb` package announces new versions. Still missing on Linux: PDF export and reading the Calendar. Details are in the [guide](docs/guide.en.md#carnet-on-linux).

## Build it yourself

You need Rust, Node.js 20 or later and the Xcode command line tools.

```sh
npm install
npm run tauri dev      # run in development
npm run tauri build    # produce Carnet.app
```

## Going further

- [Syncing across several Macs](docs/synchronisation.en.md): the setup step by step, from the first Mac to the second.
- [Full guide](docs/guide.en.md): how each feature works, shortcuts, where the data is, tests.
- [Command line](docs/cli.md): the reference of the API for scripts.
- [Changelog](CHANGELOG.en.md).
- [Project rules](docs/regles.en.md): security and code quality, and how they are checked.

Carnet is written in Rust and TypeScript, with Tauri 2, Svelte 5 and CodeMirror 6. The code, its comments and its identifiers are in French.

The website is built by `node site/construire.mjs`: its home page is in `site/`, the rest comes from `docs/`.

## License

[MIT](LICENSE).
