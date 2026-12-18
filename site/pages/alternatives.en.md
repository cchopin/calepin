# Carnet compared with Obsidian, Notion, Capacities, Logseq and Joplin

> **Comparison made on December 18, 2026** by the publisher of Carnet, based on the [sources](#sources) listed below. These tools change quickly: features and prices may have changed since then.

## The table

| Tool | Where notes live | Sync | End-to-end encryption | Open source | Phone |
|---|---|---|---|---|---|
| **Carnet** | Markdown files on your disk | Git, built in, to the repository you choose | Optional; file names remain visible | Yes (MIT) | No |
| **Obsidian** | Markdown files on your disk | Obsidian Sync, from $4 per month (billed yearly), or another method you set up yourself | Yes, with Obsidian Sync | No, but free, even at work | iOS and Android |
| **Notion** | Notion's servers, in the United States by default | Included | Not advertised: encryption in transit and at rest | No | iOS and Android |
| **Capacities** | Servers in the European Union, with an offline copy | Included | No, a choice the publisher explains | No | iOS and Android |
| **Logseq** | A database in version 2, in beta; files in the older one | Version 2: from $5 per month, in alpha | Yes, for the sync of version 2 | Yes (AGPL) | In testing for version 2 |
| **Joplin** | Local database, notes in Markdown | Dropbox, OneDrive, Nextcloud, WebDAV, S3 or Joplin Cloud (paid) | Yes, to be turned on | Yes | iOS and Android |

## Scripts and automation

To read or write notes from a script, a shortcut or an AI assistant:

| Tool | How | Answers in JSON | Good to know |
|---|---|---|---|
| **Carnet** | [Command line](../../docs/cli.md) shipped with the app | Yes | Works without opening Carnet and offline; no open port, no token |
| **Obsidian** | Official command line, to be turned on in the settings | Optional, depending on the command | Goes through the app, which starts if needed; the files remain readable by any script |
| **Notion** | Web API | Yes | Needs a connection and a token: notes are read on Notion's servers |
| **Capacities** | Web API | Yes | Needs a connection and a token; the API does not cover everything yet |
| **Logseq** | Command line installed separately and local API, for version 2 | Through the local API; the command line answers in EDN | The command line is mostly for reading and exporting; writing needs the app open and a token |
| **Joplin** | Local API and terminal app | Yes | The API needs the app open and a token |

## Which one to choose

- **Obsidian**, if you want your notes on your phone or plugins for almost everything. It is the closest to Carnet, which can [import a copy of your vault](../../docs/guide.en.md#importing-an-obsidian-vault).
- **Notion**, if you work with others or with databases. The free plan limits the number of blocks and keeps 7 days of history.
- **Capacities**, if you would rather connect people, books and projects than sort folders. The free plan includes sync; AI and history are in the Pro plan, at $9.99 per month (billed yearly).
- **Logseq**, if you write in bullets and linked blocks. Make backups with version 2: the project warns that data loss is possible.
- **Joplin**, if you want open source software that also runs on Linux and phones.
- **Carnet**, if you want Markdown files at home, with Git, encryption of the repository, password detection and a command line for your scripts, ready to use.

## What Carnet does not do

- no phone app, and no web or Linux version;
- no plugins, and no real-time writing with others;
- a young project, with a Windows version newer than the Mac one;
- on a Mac, a first launch you have to allow by hand.

## Sources

A mistake, or something that has changed? [Report it](https://github.com/cchopin/calepin/issues) and it will be fixed.

- Obsidian: [pricing](https://obsidian.md/pricing), [command line](https://obsidian.md/help/cli), [Sync](https://obsidian.md/sync), [license](https://obsidian.md/license), [storage](https://obsidian.md/help/data-storage)
- Notion: [pricing](https://www.notion.com/pricing), [data residency](https://www.notion.com/help/data-residency), [security](https://www.notion.com/security), [API](https://developers.notion.com/)
- Capacities: [pricing](https://capacities.io/pricing), [encryption](https://docs.capacities.io/more/end-to-end-encryption), [where data is stored](https://docs.capacities.io/faq/general/capacities-at-work), [API](https://docs.capacities.io/developer/api)
- Logseq: [project](https://github.com/logseq/logseq), [versions](https://github.com/logseq/logseq/releases), [version 2 documentation](https://github.com/logseq/docs/blob/master/db-version.md), [older version](https://github.com/logseq/og), [command line](https://www.npmjs.com/package/@logseq/cli)
- Joplin: [website](https://joplinapp.org/), [sync](https://joplinapp.org/help/apps/sync), [encryption](https://joplinapp.org/help/apps/sync/e2ee), [API](https://joplinapp.org/help/api/references/rest_api/), [Joplin Cloud pricing](https://joplinapp.org/plans/)
