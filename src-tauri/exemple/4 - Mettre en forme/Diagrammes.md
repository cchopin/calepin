# Diagrammes

Un bloc de code dont le langage est `mermaid` est remplacé par son dessin. Le texte reste dans la note : le diagramme se modifie comme le reste.

```mermaid
flowchart LR
    A[Idée] --> B{Urgent ?}
    B -- oui --> C[Journal du jour]
    B -- non --> D[Capture rapide]
    C --> E[Note rangée]
    D --> E
```

- Au survol, « Afficher le source » place le curseur dans le bloc ; un double-clic sur le dessin fait de même. Le diagramme se redessine pendant la frappe.
- Une erreur de syntaxe affiche un message avec le numéro de ligne ; le dernier dessin valide reste visible, estompé.
- Les boutons « SVG » et « PNG » enregistrent le dessin où vous voulez.
- Le menu Insertion > « Diagramme » propose des points de départ : organigramme, séquence, Gantt, entités et relations, états.

```mermaid
sequenceDiagram
    participant Vous
    participant Carnet
    participant GitHub
    Vous->>Carnet: écrit une note
    Carnet->>Carnet: enregistre, cherche des secrets
    Carnet->>GitHub: envoie après quelques minutes
```

## À essayer

- [ ] Double-cliquer sur le premier diagramme et ajouter une étape
- [ ] Faire exprès une faute de syntaxe, lire le message, la corriger
- [ ] Insérer un diagramme d'états par le menu Insertion

Suite : [[Images et pièces jointes]].
