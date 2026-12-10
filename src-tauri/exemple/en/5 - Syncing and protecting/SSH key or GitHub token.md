# SSH key or GitHub token

To send your notes, Carnet has to identify itself to GitHub. There are two ways, depending on the form of the repository address. In both cases, Carnet writes no secret to a file.

| | SSH key | Token |
|---|---|---|
| Repository address | `git@github.com:account/notes.git` | `https://github.com/account/notes.git` |
| Where the secret is | in your SSH agent | in the macOS Keychain |
| For whom | you already use Git with SSH | you have no SSH key |

## With an SSH key

If `git` already works over SSH in your terminal, there is nothing to do: give the address `git@github.com:...` and Carnet goes through your keys and your SSH agent.

One trap: an app launched from the Finder does not see an SSH agent defined only in the shell configuration. If the sync fails while the terminal works, declare the agent in `~/.ssh/config` with the `IdentityAgent` directive.

## With a token

1. On GitHub: Settings > Developer settings > Personal access tokens.
2. Create a token limited to what is needed:
    - fine-grained token: only the repository of your notes, "Contents" permission for reading and writing;
    - classic token: "repo" scope.
3. Give it an expiry date, and write it down: when it is reached, the sync will stop with an authentication error.
4. In Carnet, File > "Remote repository...": paste the `https://...` address, then the token in the "GitHub token" field.

The token is kept in the macOS Keychain. To replace it, open the same dialog again and paste the new one.

## Another token for sharing

[[Sharing by link]] uses a separate token, limited to the "gist" scope. The sync token does not need this scope, and the other way round: two tokens with narrow rights are better than one that can do everything.

## Good habits

- A notes repository is private. Check it on GitHub.
- Never write a token in a note: [[Secret detection]] would block it, but better not to rely on it.
- A lost or exposed token is revoked on GitHub, on the same page where it was created.

## Try it

- [ ] Look on GitHub at which tokens already exist on your account, and their expiry dates
- [ ] Choose between SSH and token for your space

Next: [[Secret detection]].
