# Syncing Carnet across several Macs

[Français](synchronisation.md) | **English**

Each Carnet space is a Git repository. To find your notes on another Mac, the two Macs only need to share the same remote repository, on GitHub for example. This guide starts from scratch: one Mac that already has notes, and a second, empty Mac.

Count one remote repository per space to sync. A space without a remote repository stays on its Mac.

## One repository for everything, or one per space?

There are three ways to organize yourself:

- **A single space, a single repository**: the simplest. One space (for example `carnet`, in `~/Carnet`) where your areas are folders: `work/`, `personal/`.
- **Several spaces in one repository**: the repository is cloned into `~/Carnet`, and each space is one of its folders (`~/Carnet/work`, `~/Carnet/personal`). You keep the switch between spaces, with a single sync and a single encryption key. Carnet recognizes its repository by the `.carnet` folder at its root; it never touches the repository of another project. Each sync sends the notes of all the spaces in the repository.
- **One repository per space**: useful if only a part has to be encrypted, shared with another account, or absent from some Macs.

For the second way, on the first Mac: clone the repository (`git clone git@github.com:you/carnet.git ~/Carnet`), create `~/Carnet/.carnet` if it does not exist, then add one space per folder in Carnet, without giving a remote repository. Carnet records the list of these spaces in the repository (`.carnet/espaces.json` at its root).

On the other Macs, one step is enough: add a space, with any name, in an empty folder (for example `~/Carnet`) with the address of the repository. After cloning, Carnet reads the list and replaces this space with those of the repository, with their names. From then on, a space added, renamed or removed on one Mac is also added, renamed or removed on the others at their next sync; removing a space never deletes its files.

To add a space to this repository, "Add a space..." is enough: Carnet suggests a folder in the repository, and there is no address to give. A space created in a folder outside the repository (the dialog says so) stays on this Mac as long as it does not have its own remote repository.

## What you need

- Carnet installed on each Mac (see the [README](../README.en.md#install)).
- A GitHub account.
- On each Mac, an SSH key registered in this GitHub account. This is the simplest way; a token also works (see below).

### Checking the SSH key of a Mac

In the Terminal:

```sh
ssh -T git@github.com
```

If the answer starts with "Hi" followed by your username, this Mac is ready. Otherwise, create a key and register it in GitHub:

```sh
ssh-keygen -t ed25519
pbcopy < ~/.ssh/id_ed25519.pub
```

Then paste the key into GitHub > Settings > SSH and GPG keys > New SSH key. Do this once per Mac: each Mac keeps its own key.

## Step 1: create a private repository per space

On GitHub, create a **private** and **empty** repository (no README, no license, no `.gitignore`) for each space, for example `carnet-work` and `carnet-personal`. Note its SSH address, which looks like `git@github.com:your-account/carnet-work.git`.

With the `gh` tool, this takes one line:

```sh
gh repo create carnet-work --private
```

## Step 2: on the first Mac, the one that has the notes

For each space to sync:

1. Display the space, then open the space switcher > "Remote repository..." (or the File menu).
2. Paste the SSH address of the repository and confirm.
3. **If the space is to be encrypted, do it now, before the first push**: File > "Space encryption...". Once notes have been sent unencrypted, they remain readable in the history of the repository.
4. If you turned encryption on, **back up the key right away** from the same dialog (copy it or export it to a file), in your password manager. Without it, the second Mac will not be able to read the space, and the copy on GitHub cannot be read.
5. Run File > "Sync now" (Cmd+Shift+S). The indicator at the top right changes to "Up to date".

## Step 3: on the second Mac

1. Install Carnet and check the SSH key of this Mac (see above).
2. At first launch, or from the space switcher > "Add a space...", give:
   - the **same name** as on the first Mac (`work`, for example);
   - an empty folder, for example `~/Carnet/work`;
   - the SSH address of the repository in the "Remote repository" field.
3. Carnet clones the repository: your notes appear.
4. If the space is encrypted, Carnet shows it as "Space locked" and asks for the key. Paste it, or give the exported file. It is then kept in the Keychain of this Mac.

Do the same for each space.

Keep the same space names on all your Macs: links from one space to another (`[[personal:Reading list]]`) rely on this name.

## Day to day

Carnet syncs without you having to think about it:

- **at launch**, it fetches what has changed on the repository;
- **after 5 minutes without typing** (adjustable in the settings, Cmd+,), it saves and pushes;
- **on closing**, it saves and pushes too.

There is only one habit to take when you move from one Mac to the other:

- on the Mac you are leaving, check that the indicator says "Up to date", or press Cmd+Shift+S;
- on the Mac you are moving to, if Carnet was already open, press Cmd+Shift+S. Carnet does not look for changes by itself during a session: it does so at launch and at each push.

## If the same note changed on both sides

Nothing is overwritten. If the changes are in different passages, they are merged automatically. Otherwise, Carnet shows the two versions side by side and you choose: the one from this Mac, the one from the repository, or both (the version from this Mac is then kept in a copy). "Cancel the sync" goes back to the state before.

## What is synced, and what is not

| Follows the space on every Mac | Stays specific to each Mac |
| --- | --- |
| Notes, images and attachments | The list of spaces and their folder on the disk (except the spaces of a shared repository, which the repository declares) |
| Version history | Settings (delay, meeting shortcut, launch at login) |
| Favorites and templates (`.carnet/` folder) | Open tabs and recent notes |
| The secrets you chose to ignore (their fingerprint only) | The encryption key, kept in the Keychain of each Mac |

## Without an SSH key: with a GitHub token

Use the address `https://github.com/your-account/carnet-work.git` and enter a GitHub token in the remote repository dialog. Carnet keeps it in the macOS Keychain and does not write it to any file. A fine-grained token, limited to these repositories, with the "Contents" permission for reading and writing, is enough.

## If something goes wrong

- **"Access refused" or an authentication request that fails**: run `ssh -T git@github.com` again on this Mac. If it works in the Terminal but not in Carnet, your SSH agent is only declared in the configuration of the shell; declare it with `IdentityAgent` in `~/.ssh/config`.
- **"Space locked"**: the encryption key is missing on this Mac. Get it from where you backed it up, or show it on the first Mac (File > "Space encryption...").
- **"Push blocked: secret detected"**: a note contains a password or a token. Carnet gives the note and the line; remove the secret, or accept it with "Ignore this secret".
- **A Git lock is reported**: Carnet or Git was interrupted abruptly. The message says what to do.
- **A Mac is lost or replaced**: your notes are on GitHub. Remove the SSH key of that Mac from GitHub, then do step 3 again on the new one. For an encrypted space, you need the key you backed up.

How each mechanism works is described in the [full guide](guide.en.md).
