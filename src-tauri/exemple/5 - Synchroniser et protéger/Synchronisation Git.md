# Synchronisation Git

Chaque espace est un dépôt Git. Sans dépôt distant, comme cet espace d'exemple, l'historique reste sur ce Mac. Avec un dépôt distant, vos notes se retrouvent sur vos autres ordinateurs.

Carnet ne parle qu'au dépôt que vous lui indiquez. Il n'y a ni compte Carnet, ni serveur Carnet, ni mesure d'usage.

## Relier un espace à GitHub

1. Sur GitHub, créez un dépôt **privé** et vide, par exemple `notes`.
2. Dans Carnet, menu Fichier > « Dépôt distant... », collez l'adresse du dépôt.
3. Choisissez la façon de vous identifier : voir [[Clé SSH ou token GitHub]].

Sur le deuxième ordinateur : menu de l'espace > ajouter un espace, et donnez la même adresse dans le champ « Dépôt distant ». Carnet clone le dépôt.

Ne reliez pas cet espace d'exemple : faites-le avec un espace à vous.

## Ce qui se passe ensuite

- Au lancement, chaque espace récupère ce qui a changé ailleurs.
- Après quelques minutes sans modification, et à la fermeture, les changements sont enregistrés puis envoyés. Le délai se règle dans les réglages (Cmd+,).
- Cmd+Maj+S, ou un clic sur l'indicateur en haut à droite, synchronise tout de suite.

## L'indicateur

En haut à droite : à jour, modifications locales, synchronisation en cours, erreur, conflit, envoi bloqué par un secret, ou « Enregistré sur ce Mac » quand l'espace n'a pas de dépôt distant. Le survol donne le détail, le clic droit les autres actions.

## Les conflits

Quand la même note a changé ici et ailleurs, rien n'est écrasé. Les deux versions s'affichent côte à côte et vous gardez celle d'ici, celle du dépôt, ou les deux. « Annuler la synchronisation » revient à l'état d'avant.

## À essayer

- [ ] Survoler l'indicateur de synchronisation de cet espace
- [ ] Créer un dépôt privé sur GitHub pour un espace à vous
- [ ] Le relier par Fichier > « Dépôt distant... »

Suite : [[Clé SSH ou token GitHub]].
