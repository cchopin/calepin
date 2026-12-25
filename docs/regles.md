# Règles du projet

**Français** | [English](regles.en.md)

Ces règles décrivent comment le code de Carnet est écrit et ce qu'il s'interdit. La plupart sont
vérifiées automatiquement : une règle vérifiée ne peut pas être enfreinte sans qu'un test, clippy
ou le compilateur le signale. Changer une règle se fait ici et dans sa vérification, dans le même
commit, avec la raison.

## Avant chaque commit

```sh
npm run check                                   # types de l'interface
npm test                                        # tests et règles de l'interface
cd src-tauri
cargo clippy --all-targets -- -D warnings       # règles Rust
cargo test                                      # tests Rust
```

Le flux GitHub « Contrôle » (`.github/workflows/controle.yml`) relance tout cela à chaque envoi sur
`main`, avec l'audit des dépendances (`npm audit`, `cargo audit`). Si GitHub ne trouve aucune machine
pour l'exécuter, le flux « Relance » (`.github/workflows/relance.yml`) le relance, deux fois au plus.

## Sécurité

| Règle | Pourquoi | Vérification |
|---|---|---|
| L'interface n'interprète jamais de texte comme du code : pas de `{@html}`, `eval`, `new Function`. | Une note peut contenir n'importe quoi, y compris du texte collé ou reçu d'un dépôt partagé. | `regles.test.ts` |
| `innerHTML` ne sert qu'à deux endroits : l'export (HTML produit par `corpsHtml`, qui échappe le HTML des notes et ne garde que les balises des blocs repliables, réécrites sans attribut) et les diagrammes (SVG de Mermaid en mode « strict », sans libellés HTML). | Tout autre usage ouvrirait une injection. | `regles.test.ts` |
| Un document exporté ne garde que les liens vers le web, le mail ou une adresse relative. | Un lien `javascript:` écrit dans une note s'exécuterait chez la personne qui ouvre le fichier. | `export.test.ts` |
| Un lien de note ne s'ouvre que s'il commence par `http`, `https` ou `mailto`. | Les autres schémas lancent des applications du système. | `liens.test.ts`, `regles.test.ts` |
| Une pièce jointe exécutable n'est jamais ouverte : Carnet la montre dans le Finder. Un lien symbolique est jugé sur le fichier qu'il vise. | Un clic dans une note ne doit rien lancer. | `fichiers.rs` (tests) |
| L'interface ne parle pas au réseau. Seul Rust le fait, et seulement vers GitHub. | « Aucune dépendance réseau hors GitHub. Aucune télémétrie. » | `regles.test.ts` (hôtes cités, `fetch` interdit, politique de contenu) |
| La politique de contenu n'autorise ni script en ligne, ni `eval`, ni adresse du web ; le protocole `asset` ne sert aucun fichier. | Dernière barrière si une injection passait. | `regles.test.ts` |
| Les droits de l'interface (`capabilities/default.json`) sont une liste fermée. | Un droit ajouté doit être voulu. | `regles.test.ts` |
| Tout chemin reçu de l'interface passe par `fichiers::resoudre`, qui refuse ce qui sort de l'espace, liens symboliques compris. | Une commande ne doit jamais lire ni écrire hors des espaces. | `fichiers.rs` (tests) |
| Toute écriture dans un espace passe par `fichiers` (`ecrire`, `ecrire_octets`, `creer_dossiers`) ou crée un fichier neuf (`create_new`). Un lien symbolique n'est jamais suivi vers l'extérieur, même si sa cible manque ; le fichier temporaire est toujours neuf. | Un espace reçu (archive, dépôt) peut contenir des liens vers `~/.zshrc` ou un dossier de lancement automatique : y écrire ferait exécuter du code. | `tests/espace_piege.rs`, `fichiers.rs` (tests), `regles.test.ts` |
| Aucune ligne de note ne fige Carnet : les analyses lisent une ligne en un temps proportionnel à sa longueur, ou s'arrêtent à une taille fixée. | Une note reçue pourrait sinon bloquer la fenêtre ou la recherche. | `tests/hostile.rs`, `titres.test.ts`, `repliable.test.ts` |
| Une adresse de dépôt qui contient un mot de passe ou un token est refusée. | Elle serait écrite en clair dans la configuration. | `git.rs` (tests) |
| Un espace chiffré le reste : si le réglage de chiffrement disparaît du dépôt distant ou change de clé, la synchronisation s'arrête. | Qui peut écrire dans le dépôt ferait sinon partir les notes suivantes en clair. | `tests/chiffrement.rs` |
| L'import d'un coffre Obsidian ne fait que lire le coffre, ne suit aucun lien symbolique et n'écrit que des fichiers neufs dans un dossier vide. Un échec ne retire que ce que l'import a créé. | Une conversion ratée ne doit rien faire perdre. | `tests/obsidian.rs` |
| Un fichier importé n'est jamais exécutable, garde sa marque « téléchargé d'Internet » et n'est pas plus lisible que l'original. Son nom est encodé dans les liens. | Un coffre reçu ne doit ni contourner les avertissements du système, ni déguiser une adresse en fichier. | `tests/obsidian.rs` |
| L'arborescence et la recherche ne suivent pas les liens symboliques. | Un lien peut mener hors de l'espace ou tourner en rond. | `tests/espace_piege.rs` |
| Une page HTML exportée porte une politique de contenu qui interdit les scripts. | Elle s'ouvre hors de Carnet, sans ses barrières. | `export.test.ts` |
| Les hooks et `core.fsmonitor` d'un dépôt ne sont jamais lancés. Un dépôt dont la configuration locale peut lancer un autre programme, ou mener Git hors du dossier, est refusé (`git::verifier_configuration`). | Un dossier reçu avec son `.git` exécuterait du code dès la lecture de son état. | `tests/espace_piege.rs`, `git.rs` (tests), `regles.test.ts` |
| Les commandes pour les scripts (`carnet notes`, `carnet write`...) n'ouvrent aucun port et ne touchent qu'aux notes `.md` et aux dossiers visibles des espaces : ni `.git`, ni `.carnet`, ni `.gitattributes`, ni les pièces jointes, ni la configuration. Un espace verrouillé est refusé. Le texte à écrire peut venir de l'entrée standard. `carnet sync` passe par la même synchronisation que l'application, détection de secrets comprise. | Un script ne doit pouvoir ni sortir d'un espace, ni défaire son chiffrement, ni envoyer un secret, ni être appelé par une page web. | `cli.rs` (tests), `tests/cli.rs` |
| Une opération Git prend le verrou du dépôt (`git::verrouiller`, un fichier du dossier de configuration), dans l'application comme en ligne de commande. | Deux programmes qui synchronisent le même dépôt de front le laisseraient dans un état inattendu. | `commandes.rs`, `cli.rs` |
| Les programmes externes (git, curl, security) sont lancés par `systeme::commande`, avec des arguments séparés, jamais par un interpréteur de commandes. | Pas d'injection de commande. | `regles.test.ts` |
| Git n'accepte que les transports `https`, `ssh` et `file`, ne pose jamais de question, et les adresses de dépôt sont validées (`git::valider_url`). | Une adresse `ext::` ou commençant par `-` exécuterait une commande. | `git.rs` (tests), `regles.test.ts` |
| curl est celui du système, limité à `https`, sans fichier de configuration personnel. | Pas de redirection vers un autre protocole. | `regles.test.ts` |
| Les tokens et les clés vivent dans le Trousseau (ou le Gestionnaire d'identification, ou le trousseau du bureau sous Linux, où Carnet est lui-même l'assistant d'identification de Git). Ils passent aux programmes par l'environnement ou l'entrée standard, jamais par les arguments, et sont masqués dans les messages d'erreur. | Les arguments d'un programme sont visibles des autres. | `partage.rs`, `git.rs`, `identifiants.rs` (tests) |
| Une nouvelle version n'est installée que depuis la page des versions du dépôt (sous son nom, `cchopin/carnet`, ou sous l'ancien, `cchopin/calepin`), après vérification de l'empreinte ; sous macOS, aussi de la signature et du numéro de version ; sous Linux et Windows, du début du fichier, qui doit être celui d'une AppImage ou d'un programme Windows. La version est redemandée à GitHub, jamais reprise de l'interface. | L'installation remplace l'application. | `maj.rs` (tests) |
| Le code `unsafe` est réservé aux deux ponts vers macOS (`calendrier.rs`, `pdf.rs`), et chaque bloc porte un commentaire `SAFETY`. | Le reste du code garde les garanties de Rust. | clippy (`undocumented_unsafe_blocks`), `regles.test.ts` |
| Les actions des flux GitHub sont épinglées par leur empreinte, et un flux ne peut que lire le dépôt, sauf la tâche de publication et le flux « Relance », qui ne peut que relancer une exécution. | Une étiquette d'action peut être déplacée. | `regles.test.ts` |
| Les dépendances sont auditées à chaque envoi. | Une faille connue doit être vue le jour même. | flux « Contrôle » |
| Entre deux envois, GitHub surveille le dépôt : alertes Dependabot, détection de secrets avec refus à l'envoi, analyse du code. | Une faille publiée ou un token envoyé par erreur doivent être signalés sans attendre le prochain envoi. | réglages du dépôt, `.github/dependabot.yml` |

