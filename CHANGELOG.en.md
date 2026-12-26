# Changelog

[Français](CHANGELOG.md) | **English**

## 0.7.2 - 2026-12-26

- Encryption: an empty note no longer blocks sync when another computer writes in it. It now stays empty in the repository, where its size already showed it was empty; empty notes encrypted by an earlier version are replaced at the next sync. Install this version on all your computers.
- Export: a collapsible block that is never closed stays entirely text, including the tags of its title.

## 0.7.1 - 2026-12-19

- New versions: Carnet accepts in advance the future name of its repository, `cchopin/carnet`, so that it keeps updating itself after the rename.

## 0.7.0 - 2026-12-19

- Linux: a first port, as a `.deb` package and an AppImage (64-bit, x86). Tokens and encryption keys are kept in the desktop keyring (GNOME Keyring, KWallet), the configuration in `~/.config/carnet`, and Ctrl plays the role of Cmd. PDF export and reading the Calendar are not there yet.
- New versions: on Linux with the AppImage and on Windows with the portable version, Carnet downloads the new version, checks its fingerprint and replaces itself, as on a Mac.

## 0.6.2 - 2026-12-19

- Collapsible blocks: deleting next to a closed card opens the card, instead of removing all its hidden content at once.
- Collapsible blocks: a title filled with `<` that are never closed no longer slows Carnet down.
- Export: a collapsible block written without blank lines keeps its formatted content, and a `<details>` that is never closed stays text, as in the editor. Uppercase tags are recognised.

## 0.6.1 - 2026-12-19

- Collapsible blocks: a `<details>` block with its `<summary>` is shown as a closed card, which opens with a click on its title. The content stays Markdown and nothing is written to the note. The palette offers "Insert a collapsible block", the HTML export keeps these blocks and the PDF export prints them open.
- Horizontal rule: the dashes of a `---` no longer show under the line.

## 0.6.0 - 2026-12-18

- A single app for French and English. At first launch, Carnet takes the language of the system; the Carnet > Language menu and the settings let you change it, without restarting. Whoever had the English version keeps English.
- Interface in English: the open actions counter and the button that shows the source of a diagram are translated.
- macOS: the request for access to the Calendar is translated into English.

## 0.5.13 - 2026-12-16

- Import of an Obsidian vault (space name menu, palette or welcome screen): notes and files are copied into a new space, images, embeds, templates and daily notes are adapted to Carnet, and a report lists what needs a look. The vault is never changed.
- Links: a full path (`[[A/Note]]`) always leads to that note, even when written from a folder that contains another `A/Note`.

## 0.5.12 - 2026-12-15

- Security: a space prepared by someone else (archive, shared repository) can no longer make Carnet write outside its folder by means of symbolic links, for example to `~/.zshrc`. A link to a missing file is refused, as a link to the outside already was.
- Security: Carnet no longer runs the hooks or the `core.fsmonitor` of a repository, and refuses a repository whose local configuration can launch another program or lead Git outside the folder. If such a setting is your own (Git LFS installed for that repository only, for example), move it to your personal Git configuration.
- Security: an encrypted space stays encrypted. If someone removes the encryption setting from the remote repository, or puts another key in it, the sync stops instead of sending the next notes unencrypted.
- Security: more attachments are shown in the Finder instead of being opened (`.inetloc` and `.fileloc` shortcuts, configuration profiles, disk images, Python scripts, etc.), and a symbolic link is judged by the file it points to.
- Security: a note exported as HTML forbids scripts.
- Security: a note that contains a very long booby-trapped line no longer freezes the search for mentions, the outline, the tables or the email summary.
- Security: an encryption key saved over an existing file can no longer be read by the other accounts of the Mac. A repository address that contains a password or a token is refused, because it would be written unencrypted. The `.git` folder is out of reach whatever its case and depth.
- Search: symbolic links are no longer followed. Looping links in a space blocked the indexing.
- Templates: a template that is a symbolic link to a file outside the space is ignored.

## 0.5.11 - 2026-12-12

