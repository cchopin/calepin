# Clé SSH ou token GitHub

Pour envoyer vos notes, Carnet doit s'identifier auprès de GitHub. Il y a deux façons, selon la forme de l'adresse du dépôt. Dans les deux cas, Carnet n'écrit aucun secret dans un fichier.

| | Clé SSH | Token |
|---|---|---|
| Adresse du dépôt | `git@github.com:compte/notes.git` | `https://github.com/compte/notes.git` |
| Où est le secret | dans votre agent SSH | dans le Trousseau de macOS |
| Pour qui | vous utilisez déjà Git avec SSH | vous n'avez pas de clé SSH |

## Avec une clé SSH

Si `git` fonctionne déjà en SSH dans votre terminal, il n'y a rien à faire : donnez l'adresse `git@github.com:...` et Carnet passe par vos clés et votre agent SSH.

Un piège : une application lancée depuis le Finder ne voit pas un agent SSH défini seulement dans la configuration du shell. Si la synchronisation échoue alors que le terminal fonctionne, déclarez l'agent dans `~/.ssh/config` avec la directive `IdentityAgent`.

## Avec un token

1. Sur GitHub : Settings > Developer settings > Personal access tokens.
2. Créez un token limité à ce qu'il faut :
    - token à droits fins : seulement le dépôt de vos notes, droit « Contents » en lecture et écriture ;
    - token classique : droit « repo ».
3. Donnez-lui une date d'expiration, et notez-la : à l'échéance, la synchronisation s'arrêtera avec une erreur d'identification.
4. Dans Carnet, Fichier > « Dépôt distant... » : collez l'adresse `https://...` puis le token dans le champ « Token GitHub ».

Le token est rangé dans le Trousseau de macOS. Pour le remplacer, rouvrez le même dialogue et collez le nouveau.

## Un autre token pour le partage

Le [[Partage par un lien]] emploie un token distinct, limité au droit « gist ». Celui de la synchronisation n'a pas besoin de ce droit, et inversement : deux tokens aux droits étroits valent mieux qu'un seul qui peut tout.

## Bonnes habitudes

- Un dépôt de notes est privé. Vérifiez-le sur GitHub.
- N'écrivez jamais un token dans une note : la [[Détection de secrets]] le bloquerait, mais autant ne pas compter dessus.
- Un token perdu ou exposé se révoque sur GitHub, à la même page que sa création.

## À essayer

- [ ] Regarder sur GitHub quels tokens existent déjà sur votre compte, et leur date d'expiration
- [ ] Choisir entre SSH et token pour votre espace

Suite : [[Détection de secrets]].
