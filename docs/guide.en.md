# Carnet guide

[Français](guide.md) | **English**

Complete user guide, followed by notes for anyone who wants to build or change the app. The general presentation is in the [README](../README.en.md).

## Using Carnet

A **space** is a folder of notes (for example `~/Carnet/work`). At first launch, Carnet offers to create the spaces `work`, `personal` and `other` in `~/Carnet`, or to choose an existing folder.

- The name of the space, at the top of the sidebar, opens a menu to switch space, add one or remove the current space from the list (the files stay on the disk).
- The breadcrumb above the note shows where it is; the bottom bar gives the number of words and the saving status.
- Click a note to open it in a tab, click a folder to expand it. When hovering a row, a pencil renames it and a trash can deletes it (with a confirmation).
- The tree shows the folders, then the notes in alphabetical order. A note named "Home" (or "Accueil") comes before the other notes of its folder.
- To arrange things your own way, drag a note or a folder between two others: a line shows where the item will land. Dropped in the middle of a folder, it goes into it. The chosen order is written in `.carnet/reglages.json`: it follows the space to your other Macs. A note created afterwards goes after the arranged items. Right-click a folder, or the background of the sidebar for the root, then "Sort alphabetically" restores the usual order.
- Right-click in the tree: new note, new folder, rename, move to trash.
- Drag and drop a note or a folder to move it, including to the root.
- Notes are saved automatically after a short pause in typing, when switching tabs and on closing.
- A note changed in another editor is reloaded automatically as long as it has no pending change in Carnet.

### Example space

The Help menu > "Example space" (or the palette, or the link on the welcome screen) opens a space that serves as a user guide: one note per feature, each with a few "Try it" boxes, and a small fictitious project whose notes are linked to each other.

- It is written in `~/Carnet-example`, next to your notes and never in their repository. It has no remote repository: nothing leaves it.
- The dates of the example actions are computed on the day it is created.
- You can change it freely, then remove it from the list with the space menu. As long as the folder exists, the command reopens it as you left it; delete the folder to start again from a fresh example.

### Importing an Obsidian vault

"Import an Obsidian vault..." (space name menu, palette, or welcome screen) copies a vault into a new space. The vault is only read: it stays as it is, and Obsidian can go on using it.

- **Kept unchanged**: the text, `[[note]]` links, tags, the YAML header, modification dates.
- **Images and files**: `![[image.png]]` becomes a Markdown image, `![[document.pdf]]` a link to the file. Sizes (`|300`) are removed. A folder that contains no note is placed in an `assets` folder, and the addresses follow.
- **Embedded notes**: `![[note]]` becomes the link `[[note]]`, since Carnet does not show a note inside another.
- **Daily notes**: those named `YYYY-MM-DD`, in the folder set in Obsidian (the root if there is no setting), go to the journal. Other date formats stay where they are.
- **Templates**: those of Obsidian's Templates plugin become templates of the space, with their variables (`{{title}}`, `{{date}}`, `{{time}}`). Those of Templater are not converted.
- **Left as they are in the text**: callouts `> [!note]`, highlights `==text==`, comments `%%text%%`, Dataview queries. `.canvas` and `.base` files are copied, but Carnet does not open them.
- **Not copied**: hidden files (including `.obsidian`, the trash and the Git history) and symbolic links.

A report is shown at the end, with the list of images missing from the vault. If the import fails, the copy that was started is removed.

This is a one-time copy, not a sync: what you change in Obsidian afterwards does not reach Carnet, nor the other way round.

### Editor

Markdown is rendered in place: headings, bold, italic, strikethrough, inline code, lists, quotes, rules, links and images. The syntax of an element comes back as soon as the cursor reaches its line. The file remains standard Markdown, nothing is added.

