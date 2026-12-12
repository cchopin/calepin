// Messages venus de Rust : modèle français à trous (`{0}`, `{1}`...), puis traduction.
// La table est dans `erreurs-en.json`, rangée par sections : Rust la lit aussi, pour répondre en
// anglais aux commandes des scripts. Dans une section comme entre les sections, les modèles les
// plus précis viennent d'abord : le premier qui reconnaît le message l'emporte.

import sections from "./erreurs-en.json";

export const ERREURS_EN: [string, string][] = sections.flatMap((section) =>
  section.messages.map(([modele, traduction]): [string, string] => [modele, traduction]),
);
