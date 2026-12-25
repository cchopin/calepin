# Project rules

[Français](regles.md) | **English**

These rules describe how the code of Carnet is written and what it refuses to do. Most of them are
checked automatically: a checked rule cannot be broken without a test, clippy or the compiler
reporting it. A rule is changed here and in its check, in the same commit, with the reason.

## Before each commit

```sh
npm run check                                   # interface types
npm test                                        # interface tests and rules
cd src-tauri
cargo clippy --all-targets -- -D warnings       # Rust rules
cargo test                                      # Rust tests
```

The GitHub workflow "Contrôle" (`.github/workflows/controle.yml`) runs all of this again at each push
to `main`, along with the dependency audit (`npm audit`, `cargo audit`). If GitHub finds no machine
to run it, the "Relance" workflow (`.github/workflows/relance.yml`) runs it again, twice at most.

## Security

| Rule | Why | Check |
|---|---|---|
| The interface never interprets text as code: no `{@html}`, `eval` or `new Function`. | A note can contain anything, including text that was pasted or received from a shared repository. | `regles.test.ts` |
| `innerHTML` is used in two places only: the export (HTML produced by `corpsHtml`, which escapes the HTML of notes and keeps only the tags of collapsible blocks, rewritten without attributes) and diagrams (Mermaid SVG in "strict" mode, without HTML labels). | Any other use would open the door to an injection. | `regles.test.ts` |
| An exported document only keeps links to the web, to email or to a relative address. | A `javascript:` link written in a note would run on the computer of whoever opens the file. | `export.test.ts` |
| A link in a note only opens if it starts with `http`, `https` or `mailto`. | The other schemes launch system applications. | `liens.test.ts`, `regles.test.ts` |
| An executable attachment is never opened: Carnet shows it in the Finder. A symbolic link is judged by the file it points to. | A click in a note must not launch anything. | `fichiers.rs` (tests) |
| The interface does not talk to the network. Only Rust does, and only to GitHub. | "No network dependency other than GitHub. No telemetry." | `regles.test.ts` (hosts mentioned, `fetch` forbidden, content policy) |
| The content policy allows no inline script, no `eval` and no web address; the `asset` protocol serves no file. | Last barrier if an injection got through. | `regles.test.ts` |
| The permissions of the interface (`capabilities/default.json`) are a closed list. | A permission must be added on purpose. | `regles.test.ts` |
| Every path received from the interface goes through `fichiers::resoudre`, which refuses anything that leaves the space, symbolic links included. | A command must never read or write outside the spaces. | `fichiers.rs` (tests) |
| Every write in a space goes through `fichiers` (`ecrire`, `ecrire_octets`, `creer_dossiers`) or creates a new file (`create_new`). A symbolic link is never followed to the outside, even if its target is missing; the temporary file is always new. | A space received from someone (archive, repository) may contain links to `~/.zshrc` or to an auto-launch folder: writing there would get code executed. | `tests/espace_piege.rs`, `fichiers.rs` (tests), `regles.test.ts` |
| No line of a note freezes Carnet: the analyses read a line in a time proportional to its length, or stop at a fixed size. | Otherwise a note received from someone could block the window or the search. | `tests/hostile.rs`, `titres.test.ts`, `repliable.test.ts` |
| A repository address that contains a password or a token is refused. | It would be written unencrypted in the configuration. | `git.rs` (tests) |
| An encrypted space stays encrypted: if the encryption setting disappears from the remote repository or changes key, the sync stops. | Otherwise anyone who can write to the repository could get the next notes sent unencrypted. | `tests/chiffrement.rs` |
| Importing an Obsidian vault only reads the vault, follows no symbolic link and only writes new files in an empty folder. A failure only removes what the import created. | A failed conversion must not lose anything. | `tests/obsidian.rs` |
| An imported file is never executable, keeps its "downloaded from the Internet" mark and is no more readable than the original. Its name is encoded in links. | A vault received from someone must neither bypass the warnings of the system nor disguise an address as a file. | `tests/obsidian.rs` |
| The folder tree and the search do not follow symbolic links. | A link can lead outside the space or go round in circles. | `tests/espace_piege.rs` |
| An exported HTML page carries a content policy that forbids scripts. | It is opened outside Carnet, without its barriers. | `export.test.ts` |
| The hooks and the `core.fsmonitor` of a repository are never run. A repository whose local configuration can launch another program, or lead Git outside the folder, is refused (`git::verifier_configuration`). | A folder received with its `.git` would execute code as soon as its status is read. | `tests/espace_piege.rs`, `git.rs` (tests), `regles.test.ts` |
| The commands for scripts (`carnet notes`, `carnet write`...) open no port and only touch the `.md` notes and the visible folders of the spaces: not `.git`, `.carnet`, `.gitattributes`, attachments or the configuration. A locked space is refused. The text to write can come from standard input. `carnet sync` goes through the same sync as the app, secret detection included. | A script must not be able to leave a space, undo its encryption, send a secret or be called by a web page. | `cli.rs` (tests), `tests/cli.rs` |
| A Git operation takes the lock of the repository (`git::verrouiller`, a file in the configuration folder), in the app as on the command line. | Two programs syncing the same repository at the same time would leave it in an unexpected state. | `commandes.rs`, `cli.rs` |
| External programs (git, curl, security) are launched by `systeme::commande`, with separate arguments, never through a shell. | No command injection. | `regles.test.ts` |
| Git only accepts the `https`, `ssh` and `file` transports, never asks a question, and repository addresses are validated (`git::valider_url`). | An `ext::` address, or one starting with `-`, would execute a command. | `git.rs` (tests), `regles.test.ts` |
| curl is the one of the system, limited to `https`, without a personal configuration file. | No redirection to another protocol. | `regles.test.ts` |
| Tokens and keys live in the Keychain (or the Credential Manager, or the desktop keyring on Linux, where Carnet is itself the Git credential helper). They are passed to programs through the environment or standard input, never through arguments, and are masked in error messages. | The arguments of a program are visible to others. | `partage.rs`, `git.rs`, `identifiants.rs` (tests) |
| A new version is only installed from the releases page of the repository (under its name, `cchopin/carnet`, or its former one, `cchopin/calepin`), after checking the fingerprint; on macOS, the signature and the version number too; on Linux and Windows, the start of the file, which must be that of an AppImage or of a Windows program. The version is requested again from GitHub, never taken from the interface. | The installation replaces the app. | `maj.rs` (tests) |
| `unsafe` code is reserved for the two bridges to macOS (`calendrier.rs`, `pdf.rs`), and each block carries a `SAFETY` comment. | The rest of the code keeps the guarantees of Rust. | clippy (`undocumented_unsafe_blocks`), `regles.test.ts` |
| The actions of the GitHub workflows are pinned by their hash, and a workflow can only read the repository, except for the publishing job and the "Relance" workflow, which can only run a workflow again. | The tag of an action can be moved. | `regles.test.ts` |
| Dependencies are audited at each push. | A known flaw must be seen the same day. | "Contrôle" workflow |
| Between two pushes, GitHub watches the repository: Dependabot alerts, secret detection with refusal at push, code analysis. | A published flaw or a token sent by mistake must be reported without waiting for the next push. | repository settings, `.github/dependabot.yml` |