- Command line for scripts: the Carnet program answers `carnet spaces`, `notes`, `tree`, `read`, `search`, `actions`, `tags`, `backlinks`, `create`, `write`, `append`, `journal`, `capture`, `folder`, `rename`, `move`, `delete`, `status` and `sync`, without opening a window, whether Carnet is running or not. The answers are in JSON, the text to write can come from standard input, and `carnet help` gives the list. The commands, their options, the JSON keys and the error messages are in English in both editions. No port is opened; the commands only touch the notes and folders of the spaces, and refuse an encrypted space whose key is missing. `carnet sync` does the same sync as Carnet, secret detection included, and stops on a conflict, which is settled in Carnet. The reference is in `docs/cli.md`.
- Sync: a lock per repository, shared between the app and the command line, prevents two syncs from overlapping.

## 0.5.10 - 2026-12-11

- Editor: a section folds with a click on the chevron that appears in front of its heading, or with Cmd+Option+R. The hidden content is replaced by "...". The View menu folds or unfolds all sections.
- Journal: a calendar (Cmd+Shift+J, or the button to the right of "Today's journal") opens or creates the note of another date, past or future. The days that already have a note are marked. A note created afterwards is filed at its date, even in a folder arranged by hand.
- Tables: a cell in which you type an already escaped pipe (`\|`) is no longer cut in two on saving.
- Editor: pasting an address over a text that ends with a backslash, or that contains already escaped brackets, gives a correct link.

## 0.5.9 - 2026-12-11

- Open actions: the text of an action is formatted as in the note. A link shows its label and opens with a click; bold, italic, strikethrough and code are rendered. The same goes for the excerpts in the backlinks panel, where links cannot be clicked.

## 0.5.8 - 2026-12-10

- Editor: right-clicking in the text of a note offers to insert a table or a diagram, to format the selection, and to cut, copy or paste. What is inserted goes where you clicked.
- Editor: a table or a diagram inserted from a menu no longer cuts the sentence where the cursor is; it is placed after the line.

## 0.5.7 - 2026-12-10

- English: the default spaces are called `work`, `personal` and `other`. Without a setting, meeting notes go to the space named "pro" or "work". Spaces already created do not change.
- Security: in a note exported as HTML or PDF, a `javascript:` or `data:` link written in the note can no longer be clicked. Only links to the web, to email or to a relative address are kept.
- Security: Git now only accepts the `https`, `ssh` and `file` transports, even if a repository received from someone asked for another.
- Security: the `p521` library, used by the encryption, moves to the version that fixes advisory RUSTSEC-2026-0662.
- Project rules: `docs/regles.md` describes the security and quality rules, checked by tests (`src/lib/regles.test.ts`), by clippy and by a GitHub workflow, "Contrôle", which also audits the dependencies. `SECURITY.md` says how to report a flaw.

## 0.5.6 - 2026-12-10

- English: Carnet is published in two editions, French and English, to download as you prefer (the files of the English edition end with `-en`). In English: the interface, the menus, the error messages, the built-in templates and the example space. The language can then be changed in the settings, with effect at the next launch, and each edition updates itself with the archive of its language. In English, meeting notes go to `Meetings` and the home note of a folder can be called `Home`. An English README accompanies the French one.
- New versions: on installation, the version is requested again from GitHub instead of being taken from what the interface had received.
- Spaces: a line icon can replace the initial in the badge of a space (space menu > "Space name and icon...").

## 0.5.5 - 2026-12-10

- New versions: at launch, Carnet asks GitHub whether a newer version exists and announces it at the bottom of the sidebar. On a Mac (Apple Silicon), one click downloads it, checks its fingerprint and signature, replaces the app and offers to restart. Elsewhere, the dialog opens the download page. Nothing is installed without your consent; the check can be turned off in the settings and can also be run from the Help menu.
- Example space: a user guide made of notes (writing, organizing, links, tags, actions, templates, tables, diagrams, sync, SSH key and tokens, encryption, sharing), with a small fictitious project. It opens from the Help menu, the palette or the welcome screen, and stays on the computer.
- Sidebar: a star shown when hovering a note adds it to the favorites or removes it, next to the pencil and the trash.
- Sidebar: the "Favorites" section can be collapsed, and its notes carry the note icon.
- Templates: seven more built-in templates (decision, release, one-on-one, post-mortem, procedure, project, weekly review).
- Tags, open actions and search: the views open on the displayed space instead of all spaces. The badge of pressing actions only counts the displayed space. "All spaces" can still be chosen in each view.

