---
date: {{hier}}
type: incident
tags: [incident, atlas]
---
# Incident - sauvegarde en échec

- Gravité : moyenne
- État : résolu

## Symptômes

La sauvegarde de la nuit s'est arrêtée à mi-parcours, sans alerte.

## Chronologie

- 02:10 : début de la sauvegarde
- 03:40 : arrêt, disque de destination plein
- 08:15 : constat à la lecture du journal

## Diagnostic

```bash
df -h /sauvegardes
```

Le volume était plein à cause d'anciennes archives jamais purgées.

## Résolution

Purge des archives de plus de 90 jours, puis relance : sauvegarde complète et vérifiée.

## Suite

C'est l'une des raisons de [[Projet Atlas]].

- [ ] @sacha ajouter une alerte quand le volume dépasse 80 % ({{semaine}})
- [x] @moi vérifier la sauvegarde de la nuit suivante