The permissions granted to the interface, and their reason:

- `core:default`: basic events and windows.
- `core:window:allow-destroy`, `core:window:allow-start-dragging`: close the window, move it by the tab bar.
- `core:webview:allow-set-webview-zoom`: enlarge and reduce the text.
- `dialog:default`: choose a folder or a file, confirm a deletion.
- `opener:allow-open-url`, `opener:allow-default-urls`: open a link in the browser or the mail app.

## Code quality

- **Strict TypeScript**: `strict`, `noUnusedLocals`, `noUnusedParameters`, `noImplicitOverride`, `noFallthroughCasesInSwitch`. No `any`, no `@ts-ignore`. Checked by `npm run check` and `regles.test.ts`.
- **Clippy without warnings**, with the rules of `Cargo.toml`: no `dbg!`, `todo!` or `unimplemented!`, no writing to standard output apart from the answers of the commands for scripts (`carnet deverrouiller` and `cli.rs`).
- **No dead code**: a function that only serves its tests is removed along with them. The commands declared on the Rust side are exactly those the interface calls (`regles.test.ts`).
- **Short functions**: a function longer than about sixty lines is split, unless it is only a list (translation table, list of notes, styles).
- **Errors**: a command returns a `Resultat`, with a message that says what to do. `unwrap` is reserved for locks and constant regular expressions. Every new message has its English translation (`langue.test.ts`).
- **Tests**: the business logic has unit tests. Trials never touch real data: variables `CARNET_CONFIG_DIR`, `CARNET_TROUSSEAU_ESSAI`, `CARNET_EXPORTS_ESSAI`, `CARNET_EXEMPLE_ESSAI`.
- **Comments**: they say why, not what.

## Interface texts

- No em dash, no emoticon, a capital on the first letter only.
- The commands for scripts are in English in both languages (names, options, JSON keys, error messages, help), so that a script works everywhere. The code stays in French: the keys are translated on output (`cli.rs`) and the errors through the table of the interface, `src/lib/langues/erreurs-en.json`, which Rust reads too.
- Every text goes through `tr("...")`, with the French text as the key, and has its translation in `src/lib/langues/en.ts`.

Checked by `regles.test.ts` and `langue.test.ts`.

## Repository

- Commit messages in French: `type: description`.
- README, CHANGELOG, `docs/guide.md` and `docs/cli.md` are kept up to date with the code.
- The documentation exists in French and in English: a page and its `.en.md` version are changed in the same commit. The command line is an exception for the name: `docs/cli.fr.md` in French, `docs/cli.md` in English.