## 0.5.4 - 2026-12-10

- Windows: first port. Portable archive and installer, built and tested by GitHub Actions. PDF export and reading the Calendar are not there yet.
- Tables: code between backticks, bold, italic and strikethrough are formatted in the cells. The Markdown marks come back in the cell being edited.
- Templates: a built-in template opens in a tab like the others, instead of a preview window. At the first click, it is copied into the space.

## 0.5.3 - 2026-12-10

- Sidebar: notes and folders can be arranged by hand. Dragging an item between two others places it there; the order is kept in the settings of the space and follows the sync. "Sort alphabetically", by right-clicking a folder or the background of the sidebar, restores the usual order.
- Sidebar: the "Accueil" note of a folder is shown before the other notes, instead of being filed under the letter A.

## 0.5.2 - 2026-12-10

- Tables: the width of the columns is set by dragging the right edge of a header; a double-click gives the column its natural width back. The widths are kept on this Mac, without touching the Markdown.
- Tables: a word is no longer cut in two in a narrow column as long as it fits in the column.
- Mermaid diagrams: a long label without spaces (name of a table, of a view) is no longer cut in the middle.
- Recent notes: their update no longer restarts in a loop at each change of tab.

## 0.5.1 - 2026-12-10

- Templates: a click on a template opens it without creating a note (preview for a built-in template). On hover: create a note, rename, move to the trash.
- Sidebar: pencil and trash when hovering a note or a folder.
- Preview tabs: a note opened with a single click is shown in a tab with its title in italics, replaced by the next note. Clicking in the note, typing in it or double-clicking it keeps it open.
- Resizable sidebar: drag its right edge, double-click to go back to the original width.
- Right-click on a tab: close this tab, the others, those to the right or all of them, and show the note in the sidebar.
- Adding a space: in the repository that holds your spaces, the dialog no longer asks for a repository address. It shows which repository the space will follow.

## 0.5.0 - 2026-12-10

- Unlinked mentions: below the backlinks, the notes that write the title of the open note without a link, with a "Link" button.
- A link with a label written in a table (`[[note\|label]]`) is counted in the backlinks and follows the renaming of the note.
- Adding a space: when a repository already holds your spaces, the new one is offered there by default. It is synced with the others and appears on the other Macs, with no repository address to give; the dialog warns you if the chosen folder is outside the repository.
- Unlinked mentions: tags, paths, addresses, compound words and the labels of Markdown links are not taken for mentions.
- Templates shared by all spaces: a template kept in one space can be used in the others.
- Templates: a section of the sidebar lists them (click to create a note, pencil to edit), and the "New note" button offers a choice of template.

## 0.4.0 - 2026-12-10

- Several spaces in one repository: the repository declares its spaces (`.carnet/espaces.json`). Another Mac that clones it finds them all, with their names; a space added, renamed or removed on one Mac follows on the others.
- `[[note]]` links are also shown and opened in tables.

## 0.3.1 - 2026-12-10

- Deleting a shared note, or a folder that contains one, stops its sharing: the link and its images disappear from GitHub. If GitHub cannot be reached or the token is missing, Carnet reports it and the link stays listed so that it can be stopped.

## 0.3.0 - 2026-12-10

- The share link follows the note: a shared note is published again at each sync of the space, only if its text has changed. No link is created or recreated without an action from you, and secret detection still holds back the push.
- The images of the shared note are published in a second secret gist and shown in the note (PNG, JPEG, GIF, WebP, SVG, AVIF, BMP; 10 MB per image, 30 images at most). An image removed from the note leaves the link at the next update.

## 0.2.1 - 2026-12-10

- Share button at the top of the open note: "Share" creates the link, "Shared" shows that a link exists and opens what is needed to copy it, update it or stop it.

## 0.2.0 - 2026-12-09

- Sharing a note by link: File > "Share by link..." publishes the note in a secret GitHub gist, gives its address, and lets you update it or stop sharing. GitHub token limited to the "gist" scope, kept in the Keychain. A note that contains a detected secret is not published.

## 0.1.1 - 2026-12-09

