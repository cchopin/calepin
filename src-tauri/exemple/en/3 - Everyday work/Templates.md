# Templates

A template is a prefilled note. Carnet comes with several: simple note, meeting, incident, journal, decision, release, one-on-one, post-mortem, procedure, project, weekly review.

## Creating a note from a template

- The arrow next to the "New note" button, at the top of the list of notes.
- Right-click a folder > "New note from a template...".
- The "Templates" section, at the bottom of the sidebar: when hovering a template, the create button.

## Editing a template, creating one

A click on a template in the "Templates" section opens it in a tab: it is edited like a note. The "+" in the title of the section creates a new one. Templates are Markdown files kept in the `.carnet/modeles/` folder of the space, and they are available in all your spaces.

In a template, these words between double curly brackets are replaced when the note is created:

| Variable | Replaced by |
|---|---|
| `{{titre}}` | the title of the note |
| `{{date}}` | today's date |
| `{{heure}}` | the time |

## A default template for a folder

Right-click a folder > "Default template...". Every note created in this folder then gets this template: for example the "incident" template for an Incidents folder.

## Try it

- [ ] Create a note from the "decision" template
- [ ] Open the "simple note" template and add a line to it
- [ ] Give a folder the "incident" template by default, then create a note in it

Next: [[Meeting notes]].
