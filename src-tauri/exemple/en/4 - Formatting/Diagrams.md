# Diagrams

A code block whose language is `mermaid` is replaced by its drawing. The text stays in the note: the diagram is edited like everything else.

```mermaid
flowchart LR
    A[Idea] --> B{Urgent?}
    B -- yes --> C[Today's journal]
    B -- no --> D[Quick capture]
    C --> E[Note filed]
    D --> E
```

- When hovering, "Show source" puts the cursor in the block; a double-click on the drawing does the same. The diagram is redrawn as you type.
- A syntax error shows a message with the line number; the last valid drawing stays visible, dimmed.
- The "SVG" and "PNG" buttons save the drawing wherever you want.
- The menu Insert > "Diagram" offers starting points: flowchart, sequence, Gantt, entities and relationships, states.

```mermaid
sequenceDiagram
    participant You
    participant Carnet
    participant GitHub
    You->>Carnet: write a note
    Carnet->>Carnet: saves, looks for secrets
    Carnet->>GitHub: pushes after a few minutes
```

## Try it

- [ ] Double-click the first diagram and add a step
- [ ] Make a syntax error on purpose, read the message, fix it
- [ ] Insert a state diagram from the Insert menu

Next: [[Images and attachments]].