- Encrypted space: a `.gitignore` placed in a subfolder no longer blocks the push.
- Several spaces in one repository: a space can be a folder of a Carnet repository (recognized by its `.carnet` folder). It syncs with that repository, shares its encryption and its key, and keeps its own history and conflicts. Before, the sync failed.
- `carnet deverrouiller <folder>`: an installation script can hand over the key of an encrypted space that is already cloned, read from standard input, without opening the app.

- README rewritten to present the app; the detailed user guide moves to `docs/guide.md`.
- MIT license.
- Step-by-step guide to sync across several Macs (`docs/synchronisation.md`).

## 0.1.0 - 2026-12-09

### Markdown export and fixes

- File > "Export as Markdown...": a standalone `.md` file, with internal links replaced by their text and the images of the space included.
- A note opens at the top, and each tab finds its scroll position when you come back to it.
- A note that is only read is no longer rewritten: its tables are only realigned if it was changed.

### Renaming a space

- Space menu > "Rename this space...": only the displayed name changes, the folder and the remote repository stay the same. `[[old name:Title]]` links are fixed in all spaces, and meeting notes keep going to the space that was called "pro".

### Writing comfort and robustness

- Find and replace in the note (Cmd+F), in French.
- Format menu: bold, italic, code, strikethrough, checkbox (Cmd+Enter).
- Note outline (Cmd+Shift+O) to go to a heading.
- Tabs from the keyboard (Ctrl+Tab, Cmd+1 to Cmd+9), reopened at the next launch.
- Sidebar that can be hidden (Cmd+Option+S), display size (Cmd+Plus, Cmd+Minus, Cmd+0), favorites star in the breadcrumb.
- Help > "Keyboard shortcuts".
- An open dialog keeps the keyboard: typing no longer goes to the note behind it. A menu command closes the palette.
- Fixes: a file name that is too long is refused with a clear message; damaged settings of a space are reported instead of being overwritten; an unreadable configuration is set aside with a warning; a note that is not UTF-8 text is explained in French; links between spaces are resolved by identifier before name.
- Clearer sync messages: Git lock left by an abrupt stop, full disk, file over 100 MB, protected branch, access denied, certificate, unrelated histories.
- Set of robustness tests (`src-tauri/tests/robustesse.rs`).

### Ease of use, batch C

- Actions: badge for the actions due today or overdue, "Today and overdue" filter, macOS notification in the morning (can be turned off).
- Attachments: any file dragged into a note is copied into `assets/` and linked; a click opens it, unless it is executable (it is then shown in the Finder).
- Pasting an address over a selection turns it into a Markdown link.
- Links between spaces: `[[space:Title]]`, with autocompletion and backlinks.

### Ease of use, batch B

- Settings (Cmd+,): sync delay, global shortcut for the meeting note (taken into account right away), space for meetings.
- Launch at login: Carnet starts without a window and stays in the menu bar, quick capture is always available. Closing the window hides it.
- Favorites: notes pinned at the top of the sidebar, per space, synced with it.
- Rename the open note from the editor (F2, double-click on the title, File menu).
- Renaming or moving a folder fixes the `[[Folder/Title]]` links.

### Ease of use, batch A

- Local versions: the state of the space enters the history after one minute without a change, without a push. The history of a note has closely spaced steps.
- Moving through the notes: previous and next note (Cmd+Option+Left and Right), as in a browser.
- Palette: before you type anything, the recently opened notes are offered first.
- Secrets reported as you type: the line is highlighted in the editor before any sync.

### Milestone 10: note history and exports

- History of a note (Cmd+Shift+H): list of versions, side-by-side comparison with the current note, restoring without losing the replaced text. Renames are followed, encrypted spaces are supported.
- Export of a note as a standalone HTML page: styles, images and Mermaid diagrams included in the file.
- Export of a note as PDF, paginated by the macOS printing system.
- Discreet confirmation message after an export or a restore.

### Milestone 9: per-space encryption

- Optional encryption of a space with age: notes stay unencrypted on the Mac, their content is encrypted in the Git repository and on GitHub.
- Git clean and smudge filters provided by the app itself, a merge driver that keeps line-by-line merging, readable differences in a terminal.
- Key created on the Mac and kept in the macOS Keychain; it can be shown, copied and exported to a file to back it up.
- Encrypted space opened on another Mac: "Space locked" state and import of the key.
- Check before each push: nothing readable leaves, a commit made without the filter is encrypted again.
- Warning when turning encryption on if notes have already been sent unencrypted.

