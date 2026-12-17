# Is Carnet an alternative to Obsidian, Notion, Capacities, Logseq and Joplin?

It depends on what you are looking for. This page is written by the publisher of Carnet, not by a neutral referee: it also says when another tool will suit you better. The information on the other tools was collected on December 17, 2026, and the sources are at the bottom of the page.

## In short

- **Carnet**: Markdown files on a Mac or a PC, synced with Git, with what a technical job needs already built in. No mobile app.
- **Obsidian**: Markdown files too, plugins for almost everything, and mobile apps.
- **Notion**: teamwork and databases, online.
- **Capacities**: notes organized as objects (people, books, projects), online.
- **Logseq**: writing in bullets and linked blocks.
- **Joplin**: open source software available everywhere, phones included, with a wide choice of sync services.

## The table

| Tool | Where notes live | Sync | End-to-end encryption | Open source | Phone |
|---|---|---|---|---|---|
| **Carnet** | Markdown files on your disk | Git, built in, to the repository you choose | Optional; file names remain visible | Yes (MIT) | No |
| **Obsidian** | Markdown files on your disk | Obsidian Sync, from $4 per month (billed yearly), or another method you set up yourself | Yes, with Obsidian Sync | No, but free, even at work | iOS and Android |
| **Notion** | Notion's servers | Included | Not advertised: encryption in transit and at rest | No | iOS and Android |
| **Capacities** | Capacities' servers, in Europe | Included | No, a choice the publisher explains | No | iOS and Android |
| **Logseq** | Markdown or Org files, or a database in the new version, in beta | Being reworked | Not checked here | Yes (AGPL) | Yes |
| **Joplin** | Local database, notes in Markdown | Dropbox, OneDrive, Nextcloud, WebDAV, S3 or Joplin Cloud (paid) | Yes, to be turned on | Yes | iOS and Android |

## Carnet or Obsidian

These two are the closest: Markdown files in a folder, `[[note]]` links, backlinks.

**Choose Obsidian** if you read or write on your phone, if you use Linux, or if you like to build your own tool with plugins. It has also been around much longer, with a large community.

**Choose Carnet** if you want everything ready with nothing to install: Git sync with conflicts settled on screen, encryption of the repository, blocking of passwords pasted by mistake, action tracking. In Obsidian, Git goes through a community plugin.

To try it without risk, Carnet [imports a copy of your vault](../../docs/guide.en.md#importing-an-obsidian-vault) and never touches the original.

## Carnet or Notion

**Choose Notion** if several of you work on the same pages, or if you need databases, forms and access from any browser. Carnet does none of this.

**Choose Carnet** if your notes are personal, if they contain information you would rather not entrust to an online service, or if you want to work offline without thinking about it. Notion has an offline mode, but on the free plan you prepare it page by page.

To move from Notion to Carnet, export your pages as Markdown and open the folder in Carnet. Databases arrive as CSV files, which Carnet does not display.

## Carnet or Capacities

**Choose Capacities** if you think in objects rather than folders, if you want an AI that works on your notes, or if you often switch between phone and computer. The free plan includes sync.

**Choose Carnet** if you want to keep your notes in files. Capacities keeps them on its servers, with an offline copy and a full export, and explains why it is not end-to-end encrypted.

## Carnet or Logseq

**Choose Logseq** if you take notes in bullets, link blocks to each other, or use Org-mode.

**Choose Carnet** if you write pages rather than lists. Logseq is preparing a new version based on a database. It is in beta, and the project itself warns that data loss is possible: make backups if you try it.

## Carnet or Joplin

**Choose Joplin** if you want open source software that also runs on Linux, iOS and Android, or if you sync through Nextcloud, WebDAV or Dropbox.

**Choose Carnet** if you want to open your files without going through the app, or read their history with Git. Joplin writes in Markdown, but keeps the notes in a database.

## What Carnet does not do

Better to know before you download it:

- no app for phones or tablets, and no web version;
- no Linux version, and a Windows version younger than the Mac one;
- no plugins;
- no real-time writing with others;
- a young project, with a small community;
- on a Mac, a first launch you have to allow by hand.

If none of this bothers you, [try Carnet](../../README.en.md): it is free, and your notes remain files you can open elsewhere.

## Sources

Collected on December 17, 2026. A mistake, or something that has changed? [Report it](https://github.com/cchopin/calepin/issues) and it will be fixed.

- Obsidian: [pricing](https://obsidian.md/pricing), [Sync](https://obsidian.md/sync), [license](https://obsidian.md/license), [storage](https://obsidian.md/help/data-storage)
- Notion: [pricing](https://www.notion.com/pricing), [offline](https://www.notion.com/help/use-pages-offline), [export](https://www.notion.com/help/export-your-content), [security](https://www.notion.com/security)
- Capacities: [pricing](https://capacities.io/pricing), [encryption](https://docs.capacities.io/more/end-to-end-encryption), [comparison with Obsidian](https://capacities.io/compare/obsidian)
- Logseq: [project repository](https://github.com/logseq/logseq)
- Joplin: [website](https://joplinapp.org/), [sync](https://joplinapp.org/help/apps/sync), [encryption](https://joplinapp.org/help/apps/sync/e2ee), [Joplin Cloud pricing](https://joplinapp.org/plans/)