- **Checkboxes**: `- [ ] task` shows a clickable box.
- **Links**: a click opens the link (browser for `http`, `https` and `mailto`, new tab for an `.md` note of the space). On the line being edited, a click places the cursor and Cmd+click opens the link.
- **Code blocks**: highlighting for SQL (T-SQL by default, `postgres`, `mysql`, `plsql`), PowerShell, Bash, Python, JSON, YAML, TOML, Dockerfile and diff. The "Copy" button appears when hovering the first line of the block.
- **Images**: dragging an image from the Finder copies it into `assets/` under its original name and inserts the link where it was dropped. Pasting a screenshot saves it in the `assets/` folder next to the note, under a timestamped name (`capture-YYYYMMDD-HHMMSS.png`), and inserts the link. Only the local images of the space are shown; a remote image remains a link.
- **Attachments**: dragging any other file (SQL script, PDF, archive, 50 MB at most) also copies it into `assets/` and inserts a link `[name](assets/name)`. A click opens it in its usual app; a file that macOS would execute (script, app, executable file) is only shown in the Finder.
- **Pasting a link**: pasting an `https://...` or `mailto:...` address over selected text turns it into a Markdown link.
- **Front matter**: the YAML header between `---` is recognized and shown in a subdued style.
- **Formatting**: Format menu, or Cmd+B (bold), Cmd+I (italic), Cmd+E (code), Cmd+Shift+X (strikethrough). The same shortcut removes the formatting. Without a selection, the marks are placed around the cursor.
- **Checkbox from the keyboard**: Cmd+Enter checks or unchecks the box of the line, or creates one if the line has none.
- **Find in the note**: Cmd+F opens the search at the top of the note, with replace, match case, whole word and regular expression. Cmd+G goes to the next match.
- **Note outline**: Cmd+Shift+O lists the headings of the note in order; Enter goes there.
- **Folding a section**: a chevron appears in front of a heading on hover; a click hides what follows, up to the next heading of the same or a higher level, and leaves "..." in its place. A click on the chevron or on "..." shows it again. Cmd+Option+R does the same for the section under the cursor; the View menu folds or unfolds all sections. Nothing is written in the note: the folding applies to the open tab and is forgotten when it is closed. A section unfolds by itself when you reach it through a search, a link or the outline.
- **Collapsible block**: a `<details>` block, with its title in `<summary>`, is shown as a closed card; a click on the title shows or hides its content, which stays Markdown. Handy for quiz answers. Each tag goes on its own line, with an empty line after `<summary>` and before `</details>`; the palette offers "Insert a collapsible block". `<details open>` is shown open. The tags come back when the cursor is on their line. Nothing is written to the note: the next time it opens, the blocks are closed again. The View menu, which folds or unfolds all sections, also closes or opens all blocks. The HTML export keeps collapsible blocks, the PDF export prints them open. GitHub and documentation sites show these tags the same way.
- **Tabs**: Ctrl+Tab and Ctrl+Shift+Tab go from one tab to the next, Cmd+1 to Cmd+8 go to a given tab, Cmd+9 to the last one. A note opened with a single click is shown in a preview tab, with its title in italics: the next note takes its place. Clicking in the note, typing in it, or double-clicking the note or its tab keeps it open. Open tabs are found again at the next launch. Right-clicking a tab offers to close it, to close the others, those to the right or all of them, and to show the note in the sidebar.
- **Display**: Cmd+Option+S hides or shows the sidebar. Drag its right edge to change its width; a double-click on it goes back to the original width. Cmd+Plus, Cmd+Minus and Cmd+0 set the display size.
- **Unreadable note**: an `.md` file that is not UTF-8 text is not opened, and is never changed.

### Tables

A Markdown table is shown as an editable grid. Each change rewrites the source, with aligned columns.

- **Typing**: click in a cell, Tab and Shift+Tab to go from one cell to another. Tab in the last cell adds a row. Enter at the end of a row inserts a row below; elsewhere, Enter goes down one row. The up and down arrows change row, Escape leaves the table.
- **Right-click**: insert, move or delete a row or a column, align the column left, center or right, delete the table.
- **Sorting**: the arrow that appears when hovering a header sorts the column, then reverses the order. Numbers are sorted as numbers, empty cells stay at the bottom.
- **Pasting**: a table copied from Excel, Outlook, Teams or a web page becomes a Markdown table. The first row is used as the header. In a code block, the text is pasted as it is.
- **Inserting**: Insert menu > Table (Cmd+Option+T), or right-click in the text of the note then "Table...", with the number of rows and columns.
- **Column width**: drag the right edge of a header; a double-click on this edge gives the column its natural width back. The widths are kept on this Mac, per note and per table (recognized by its headers): they are not written in the Markdown and so do not follow the note to another Mac.
- A table written by hand or coming from another editor is realigned on saving.

In a cell, `[[note]]` links, code between backticks, bold, italic and strikethrough are formatted; the Markdown marks come back in the cell you are typing in.

Known limits: Markdown links `[text](address)` and images remain plain text in cells, and a table nested in a list remains raw Markdown.

### Mermaid diagrams

A ```` ```mermaid ```` block is replaced by its diagram.

- **Source and rendering**: when hovering the diagram, "Show the source" places the cursor in the block (double-clicking the diagram does the same). The source is then shown above the diagram, which is redrawn as you type. "Hide the source", or simply moving the cursor out of the block, goes back to the diagram alone.
- **Errors**: an invalid syntax shows a message with the line number. The last valid diagram remains visible, faded, and the rest of the note is not affected.
- **Export**: the "SVG" and "PNG" buttons save the diagram where you choose. The PNG is in double resolution, on the background of the current theme.
- **Templates**: Insert menu > Diagram (flowchart, sequence, Gantt, entities and relationships, states).
- Diagrams follow the light or dark theme of macOS.

Labels are rendered as plain SVG text, so that exports open everywhere; HTML in labels is not supported.

Known limit: moving a note does not move its images yet.

Only folders and `.md` files are shown. Hidden items and `assets` folders are not displayed.

### Git sync

Each space is a local Git repository, with or without a remote repository. Carnet uses the `git` of the system.

- **Automatic**: at launch, each space fetches the remote repository (rebase). After 5 minutes without a change, and on closing, changes are saved in a commit and then pushed. The commit message is in French in both languages: `notes: mise à jour du YYYY-MM-DD HH:MM`. The delay is set in the settings (Cmd+,).
- **On demand**: File menu > Sync now (Cmd+Shift+S), or a click on the indicator.
- **Indicator**, at the top right: up to date, local changes, syncing, error, conflict, push blocked by a secret, or "Saved on this Mac" when the space has no remote repository. Hovering gives the details, right-clicking the other actions.
- **Remote repository**: File menu > Remote repository, or the "Remote repository" field of the assistant that adds a space. With an address, the assistant clones the repository if the folder is empty; otherwise it links the existing folder to the repository and merges the notes from both sides.
- **Authentication**: an SSH address (`git@github.com:account/notes.git`) goes through your keys and the SSH agent. An `https://` address can use a GitHub token, entered in the dialog and kept in the macOS Keychain; Carnet does not write it to any file.
- **Conflicts**: when a note has changed here and in the remote repository, nothing is overwritten. The two versions are shown side by side, with the differences highlighted, and you keep the one from this Mac, the one from the repository, or both (the version from this Mac is then kept in a copy named "note (version locale date)"). Until you choose, the note stays as it was on this Mac. "Cancel the sync" goes back to the state before.

