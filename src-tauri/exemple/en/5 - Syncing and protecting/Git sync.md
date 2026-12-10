# Git sync

Each space is a Git repository. Without a remote repository, like this example space, the history stays on this Mac. With a remote repository, your notes are on your other computers too.

Carnet only talks to the repository you give it. There is no Carnet account, no Carnet server, and no usage tracking.

## Linking a space to GitHub

1. On GitHub, create a **private** and empty repository, for example `notes`.
2. In Carnet, menu File > "Remote repository...", paste the address of the repository.
3. Choose how to identify yourself: see [[SSH key or GitHub token]].

On the second computer: menu of the space > add a space, and give the same address in the "Remote repository" field. Carnet clones the repository.

Do not link this example space: do it with a space of your own.

## What happens next

- At launch, each space fetches what changed elsewhere.
- After a few minutes without a change, and on closing, the changes are saved then sent. The delay is set in the settings (Cmd+,).
- Cmd+Shift+S, or a click on the indicator at the top right, syncs right away.

## The indicator

At the top right: up to date, local changes, syncing, error, conflict, push blocked by a secret, or "Saved on this Mac" when the space has no remote repository. Hovering gives the detail, a right-click the other actions.

## Conflicts

When the same note changed here and elsewhere, nothing is overwritten. The two versions are shown side by side and you keep the one from here, the one from the repository, or both. "Cancel the sync" goes back to the state before.

## Try it

- [ ] Hover the sync indicator of this space
- [ ] Create a private repository on GitHub for a space of your own
- [ ] Link it with File > "Remote repository..."

Next: [[SSH key or GitHub token]].
