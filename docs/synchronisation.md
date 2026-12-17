# Synchroniser Carnet sur plusieurs Mac

**Français** | [English](synchronisation.en.md)

Chaque espace de Carnet est un dépôt Git. Pour retrouver vos notes sur un autre Mac, il suffit que les deux Mac partagent le même dépôt distant, sur GitHub par exemple. Ce guide part de zéro : un Mac qui a déjà des notes, un second Mac vide.

Comptez un dépôt distant par espace à synchroniser. Un espace sans dépôt distant reste sur son Mac.

## Un seul dépôt pour tout, ou un par espace ?

Trois façons de s'organiser :

- **Un seul espace, un seul dépôt** : le plus simple. Un espace unique (par exemple `carnet`, dans `~/Carnet`) où vos domaines sont des dossiers : `pro/`, `perso/`.
- **Plusieurs espaces dans un même dépôt** : le dépôt est cloné dans `~/Carnet`, et chaque espace est un de ses dossiers (`~/Carnet/pro`, `~/Carnet/perso`). Vous gardez la bascule entre espaces, avec une seule synchronisation et une seule clé de chiffrement. Carnet reconnaît son dépôt au dossier `.carnet` placé à sa racine ; il ne touche jamais au dépôt d'un autre projet. Chaque synchronisation envoie les notes de tous les espaces du dépôt.
- **Un dépôt par espace** : utile si une partie seulement doit être chiffrée, partagée avec un autre compte, ou absente de certains Mac.

Pour la deuxième façon, sur le premier Mac : clonez le dépôt (`git clone git@github.com:vous/carnet.git ~/Carnet`), créez `~/Carnet/.carnet` s'il n'existe pas, puis ajoutez dans Carnet un espace par dossier, sans indiquer de dépôt distant. Carnet note la liste de ces espaces dans le dépôt (`.carnet/espaces.json` à sa racine).

Sur les autres Mac, un seul geste suffit : ajoutez un espace, de n'importe quel nom, dans un dossier vide (par exemple `~/Carnet`) avec l'adresse du dépôt. Après le clonage, Carnet lit la liste et remplace cet espace par ceux du dépôt, avec leurs noms. Par la suite, un espace ajouté, renommé ou retiré sur un Mac l'est sur les autres à leur synchronisation suivante ; retirer un espace ne supprime jamais ses fichiers.

Pour ajouter un espace à ce dépôt, « Ajouter un espace... » suffit : Carnet propose un dossier dans le dépôt, et il n'y a pas d'adresse à donner. Un espace créé dans un dossier hors du dépôt (le dialogue le signale) reste sur ce Mac tant qu'il n'a pas son propre dépôt distant.

## Ce qu'il faut

