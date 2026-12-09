// Modèles de diagrammes Mermaid proposés par le menu Insertion.

const jour = (date: Date) =>
  `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;

export const MODELES = {
  sequence: () => `sequenceDiagram
    participant C as Client
    participant A as Application
    participant B as Base de données
    C->>A: Requête
    A->>B: SELECT
    B-->>A: Résultat
    A-->>C: Réponse`,

  flowchart: () => `flowchart TD
    A[Début] --> B{Condition ?}
    B -- Oui --> C[Action]
    B -- Non --> D[Autre action]
    C --> E[Fin]
    D --> E`,

  gantt: (date: Date) => `gantt
    title Planning
    dateFormat YYYY-MM-DD
    section Préparation
    Analyse        :a1, ${jour(date)}, 5d
    Conception     :a2, after a1, 7d
    section Réalisation
    Développement  :b1, after a2, 15d
    Recette        :b2, after b1, 5d`,

  er: () => `erDiagram
    CLIENT ||--o{ COMMANDE : passe
    COMMANDE ||--|{ LIGNE : contient
    CLIENT {
        int id PK
        string nom
    }
    COMMANDE {
        int id PK
        date date_commande
        int client_id FK
    }
    LIGNE {
        int id PK
        int commande_id FK
        int quantite
    }`,

  etat: () => `stateDiagram-v2
    [*] --> Ouvert
    Ouvert --> EnCours : prise en charge
    EnCours --> Ouvert : informations manquantes
    EnCours --> Clos : correctif appliqué
    Clos --> [*]`,
} as const;

export type NomModele = keyof typeof MODELES;

/** Bloc Markdown complet d'un modèle de diagramme. */
export function blocMermaid(nom: NomModele, date = new Date()): string {
  return "```mermaid\n" + MODELES[nom](date) + "\n```";
}