If several commits were waiting to be pushed when a conflict occurs, they are grouped into one so that the question is only asked once.

A folder located in the Git repository of another project is not synced: Carnet does not touch that repository.

Known limits: no periodic fetch during a session (only at launch and at each push); an app launched from the Finder does not see an SSH agent defined only in the configuration of the shell (in that case, declare it with `IdentityAgent` in `~/.ssh/config`).

To set up a second Mac step by step, see [Syncing across several Macs](synchronisation.en.md).

### Secret detection

Before each commit, the files added or changed are examined: GitHub tokens, AWS and Azure keys, private keys, SQL Server connection strings with a password, passwords and API keys written in plain text. If a secret is found, nothing is saved in the history or sent, and a dialog gives the note and the line.

- As you type, a line that contains a secret is highlighted in red in the editor, with the rule in a tooltip: no need to wait for the sync to see it.
- "Open the note" places the cursor on the line concerned.
- "Ignore this secret" accepts it for good. Only a fingerprint is recorded, in `.carnet/secrets-ignores.json`, never the value.

A password is only reported if it looks like one (at least 8 characters, letters mixed with digits or symbols): "password: unchanged" does not block anything.

### Encrypting a space

File > "Space encryption..." (also in the palette and by right-clicking the sync indicator) encrypts a space with [age](https://age-encryption.org). On this Mac, nothing changes: notes remain readable Markdown files. In the Git repository, and therefore on GitHub, the content of the notes and images is encrypted. A padlock appears in the sync indicator.

What remains visible on the remote repository: the names of files and folders, the dates and messages of commits, the approximate size of files, and three unencrypted files (`.gitattributes`, `.gitignore`, and `.carnet/chiffrement.json`, which contains the public key).

**The key.** It is created on this Mac and kept in the macOS Keychain (item `app.carnet.chiffrement`), never in a file of the space. The same dialog lets you show it, copy it or save it to a file. Back it up as soon as you turn encryption on, for example in a password manager: without it, the copy of your notes on GitHub cannot be read and no other Mac can open the space. The exported file is not protected by a password.

**On another Mac.** Add the space from its remote repository. Carnet reports it as "Space locked" and asks for the key (pasted, or read from the exported file). As long as it is missing, the notes cannot be read and nothing is synced.

**From a script.** To prepare a Mac without opening the app, clone the repository with `git`, then give the key on standard input: `/Applications/Carnet.app/Contents/MacOS/carnet deverrouiller ~/Carnet`. The key is checked, kept in the Keychain, and the notes are made readable again. It is never passed as an argument.

**Without Carnet.** The files of the repository are ordinary age files. With the `age` tool (version 1.3 or later, for post-quantum keys) and the exported key file: `age -d -i cle-carnet.txt note.md`.

**Turning it on for a space that is already synced.** If nothing has been sent yet, the history starts again from an encrypted commit; the earlier unencrypted versions stay on this Mac under the reference `refs/carnet/avant-chiffrement`, which is never sent. If notes have already been sent unencrypted, Carnet warns you and asks for confirmation: only future versions are encrypted, the earlier ones remain readable in the history of the remote repository. For a fully encrypted history, start again from an empty remote repository.

**How it works.** Git filters (clean and smudge, like git-crypt), rather than an encrypted mirror repository: a single repository, a normal history per file, and Git itself guarantees that what enters the repository goes through the encryption. The filter is the app itself (`carnet filtre`), there is nothing else to install. Carnet also writes it in the configuration of the repository, so that `git` in a terminal encrypts, decrypts and shows readable differences.

- Each file is encrypted for a hybrid age key that resists quantum computers (ML-KEM-768 and X25519).
- age never produces the same ciphertext twice. So that an unchanged note does not look modified, Carnet remembers in `.git/carnet/chiffres` which Git object matches which content (fingerprints only, no content).
- When two Macs change different passages of the same note, they are merged line by line: a merge driver decrypts, merges and encrypts again. Real conflicts go through the usual dialog.
- Before each push, Carnet checks that everything leaving is encrypted. A commit made by hand without the filter is redone encrypted; failing that, the push is refused.
- An empty note stays empty in the repository: there is nothing to encrypt, and its size already showed it was empty. Git treats an empty file as modified when its version in the repository is not empty, and would then refuse to pull what another Mac wrote in it. Empty notes encrypted by a version before 0.7.2 are replaced at the next sync.

Limits:

- Encryption cannot be turned off from Carnet.
- The key is stored in the Keychain by the macOS `security` tool. It can therefore be read by the programs running in your session without asking for confirmation, as the unencrypted notes on the disk already can. This choice avoids an authorization request at each new version of the app, which is signed ad hoc.
- Secret detection still examines the unencrypted notes before each commit.

### Meeting notes

Cmd+Shift+M, even when Carnet is in the background, or File menu > Meeting note.

- Carnet reads from the macOS Calendar (where your Exchange or Outlook account is set up) the meeting in progress and those starting within the hour. Only one: the note is created right away. Several: you choose. None: the note is blank.
- The note is created in `Meetings/YYYY-MM-DD - <title>.md`, with the date, the time and the participants in the header, the Teams link of the invitation, and the sections Agenda, Notes, Decisions, Actions. Using the shortcut again for the same meeting reopens the existing note.
- If a note with the same title exists at an earlier date, a "Previous meeting" link leads to it.
- **Space**: the space named "work" (or "pro"), otherwise the displayed space. The settings (Cmd+,) let you choose another one.
- **Shortcut**: it can be changed or removed in the settings (Cmd+,), with immediate effect. Note that Cmd+Shift+M is also the microphone shortcut in Teams; as long as Carnet is open, Carnet receives it.
- **Template**: a `.carnet/modeles/meeting.md` file in the space replaces the built-in template. Variables, in French in both languages: `{{date}}`, `{{heure}}` (time), `{{titre}}` (title), `{{participants}}`, `{{lien_teams}}` (Teams link), `{{precedente}}` (previous meeting). A line whose Teams link or previous meeting is empty disappears.
- **Access to Calendar**: macOS asks for it at first use. If you refuse, the note is blank; access can be restored in System Settings > Privacy & Security > Calendars. Carnet only reads, and only the events of the moment.

### Open actions

An action is written `- [ ] @person task (YYYY-MM-DD)`; the person and the due date are optional.

The "Open actions" view (sidebar, or Cmd+Shift+A) gathers the unchecked boxes of the displayed space (or of all spaces, with the menu at the top right), from the nearest due date to the furthest, with the overdue ones highlighted. It can be filtered by space, by person and by due date. A click on an action opens its note at the right line. Boxes written in a code block or in the header do not count.

The red badge next to "Open actions" counts what is due today or overdue; the view then opens on the "Today and overdue" filter. Each morning from 8 a.m. (or at the first launch of the day), a macOS notification gives this number. It can be turned off in the settings. macOS may ask you to allow notifications from Carnet.

### Email summary

On a meeting note, the "Email summary" button (or File menu > Email summary, for any note) prepares a draft: subject, decisions, actions with their due dates. The text can still be edited, then opens in the default mail app or is copied to the clipboard. Carnet sends nothing, and the recipients are for you to add.

### Command palette

Cmd+K opens the palette: type a few letters, arrows to choose, Enter to confirm, Escape to close.

- **Open a note** from any space, by its title, its folder or its space. Accents and capitals do not matter.
- **Recent notes**: before you type anything, the last notes opened are at the top of the list. Cmd+Option+Left and Right go back to the previous note or on to the next one.
- **Create**: the last line offers to create a note named after the text typed, in the current folder.
- **Move**: "Move the note to..." lists the folders of the space of the open note.
- **Switch space** and run the commands of the menus (journal, meeting note, sync, search, quick capture...).

### Search

Cmd+Shift+F, or "Search" in the sidebar. The search covers the text and the path of all notes, in the displayed space first, or in all spaces with the menu of the search.

- All the words typed must be in the note. Quotation marks search for an exact phrase.
- Accents and capitals do not matter, and a fragment is enough: `sys.datab` finds `sys.databases`.
- Each result shows up to three lines, with the words found highlighted. A click on a line opens the note at that place.

The index is built in memory at launch and follows the changes, including those made outside Carnet. Nothing is written to the disk.

### Daily journal

Cmd+J, or "Today's journal" in the sidebar, opens today's note in the displayed space: `Journal/YYYY/YYYY-MM-DD.md`, created if needed with the date as its title.

For another date, past or future: Cmd+Shift+J, or the small calendar to the right of "Today's journal". A dot marks the days that already have a note; a click on a day opens its note, created if needed in the same place as the others. The arrows change the day, Page Up and Page Down the month, Enter confirms. Journal notes are sorted by date in the sidebar, including those created afterwards.

A `.carnet/modeles/journal.md` file in the space replaces this template (variables `{{titre}}`, `{{date}}`, `{{heure}}`).

### Quick capture

A notebook icon is present in the macOS menu bar as long as Carnet is open. To have it there at all times, tick "Launch Carnet at login" in the settings.

- A click opens a small input window. Cmd+Enter adds the text at the end of `Inbox.md` in the chosen space, dated, as a bullet. Escape or a click elsewhere closes the window; the text in progress is kept.
- The chosen space is remembered for the next time.
- Right-clicking the icon also offers the meeting note, opening Carnet and quitting.

### Settings

Carnet menu > "Settings..." (Cmd+,):

- the delay without a change before the automatic sync;
- the global shortcut of the meeting note (click "Change" then type the shortcut);
- the space that receives meeting notes;
- the check for new versions at launch;
- launching at login. Carnet then starts without a window and stays in the menu bar. Closing the window only hides it, after saving and pushing; a click on the Dock icon reopens it, Cmd+Q quits. For this, Carnet installs a launch agent in `~/Library/LaunchAgents/app.carnet.bureau.plist`, removed when the box is unticked. macOS may report that a background item was added.

### Language

Carnet includes both French and English: interface, menus, error messages, built-in templates and example space. At first launch, it takes the language of the system, or English if the system is in neither French nor English. The Carnet > Language menu and the settings (Cmd+,) let you choose "Français", "English" or "System language". The change is immediate: Carnet saves the open notes and reloads the window.

- Up to 0.5.13, Carnet was published in two versions, one per language. When moving to the single version, Carnet keeps the language chosen in the settings; without a choice, it recognizes it from the default spaces or the example space, and otherwise follows the system.
- In English, the default spaces are called `work`, `personal` and `other` instead of `pro`, `perso` and `autres`. Spaces already created keep their name.
- macOS dialogs, such as choosing a folder, follow the language of the system.
- Notes are never translated: only the texts of the app change.
- The built-in templates have one name per language ("réunion" and "meeting", for example). A template you have changed stays as it is in its space.
- In English, meeting notes go to the `Meetings` folder. If the space already has a `Réunions` folder and no `Meetings` folder, Carnet keeps filing the notes there, and vice versa.
- The English example space is kept in `~/Carnet-example`, next to the French one (`~/Carnet-exemple`).

### New versions

At launch, Carnet asks GitHub which version is the latest published. If there is a newer one, "Version X available" appears at the bottom of the sidebar. The Help menu > "Check for a new version..." does the same check on demand.

- **On an Apple Silicon Mac**: "Install" downloads the archive from the releases page of the repository, compares its SHA-256 fingerprint with the one GitHub announces, checks the signature and the version number of the app received, then puts it in place of the one that is running. "Restart Carnet" saves the notes, sends what is pending, quits and opens the new version. "Later" changes nothing.
- **On Linux with the AppImage, on Windows with the portable version**: "Install" downloads the new file the same way, compares its fingerprint, then puts it in place of the one that is running. These files carry no signature or version number to read: the fingerprint announced by GitHub is what counts. "Restart Carnet" opens the new version once the old one has stopped. On Windows, the old program is kept next to it as `Carnet.ancienne` until the next launch.
- **Elsewhere** (`.deb` package, installed Windows version, Intel Macs): the dialog opens the download page.
- Nothing is installed without a click. The request to GitHub carries no token and no data from your notes. The "Check for new versions at launch" box in the settings removes it.
- Limit: the app is signed ad hoc, without a signing key of its own. The authenticity of a version therefore rests on GitHub (https connection, account that publishes). macOS may ask again for some permissions after an update.
- If Carnet is not allowed to write in the folder of the app, the installation is refused with a message and nothing is changed.

### Favorites

The star that appears when hovering a note in the sidebar (or right-click > "Add to favorites", the palette, the File menu) pins it at the top of the sidebar. Favorites are specific to each space and kept in `.carnet/reglages.json`: they follow the space to your other Macs, and follow renames.

### Name and icon of a space

Space switcher > "Space name and icon...". An icon, chosen from about twenty line drawings, replaces the initial in the badge of the space; the first box restores the initial. In a repository that contains several spaces, the icon is recorded with their list and so follows to your other computers.

As for the name, only the displayed name changes: the folder on the disk and the remote repository stay the same. `[[old name:Title]]` links are fixed in all spaces. If the space was called "pro", meeting notes keep going there.

### Renaming

F2 renames the item selected in the tree. In the editor, F2 (or a double-click on the title above the note, or File > "Rename note...") renames the open note. The `[[...]]` links of the other notes follow, including `[[Folder/Title]]` links when a folder is renamed or moved.

### Internal links and backlinks

- `[[Title of the note]]` creates a link to a note of the same space. `[[Title|displayed text]]` changes the text, `[[Folder/Title]]` gives the folder when two notes have the same title. Case and accents do not matter.
- `[[space:Title]]` refers to a note of another space, given by its name or its identifier (for example `[[personal:Shopping]]`). Autocompletion also offers these notes, and they appear in the backlinks of the note they point to. Limit: renaming a note does not fix the links written in another space.
- Typing `[[` offers the notes of the space; Enter completes the link.
- A click follows the link (Cmd+click on the line being edited). If the note does not exist, the link is dotted and a click creates the note next to the current one.
- **Backlinks**: the bottom of the window shows how many notes mention the open note. A click on this counter (or Cmd+Shift+B) opens the list, with the line of each mention.
- **Unlinked mentions**: below the backlinks, the lines of the other notes of the space that write the title of the open note without a link (ignoring case and accents, outside code blocks and addresses). "Link" turns the mention into a `[[...]]` link in the note that mentions it. Titles of fewer than three characters are not searched.
- Renaming or moving a note updates the links that refer to it. Renaming or moving a folder updates the links written with that folder (`[[Folder/Title]]`).

These links remain ordinary text elsewhere: GitHub shows them as they are, between brackets.

### Tags

A tag is written `#project` in the text (or `#project/alpha` for a subtag), or in the header of the note: `tags: [project, prod]`. Typing `#` followed by a letter offers the tags already in use.

The "Tags" view (sidebar, or Cmd+Shift+T) lists the tags of the displayed space, with the number of notes; the menu at the top right switches to another space or to all spaces; choosing a tag shows its notes, subtags included. A click on a tag in a note opens this view.

### Templates

Templates are Markdown files kept in `.carnet/modeles/` of a space, and they can be used in all spaces. If two spaces have a template with the same name, the one of the displayed space wins, then the first in the order of the spaces. A template you create is kept in the displayed space; it can be edited and deleted from any of them. Eleven are built in: simple note, meeting, incident, journal, decision, release, one-on-one, post-mortem, procedure, project, weekly review.

- **"Templates" section**: at the bottom of the sidebar, the list of templates, shared by all spaces. A click on a template opens it in a tab to read or edit it, without creating a note. A built-in template has no file until it has been opened: at the first click, it is copied into `.carnet/modeles/` of the space, where it is edited like the others. When hovering a row: create a note from this template, rename it (pencil), move it to the trash. Renaming a template keeps it as the default template of the folders that used it. The "+" of the title creates a template.
- **Creating from a template**: the arrow next to the "New note" button, right-clicking a folder ("New note from a template..."), the File menu or the palette.
- **Default template of a folder**: right-click the folder, "Default template...". Every note created in this folder or its subfolders gets it (for example the incident template for `Incidents/`). The palette also offers "Default template of the space...". These choices are recorded in `.carnet/reglages.json`, so they are synced with the space.
- **Editing or creating a template**: "Edit a template..." in the palette. A built-in template is first copied into the space; typing a new name creates a template.
- **Variables**, in French in both languages: `{{titre}}` (title), `{{date}}`, `{{heure}}` (time), and for meeting notes `{{participants}}`, `{{lien_teams}}` (Teams link), `{{precedente}}` (previous meeting). A line whose Teams link or previous meeting is empty disappears.

### History of a note

File > "Note history..." (Cmd+Shift+H, or the palette) lists the saved versions of the open note, from the most recent to the oldest. A local version is saved after one minute without a change, without sending anything, and at each sync of the space.

- A click on a version, or the up and down arrows, compares it with the current note: the two texts are side by side, and the lines that differ are highlighted.
- "Restore this version" replaces the text of the note. The current text is first saved in the history: it can be recovered in the same way.
- The history follows the note when it has been renamed or moved.
- In an encrypted space, versions are decrypted when read. The versions from before encryption was turned on can still be viewed on the Mac where it was turned on.

### HTML, PDF and Markdown export

File > "Export as HTML...", "Export as PDF..." and "Export as Markdown..." (also in the palette) export the open note where you choose.

- **HTML**: a single standalone file. The styles, the images of the space and the Mermaid diagrams (as SVG) are included; it opens in any browser, without Carnet and without a network.
- **PDF**: the same rendering, laid out in A4 pages by the macOS printing system.
- **Markdown**: a single `.md` file readable outside Carnet. `[[...]]` links become their text and the images of the space are included in the file; the YAML header, the code and the Mermaid diagrams stay as they are.
- In HTML and PDF, the YAML header is not exported. Internal links appear as their label. Remote images remain links to their address.
- HTML written in a note is exported as text, never interpreted: a note cannot slip a script into the file produced.
- Diagrams are rendered in the light theme, whatever the theme of the app.

### Sharing by link

The "Share" button, at the top right of the open note (or File > "Share by link...", or the palette), publishes a copy of the open note in a secret gist of your GitHub account and gives you its address. GitHub shows it formatted: headings, tables, checkboxes, code, Mermaid diagrams.

- **Knowing whether a note is shared**: the button becomes "Shared", in color. A click opens the dialog that copies the link, updates it or stops sharing.
- **Who can read it**: anyone who has the address, without a GitHub account. A secret gist is not listed, but it is not private.
- **What is sent**: the text of the note, unencrypted, outside the encryption of the space. `[[...]]` links become their text. The images of the note are published in a second secret gist, kept apart so that the page of the link only shows the note; they are unencrypted too, under a name that does not reuse that of the file (PNG, JPEG, GIF, WebP, SVG, AVIF, BMP; 10 MB per image, 30 at most). An image that is missing, too large or in another format is replaced by a mention; images from the web stay. An image removed from the note leaves the link at the next update, but stays in the history of the gist until sharing is stopped.
- **Secrets**: if the note contains something that secret detection recognizes, it is not published.
- **Updating**: the link follows the note. At each sync of the space, a shared note whose text has changed is published again at the same address; "Update" does it right away. As long as the button says "Shared", what you write in the note therefore ends up on the link. Earlier versions remain visible in the history of the gist. If a secret is detected, or if the gist was deleted on GitHub, nothing is sent and Carnet reports it. A Mac without a token updates nothing.
- **Stopping**: "Stop sharing" deletes the gist and the one of its images, and the address no longer answers. Deleting a shared note in Carnet, or a folder that contains one, stops its sharing. If the link could not be deleted (no network, no token on this Mac, note deleted outside Carnet), Carnet reports it and the dialog still lists it, with the other shared notes of the space, so that you can stop it.
- **Token**: the first time you share, Carnet asks for a GitHub token limited to the "gist" scope (classic token), or "Gists" for reading and writing (fine-grained token). It is checked, then kept in the Keychain, and is written nowhere else. "Remove the token" takes it out.
- The list of shared notes is in `.carnet/partages.json`: it follows the space from one Mac to another, and follows notes that are renamed or moved. On another Mac, you only need to give a token to update or stop a link.

### Command line for scripts

The Carnet program also answers commands, without opening a window and whether Carnet is running or not: a script, a shortcut or another tool can read, change and sync the notes this way. No port is opened. The answers are in JSON.

```sh
alias carnet=/Applications/Carnet.app/Contents/MacOS/carnet
carnet capture "call Paul back about the quote"
df -h | carnet journal --stdin
carnet search hosting --space work
carnet sync
```

- **Read**: `spaces`, `notes`, `tree`, `read`, `search`, `actions`, `tags`, `backlinks`.
- **Write**: `create`, `write`, `append`, `journal`, `capture`, `folder`, `rename`, `move`, `delete` (to the trash).
- **Sync**: `status`, `sync`. A conflict or a secret found stops the command, and is settled in Carnet.

The names of the commands, their options, the JSON keys and the error messages are in English whatever the language of Carnet: a script works everywhere. `carnet help` summarizes the commands. The full reference, with the format of each answer, the errors and examples, is in [cli.md](cli.md).

### Shortcuts

| Shortcut | Action |
|---|---|
| Cmd+K | Command palette |
| Cmd+Shift+F | Search the notes |
| Cmd+J | Today's journal |
| Cmd+Shift+J | Journal for a date, picked in a calendar |
| Cmd+N | New note |
| Cmd+Shift+N | New folder |
| Cmd+S | Save right away |
| Cmd+W | Close the tab |
| Cmd+Shift+S | Sync the space now |
| Cmd+Shift+M | Meeting note (global shortcut, adjustable) |
| Cmd+Shift+A | Open actions |
| Cmd+Shift+T | Tags |
| Cmd+Shift+B | Backlinks of the open note |
| Cmd+Shift+H | History of the open note |
| Cmd+Option+Left / Right | Previous / next note visited |
| Cmd+Option+T | Insert a table |
| Cmd+click | Open a link on the line being edited |
| Cmd+, | Settings |
| Cmd+F / Cmd+G | Find in the note / next match |
| Cmd+Shift+O | Note outline |
| Cmd+Option+R | Fold or unfold the section under the cursor |
| Cmd+B / Cmd+I / Cmd+E / Cmd+Shift+X | Bold / italic / code / strikethrough |
| Cmd+Enter | Check, uncheck or create a box |
| Ctrl+Tab / Ctrl+Shift+Tab | Next / previous tab |
| Cmd+1 to Cmd+9 | Go to a tab (Cmd+9: the last one) |
| Cmd+Option+S | Show or hide the sidebar |
| Cmd+Plus / Cmd+Minus / Cmd+0 | Zoom in, zoom out, normal size |
| F2 | Rename the item selected in the tree, or the open note from the editor |
| Enter / Escape | Confirm or cancel a rename |

The Help menu > "Keyboard shortcuts" shows this list in the app.

## Carnet on Windows

The Windows port is recent. It is built and tested by GitHub Actions (`.github/workflows/windows.yml`): the Rust tests, including Git sync and end-to-end encryption, run there on Windows.

- **Requirements**: Windows 10 or 11, 64-bit, [Git for Windows](https://git-scm.com/download/win) and WebView2 (included with Windows 11 and up-to-date Windows 10). Carnet downloads nothing by itself.
- **Two forms**: a portable archive, which only contains `Carnet.exe`, and an installer for the current user. Both keep the configuration in `%APPDATA%\Carnet`.
- **Shortcuts**: Ctrl plays the role of Cmd, Alt that of Option. The Help menu > "Keyboard shortcuts" shows them as they are on Windows.
- **Secrets**: the encryption key of a space and the sharing token are kept in the Windows Credential Manager, never in a file. The token of an https repository is entrusted to the credential helper of Git for Windows.
- **SSH key**: Carnet uses the `ssh` of Windows (`System32\OpenSSH`) when it is present. The key must be loaded in the Windows SSH agent ("OpenSSH Authentication Agent" service, then `ssh-add`).
- **Line endings**: Carnet asks Git not to convert them. If you also use Git by hand in the notes folder, set `git config core.autocrlf false` in that repository, especially if it is encrypted.
- **File names**: Windows refuses `\ / : * ? " < > |`, names that end with a dot and a few reserved names (`CON`, `NUL`...). A note created on a Mac with such a name cannot be fetched on Windows.
- **Launch at login**: it goes through the `Run` key of the user's registry.
- **Command line**: `Carnet.exe` does not write in a terminal window. Its answers are read by redirecting them, which is what a script does: `Carnet.exe notes | ConvertFrom-Json` in PowerShell.
- **New versions**: the portable version updates itself from Carnet; the installed version announces the version and opens its page.
- **What is missing**: PDF export and reading the Calendar (prefilled meeting notes).

To build on Windows: Rust, Node.js 20 or later, then `npm install` and `npm run tauri build -- --bundles nsis`.

## Carnet on Linux

The Linux port is recent. It is built and tested by GitHub Actions (`.github/workflows/linux.yml`): the Rust tests, including Git sync and end-to-end encryption, run there on Ubuntu.

- **Requirements**: a 64-bit (x86) Linux with a desktop, Git and curl. The `.deb` package also needs WebKitGTK 4.1 and the notification icon library, which the package manager installs with it; the AppImage contains them.
- **Two forms**: a `.deb` package and an AppImage. Both keep the configuration in `~/.config/carnet` (or `$XDG_CONFIG_HOME/carnet`).
- **Shortcuts**: Ctrl plays the role of Cmd, Alt that of Option. The Help > "Keyboard shortcuts" menu shows them as they are on Linux.
- **Secrets**: the encryption key of a space, the sharing token and the token of an https repository are kept in the desktop keyring (GNOME Keyring, KWallet), through the Secret Service. Without an open keyring, Carnet says so and keeps nothing: it never writes a secret to a file.
- **Token of an https repository**: no Git credential helper is installed on every Linux, so Carnet plays this role itself. When it runs Git, it gives it the `carnet identifiants` command, which reads and stores the token in the keyring. Git run by hand in a terminal does not use it.
- **SSH key**: Carnet uses the system `ssh` and the SSH agent of the session.
- **Notification area icon**: depending on the desktop, a click opens its menu rather than the quick capture. On GNOME, an extension that shows these icons is needed.
- **Global shortcut** of the meeting note: it depends on the desktop and may have no effect on Wayland.
- **Launch at login**: it goes through a `~/.config/autostart/app.carnet.bureau.desktop` file.
- **New versions**: the AppImage updates itself from Carnet; the `.deb` package announces the version and opens its page.
- **What is missing**: PDF export and reading the Calendar (pre-filled meeting notes).

To build on Linux: Rust, Node.js 20 or later, the `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libxdo-dev` and `libdbus-1-dev` libraries, then `npm install` and `npm run tauri build -- --bundles deb,appimage`.

## Data

- Configuration: `~/Library/Application Support/Carnet/config.json` (list of spaces), `%APPDATA%\Carnet\config.json` on Windows, `~/.config/carnet/config.json` on Linux. For trials, these variables replace the real locations:
  - `CARNET_CONFIG_DIR`: use another configuration folder;
  - `CARNET_EVENEMENTS_ESSAI`: replace the Calendar with a JSON file of events;
  - `CARNET_TROUSSEAU_ESSAI`: replace the Keychain with a folder (the keys are unencrypted there: for trials only);
  - `CARNET_EXEMPLE_ESSAI`: move the folder of the example space;
  - `CARNET_EXPORTS_ESSAI`: write exported files to a folder without going through the dialog;
  - `CARNET_LANCEMENT_ESSAI`: replace `~/Library/LaunchAgents` with a folder;
  - `CARNET_RAPPEL_ESSAI`: write the reminder of actions to a file instead of a notification.
- In each space: a `.carnet/` folder for settings and templates, a `.gitignore` that excludes the macOS system files, and the Git repository (`.git/`).

No telemetry. The only network accesses are Git to the remote repository you gave, the check for a new version on GitHub at launch (which can be turned off in the settings) and, if you share a note by link, the GitHub API; remote images are not loaded. The variable `CARNET_GITHUB_API_ESSAI` replaces the address of this API for trials.

## Building Carnet

### Requirements

- macOS 12 or later (Apple Silicon first)
- Stable Rust (`rustup`)
- Node.js 20 or later
- Xcode command line tools (`xcode-select --install`), which also provide `git`

### Installing and running

```sh
npm install
npm run tauri dev
```

### Producing the app

```sh
npm run tauri build
```

The app is produced in `src-tauri/target/release/bundle/macos/Carnet.app`, with an ad hoc signature.

### Tests

```sh
npm test                       # interface logic (Vitest)
npm run check                  # TypeScript and Svelte types
(cd src-tauri && cargo test)   # Rust business logic, and end-to-end encryption with the real Git filter
```

`src-tauri/tests/robustesse.rs` gathers the cases off the beaten track: a note that is not text, unusual or overlong file names, damaged settings and configuration, a Git lock left by an abrupt stop, a damaged repository.

The encryption tests use a fake Keychain (a temporary folder): they do not touch the macOS Keychain.

## Project structure

- `src/`: interface (Svelte 5, TypeScript, CodeMirror 6)
- `src-tauri/`: Rust backend (Tauri 2)
