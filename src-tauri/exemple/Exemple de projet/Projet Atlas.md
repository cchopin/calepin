---
date: {{aujourdhui}}
type: projet
tags: [projet, atlas]
---
# Projet Atlas

Exemple inventé : le remplacement d'un vieux serveur de fichiers par un nouvel hébergement. Les noms et les chiffres sont fictifs.

- État : en cours
- Responsable : [[Camille Martin]]
- Échéance : fin du trimestre

## Pourquoi

Le serveur actuel n'est plus maintenu et ses sauvegardes échouent une fois sur dix : voir [[Incident - sauvegarde en échec]].

## Résultat attendu

- Les fichiers sont sur le nouvel hébergement, avec une sauvegarde vérifiée chaque nuit.
- L'ancien serveur est arrêté.

## Jalons

| Jalon | Date visée | État |
|---|---|---|
| Choix de l'hébergement | {{hier}} | fait |
| Copie d'essai | {{semaine}} | en cours |
| Bascule | à fixer | à venir |

## Déroulement

```mermaid
flowchart LR
    A[Choix] --> B[Copie d'essai]
    B --> C{Vérifications}
    C -- bonnes --> D[Bascule]
    C -- mauvaises --> B
    D --> E[Arrêt de l'ancien serveur]
```

## Décisions

- [[Décision - hébergement d'Atlas]]

## Réunions

- [[Point Atlas]]

## Actions

- [ ] @camille écrire le plan de bascule ({{semaine}})
- [ ] @sacha mesurer le volume à copier ({{demain}})
- [x] @moi lister les dossiers partagés
