# Détection de secrets

Des notes de travail finissent par contenir des choses qui ne devraient pas quitter l'ordinateur. Avant chaque enregistrement dans l'historique, Carnet examine les notes ajoutées ou modifiées et cherche :

- les tokens GitHub, les clés AWS et Azure ;
- les clés privées ;
- les chaînes de connexion avec mot de passe ;
- les mots de passe et clés d'API écrits en clair.

Si quelque chose est trouvé, rien n'est enregistré ni envoyé, et un dialogue indique la note et la ligne.

## Pendant la frappe

Une ligne qui contient un secret est surlignée en rouge dans l'éditeur, avec la règle en infobulle : inutile d'attendre la synchronisation pour le voir.

## Si c'est une fausse alerte

« Ignorer ce secret » l'accepte durablement. Seule une empreinte est consignée, jamais la valeur.

Un mot de passe n'est signalé que s'il en a l'allure : au moins huit caractères, des lettres mêlées de chiffres ou de symboles. Écrire « mot de passe : inchangé » ne bloque rien.

## Ce que ça ne remplace pas

Le bon endroit pour un mot de passe est un gestionnaire de mots de passe. Dans une note, écrivez où il se trouve, pas ce qu'il vaut.

## À essayer

- [ ] Sur la ligne vide ci-dessous, taper « mot de passe : » suivi de dix caractères mêlant lettres et chiffres, et regarder la ligne rougir
- [ ] Effacer la ligne ensuite

Suite : [[Chiffrement]].
