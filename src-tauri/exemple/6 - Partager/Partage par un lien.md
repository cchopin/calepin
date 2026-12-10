# Partage par un lien

Le bouton « Partager », en haut à droite de la note ouverte, publie une copie de la note sur GitHub, dans un gist secret de votre compte, et vous en donne l'adresse. GitHub l'affiche mise en forme : titres, tableaux, cases, code, diagrammes.

## Avant de partager

- **Qui peut lire** : toute personne qui a l'adresse, sans compte GitHub. Un gist secret n'est pas répertorié, mais il n'est pas privé.
- **Ce qui part** : le texte de la note et ses images, en clair, même si l'espace est chiffré.
- **Les secrets** : si la note contient ce que la [[Détection de secrets]] reconnaît, elle n'est pas publiée.

## Le token du partage

Au premier partage, Carnet demande un token GitHub limité au droit « gist » :

- token classique : cochez seulement « gist » ;
- token à droits fins : autorisez « Gists » en lecture et écriture.

Le dialogue a un bouton qui ouvre la bonne page de GitHub. Le token est vérifié, puis rangé dans le Trousseau de macOS. « Retirer le token » l'en enlève ; les liens déjà créés restent en ligne. Ce token n'est pas celui de la synchronisation : voir [[Clé SSH ou token GitHub]].

## Une fois la note partagée

- Le bouton devient « Partagée », en couleur. Un clic ouvre le dialogue pour copier le lien, le mettre à jour ou arrêter.
- **Le lien suit la note** : à chaque synchronisation, une note partagée qui a changé est republiée à la même adresse. Tant que le bouton affiche « Partagée », ce que vous y écrivez finit sur le lien.
- **Arrêter le partage** supprime le gist : l'adresse ne répond plus. Supprimer la note arrête aussi son partage.

## À essayer

Un partage publie vraiment la note sur votre compte GitHub. Faites l'essai avec une note sans importance.

- [ ] Créer un token « gist » sur GitHub
- [ ] Partager la note [[Tableaux]] et ouvrir le lien dans un navigateur
- [ ] Arrêter le partage et vérifier que le lien ne répond plus

Suite : [[Exports]].