### Milestone 8: internal links, tags and templates

- Internal links `[[note]]` with autocompletion, creation of the missing note on click, and a backlinks panel.
- Links follow the renaming and the moving of a note.
- Tags in the text (`#tag`) and in the header, autocompletion, view by tag.
- Templates per space in `.carnet/modeles/`, default template per folder, built-in templates: simple note, meeting, incident, journal.

### Milestone 7: navigation and capture

- Command palette (Cmd+K): open, create and move a note, switch space, run a command.
- Full-text search (Cmd+Shift+F) in all spaces or a single one, with excerpts and opening at the line.
- Daily journal (Cmd+J) in `Journal/YYYY/YYYY-MM-DD.md`.
- Quick capture from the macOS menu bar, added to `Inbox.md` of the chosen space.

### Milestone 6: meeting notes and open actions

- Meeting note prefilled from the macOS Calendar, with a global shortcut (Cmd+Shift+M, adjustable).
- Meeting note template, Teams link of the invitation, link to the previous meeting with the same title.
- "Open actions" view over all spaces, filterable by space, person and due date.
- Email summary: a draft with decisions and actions, opened in the mail app or copied.
- Fix: the web links of notes did not open, for lack of a permission in the configuration.

### Milestone 5: Git sync and secret detection

- Each space is a Git repository: fetch at launch, automatic commit and push after 5 minutes of inactivity and on closing.
- Status indicator in the title bar, sync on demand (Cmd+Shift+S).
- Conflicts shown side by side, with the choice of keeping one version or both, without ever overwriting anything.
- Assistant to add a space with a remote repository: cloning, or linking an existing folder.
- Authentication through the SSH agent or through a GitHub token kept in the Keychain.
- Secret detection before each commit, giving the note and the line, with the option to ignore.
- Quitting (Cmd+Q) now saves the notes in progress before closing.

### Milestone 4: Mermaid diagrams

- Live rendering of `mermaid` blocks, with a switch between the source and the diagram.
- Readable error message for an invalid syntax, with no effect on the rest of the note.
- Export of diagrams as SVG and PNG.
- Templates: flowchart, sequence, Gantt, entities and relationships, states.
- Diagrams matched to the light or dark theme.
- System dialogs in French.
- Fix: clicks and arrow keys landed one line too low below a level 1 heading.

### Interface and images

- New look: integrated title bar, space switcher with a colored badge, icons in the folder tree and the tabs, breadcrumb, status bar (words, characters, saving), fuller welcome and empty screens.
- Refined rendering of notes: headings, quotes, checkboxes, inline code, tables.
- Drag and drop of images from the Finder into a note.

### Milestone 3: tables

- Visual editing of Markdown tables: keyboard navigation, adding rows with Tab or Enter.
- Context menu: insert, move and delete rows and columns, column alignment.
- Sorting by column from the header.
- Smart paste from Excel, Outlook, Teams or the web (HTML or tabulated text).
- "Insert a table" command with a choice of dimensions.
- Markdown source realigned at each change and on saving.

### Milestone 2: live preview editor

- In-place rendering of headings, bold, italic, strikethrough, inline code, lists, quotes, rules and links; the syntax comes back on the active line.
- Clickable checkboxes.
- Clickable links to the browser or to another note of the space.
- Highlighted code blocks (SQL, PowerShell, Bash, Python, JSON, YAML, TOML, Dockerfile, diff) with a copy button.
- Images shown in the note; a pasted screenshot is saved in `assets/` with a timestamped name.
- YAML front matter recognized.

### Milestone 1: skeleton, spaces and folder tree

- Tauri 2 app with a Svelte 5 interface and a CodeMirror 6 editor (raw Markdown for now).
- Spaces: creation of the default spaces, adding an existing or new folder, removal, switcher.
- Folder tree: creation, renaming, moving by drag and drop, moving to the macOS trash.
- Tabs of open notes, automatic saving with atomic writes.
- Reloading of notes changed outside Carnet.
- Menu bar in French, light or dark theme following the macOS setting.
