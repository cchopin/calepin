# Secret detection

Work notes end up containing things that should not leave the computer. Before each save in the history, Carnet examines the notes added or changed and looks for:

- GitHub tokens, AWS and Azure keys;
- private keys;
- connection strings with a password;
- passwords and API keys written in plain text.

If something is found, nothing is saved or sent, and a dialog tells you the note and the line.

## While typing

A line that contains a secret is highlighted in red in the editor, with the rule in a tooltip: no need to wait for the sync to see it.

## If it is a false alarm

"Ignore this secret" accepts it for good. Only a fingerprint is recorded, never the value.

A password is only reported if it looks like one: at least eight characters, letters mixed with digits or symbols. Writing "password: unchanged" blocks nothing.

## What it does not replace

The right place for a password is a password manager. In a note, write where it is, not what it is.

## Try it

- [ ] On the empty line below, type "password:" followed by ten characters mixing letters and digits, and watch the line turn red
- [ ] Delete the line afterwards

Next: [[Encryption]].