- Carnet installé sur chaque Mac (voir le [README](../README.md#installer)).
- Un compte GitHub.
- Sur chaque Mac, une clé SSH enregistrée dans ce compte GitHub. C'est la voie la plus simple ; un token est possible aussi (voir plus bas).

### Vérifier la clé SSH d'un Mac

Dans le Terminal :

```sh
ssh -T git@github.com
```

Si la réponse commence par « Hi » suivi de votre identifiant, ce Mac est prêt. Sinon, créez une clé et déclarez-la dans GitHub :

```sh
ssh-keygen -t ed25519
pbcopy < ~/.ssh/id_ed25519.pub
```

Collez ensuite la clé dans GitHub > Settings > SSH and GPG keys > New SSH key. Faites-le une fois par Mac : chaque Mac garde sa propre clé.

## Étape 1 : créer un dépôt privé par espace

Sur GitHub, créez un dépôt **privé** et **vide** (sans README, sans licence, sans `.gitignore`) pour chaque espace, par exemple `carnet-pro` et `carnet-perso`. Notez son adresse SSH, de la forme `git@github.com:votre-compte/carnet-pro.git`.

Avec l'outil `gh`, cela se fait en une ligne :

```sh
gh repo create carnet-pro --private
```

## Étape 2 : sur le premier Mac, celui qui a les notes

Pour chaque espace à synchroniser :

1. Affichez l'espace, puis ouvrez le sélecteur d'espace > « Dépôt distant... » (ou le menu Fichier).
2. Collez l'adresse SSH du dépôt et validez.
3. **Si l'espace doit être chiffré, faites-le maintenant, avant le premier envoi** : Fichier > « Chiffrement de l'espace... ». Une fois des notes parties en clair, elles restent lisibles dans l'historique du dépôt.
4. Si vous avez chiffré, **sauvegardez la clé tout de suite** depuis le même dialogue (copie ou export dans un fichier), dans votre gestionnaire de mots de passe. Sans elle, le second Mac ne pourra pas lire l'espace, et la copie sur GitHub est illisible.
5. Lancez Fichier > « Synchroniser maintenant » (Cmd+Maj+S). L'indicateur en haut à droite passe à « À jour ».

## Étape 3 : sur le second Mac

1. Installez Carnet et vérifiez la clé SSH de ce Mac (voir plus haut).
2. Au premier lancement, ou par le sélecteur d'espace > « Ajouter un espace... », donnez :
   - le **même nom** que sur le premier Mac (`pro`, par exemple) ;
   - un dossier vide, par exemple `~/Carnet/pro` ;
   - l'adresse SSH du dépôt dans le champ « Dépôt distant ».
3. Carnet clone le dépôt : vos notes apparaissent.
4. Si l'espace est chiffré, Carnet l'affiche comme « Espace verrouillé » et demande la clé. Collez-la, ou donnez le fichier exporté. Elle est alors rangée dans le Trousseau de ce Mac.

Recommencez pour chaque espace.

Gardez les mêmes noms d'espace sur tous vos Mac : les liens d'un espace à l'autre (`[[perso:Lectures]]`) s'appuient sur ce nom.

## Au quotidien

Carnet synchronise sans que vous ayez à y penser :

- **au lancement**, il récupère ce qui a changé sur le dépôt ;
- **après 5 minutes sans frappe** (réglable dans les réglages, Cmd+,), il enregistre et envoie ;
- **à la fermeture**, il enregistre et envoie aussi.

Une seule habitude à prendre quand vous passez d'un Mac à l'autre :

- sur le Mac que vous quittez, vérifiez que l'indicateur dit « À jour », ou faites Cmd+Maj+S ;
- sur le Mac où vous arrivez, si Carnet était déjà ouvert, faites Cmd+Maj+S. Carnet ne va pas chercher les nouveautés tout seul en cours de session : il le fait au lancement et à chaque envoi.

## Si la même note a changé des deux côtés

Rien n'est écrasé. Si les modifications portent sur des passages différents, elles sont fusionnées automatiquement. Sinon, Carnet affiche les deux versions côte à côte et vous choisissez : celle de ce Mac, celle du dépôt, ou les deux (la version de ce Mac est alors gardée dans une copie). « Annuler la synchronisation » revient à l'état d'avant.

## Ce qui est synchronisé, et ce qui ne l'est pas

| Suit l'espace sur tous les Mac | Reste propre à chaque Mac |
| --- | --- |
| Les notes, images et pièces jointes | La liste des espaces et leur dossier sur le disque (sauf les espaces d'un même dépôt, que le dépôt déclare) |
| L'historique des versions | Les réglages (délai, raccourci de réunion, lancement à l'ouverture de session) |
| Les favoris et les modèles (dossier `.carnet/`) | Les onglets ouverts et les notes récentes |
| Les secrets que vous avez choisi d'ignorer (leur empreinte seulement) | La clé de chiffrement, rangée dans le Trousseau de chaque Mac |

## Sans clé SSH : avec un token GitHub

Utilisez l'adresse `https://github.com/votre-compte/carnet-pro.git` et saisissez un token GitHub dans le dialogue du dépôt distant. Carnet le range dans le Trousseau de macOS et ne l'écrit dans aucun fichier. Un token à accès fin, limité à ces dépôts, avec le droit « Contents » en lecture et écriture, suffit.

## En cas de souci

- **« Accès refusé » ou demande d'authentification qui échoue** : refaites `ssh -T git@github.com` sur ce Mac. Si le Terminal y arrive mais pas Carnet, votre agent SSH n'est déclaré que dans la configuration du shell ; déclarez-le par `IdentityAgent` dans `~/.ssh/config`.
- **« Espace verrouillé »** : la clé de chiffrement manque sur ce Mac. Récupérez-la là où vous l'avez sauvegardée, ou affichez-la sur le premier Mac (Fichier > « Chiffrement de l'espace... »).
- **« Envoi bloqué par un secret »** : une note contient un mot de passe ou un token. Carnet indique la note et la ligne ; retirez le secret, ou acceptez-le par « Ignorer ce secret ».
- **Un verrou Git est signalé** : Carnet ou Git a été interrompu brutalement. Le message indique quoi faire.
- **Un Mac est perdu ou remplacé** : vos notes sont sur GitHub. Retirez la clé SSH de ce Mac dans GitHub, puis refaites l'étape 3 sur le nouveau. Pour un espace chiffré, il vous faut la clé sauvegardée.

Le détail de chaque mécanisme est dans le [guide complet](guide.md).