Les droits accordés à l'interface, et leur raison :

- `core:default` : événements et fenêtres de base.
- `core:window:allow-destroy`, `core:window:allow-start-dragging` : fermer la fenêtre, la déplacer par la barre d'onglets.
- `core:webview:allow-set-webview-zoom` : agrandir et réduire le texte.
- `dialog:default` : choisir un dossier ou un fichier, confirmer une suppression.
- `opener:allow-open-url`, `opener:allow-default-urls` : ouvrir un lien dans le navigateur ou la messagerie.

## Qualité du code

- **TypeScript strict** : `strict`, `noUnusedLocals`, `noUnusedParameters`, `noImplicitOverride`, `noFallthroughCasesInSwitch`. Pas de `any`, pas de `@ts-ignore`. Vérifié par `npm run check` et `regles.test.ts`.
- **Clippy sans avertissement**, avec les règles de `Cargo.toml` : pas de `dbg!`, `todo!`, `unimplemented!`, pas d'écriture sur la sortie standard hors des réponses des commandes pour les scripts (`carnet deverrouiller` et `cli.rs`).
- **Pas de code mort** : une fonction qui ne sert qu'à ses tests est retirée avec eux. Les commandes déclarées côté Rust sont exactement celles que l'interface appelle (`regles.test.ts`).
- **Fonctions courtes** : une fonction qui dépasse une soixantaine de lignes est découpée, sauf si elle n'est qu'une liste (table de traductions, liste de notes, styles).
- **Erreurs** : une commande renvoie un `Resultat`, avec un message qui dit quoi faire. `unwrap` est réservé aux verrous et aux expressions régulières constantes. Tout nouveau message a sa traduction anglaise (`langue.test.ts`).
- **Tests** : la logique métier a des tests unitaires. Les essais ne touchent jamais les données réelles : variables `CARNET_CONFIG_DIR`, `CARNET_TROUSSEAU_ESSAI`, `CARNET_EXPORTS_ESSAI`, `CARNET_EXEMPLE_ESSAI`.
- **Commentaires** : ils disent pourquoi, pas quoi.

## Textes de l'interface

- Pas de tiret long, pas d'émoticône, majuscule seulement à la première lettre.
- Les commandes pour les scripts sont en anglais dans les deux langues (noms, options, clés du JSON, messages d'erreur, aide), pour qu'un script marche partout. Le code reste en français : les clés sont traduites à la sortie (`cli.rs`) et les erreurs par la table de l'interface, `src/lib/langues/erreurs-en.json`, que Rust lit aussi.
- Tout texte passe par `tr("...")`, le français servant de clé, et a sa traduction dans `src/lib/langues/en.ts`.

Vérifié par `regles.test.ts` et `langue.test.ts`.

## Dépôt

- Messages de commit en français : `type: description`.
- README, CHANGELOG, `docs/guide.md` et `docs/cli.fr.md` sont tenus à jour avec le code.
- La documentation existe en français et en anglais : une page et sa version `.en.md` changent dans le même commit. La ligne de commande fait exception pour le nom : `docs/cli.fr.md` en français, `docs/cli.md` en anglais.
