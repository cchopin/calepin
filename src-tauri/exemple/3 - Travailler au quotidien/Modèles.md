# Modèles

Un modèle est une note préremplie. Carnet en fournit plusieurs : note simple, réunion, incident, journal, décision, mise en production, point individuel, post-mortem, procédure, projet, revue hebdomadaire.

## Créer une note depuis un modèle

- La flèche à côté du bouton « Nouvelle note », en haut de la liste des notes.
- Le clic droit sur un dossier > « Nouvelle note depuis un modèle... ».
- La section « Modèles », en bas de la barre latérale : au survol d'un modèle, le bouton de création.

## Modifier un modèle, en créer un

Un clic sur un modèle de la section « Modèles » l'ouvre dans un onglet : il se modifie comme une note. Le « + » du titre de la section en crée un nouveau. Les modèles sont des fichiers Markdown rangés dans le dossier `.carnet/modeles/` de l'espace, et ils servent dans tous vos espaces.

Dans un modèle, ces mots entre doubles accolades sont remplacés à la création de la note :

| Variable | Remplacée par |
|---|---|
| `{{titre}}` | le titre de la note |
| `{{date}}` | la date du jour |
| `{{heure}}` | l'heure |

## Un modèle par défaut pour un dossier

Clic droit sur un dossier > « Modèle par défaut... ». Toute note créée dans ce dossier reçoit alors ce modèle : par exemple le modèle « incident » pour un dossier Incidents.

## À essayer

- [ ] Créer une note depuis le modèle « décision »
- [ ] Ouvrir le modèle « note simple » et lui ajouter une ligne
- [ ] Donner le modèle « incident » par défaut à un dossier, puis y créer une note

Suite : [[Notes de réunion]].
