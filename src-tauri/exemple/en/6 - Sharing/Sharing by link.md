# Sharing by link

The "Share" button, at the top right of the open note, publishes a copy of the note on GitHub, in a secret gist of your account, and gives you its address. GitHub shows it formatted: headings, tables, checkboxes, code, diagrams.

## Before sharing

- **Who can read it**: anyone who has the address, without a GitHub account. A secret gist is not listed, but it is not private.
- **What goes out**: the text of the note and its images, unencrypted, even if the space is encrypted.
- **Secrets**: if the note contains something that [[Secret detection]] recognises, it is not published.

## The sharing token

The first time you share, Carnet asks for a GitHub token limited to the "gist" scope:

- classic token: tick "gist" only;
- fine-grained token: allow "Gists" for reading and writing.

The dialog has a button that opens the right GitHub page. The token is checked, then kept in the macOS Keychain. "Remove the token" takes it out; the links already created stay online. This token is not the sync token: see [[SSH key or GitHub token]].

## Once the note is shared

- The button becomes "Shared", in colour. A click opens the dialog to copy the link, update it or stop.
- **The link follows the note**: at each sync, a shared note that has changed is published again at the same address. As long as the button says "Shared", what you write there ends up on the link.
- **Stop sharing** deletes the gist: the address no longer answers. Deleting the note also stops its sharing.

## Try it

Sharing really publishes the note on your GitHub account. Try it with a note that does not matter.

- [ ] Create a "gist" token on GitHub
- [ ] Share the note [[Tables]] and open the link in a browser
- [ ] Stop sharing and check that the link no longer answers

Next: [[Exports]].
