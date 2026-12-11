<script lang="ts" module>
  const TRACES = {
    note: "M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z M14 3v5h5 M9 13h6 M9 17h4",
    "note-plus": "M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z M14 3v5h5 M12 11.5v6 M9 14.5h6",
    dossier: "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
    "dossier-ouvert":
      "M3 10V7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v1 M2.5 10h19l-1.6 7.4a2 2 0 0 1-2 1.6H6.1a2 2 0 0 1-2-1.6z",
    "dossier-plus":
      "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z M12 10.5v5 M9.5 13h5",
    "chevron-droit": "M9 6l6 6-6 6",
    "chevron-gauche": "M15 6l-6 6 6 6",
    "chevron-bas": "M6 9l6 6 6-6",
    selecteur: "M8 9.5l4-4 4 4 M8 14.5l4 4 4-4",
    plus: "M12 5v14 M5 12h14",
    corbeille: "M5 7h14 M10 7V4.5h4V7 M7 7l.8 12a1.5 1.5 0 0 0 1.5 1.5h5.4a1.5 1.5 0 0 0 1.5-1.5L17 7 M10.5 11v5.5 M13.5 11v5.5",
    crayon: "M4 20l1-4.5L16.5 4a2.1 2.1 0 0 1 3 3L8.5 19z M14.5 6l3.5 3.5",
    croix: "M6.5 6.5l11 11 M17.5 6.5l-11 11",
    coche: "M5 12.5l4.5 4.5L19 7.5",
    tag: "M4 5h7l9 9-7 7-9-9z M8 9v.2",
    loupe: "M10.5 4.5a6 6 0 1 0 0 12a6 6 0 0 0 0-12z M15 15l4.5 4.5",
    jour: "M5 6h14v13H5z M5 10h14 M9 4v4 M15 4v4",
    calendrier: "M5 6h14v13H5z M5 10h14 M9 4v4 M15 4v4 M9 13.4v.2 M12 13.4v.2 M15 13.4v.2 M9 16.2v.2 M12 16.2v.2",
    carnet: "M7 3h10a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7z M7 3v18 M4.5 7.5h2.5 M4.5 12h2.5 M4.5 16.5h2.5 M11 8.5h5 M11 12.5h3",
    synchro: "M4 12a8 8 0 0 1 13.7-5.6L20 8.5 M20 4v4.5h-4.5 M20 12a8 8 0 0 1-13.7 5.6L4 15.5 M4 20v-4.5h4.5",
    alerte: "M12 4.5l8.5 14.5h-17z M12 10v4.5 M12 17.2v.3",
    etoile: "M12 4l2.4 5.1 5.6.8-4.1 3.9 1 5.6-4.9-2.7-4.9 2.7 1-5.6-4.1-3.9 5.6-.8z",
    cadenas: "M6.5 11h11v8.5h-11z M9 11V8a3 3 0 0 1 6 0v3",
    lien: "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1 M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
    tableau: "M4 5h16v14H4z M4 10h16 M4 14.5h16 M10 5v14",
    // Icônes proposées pour les espaces.
    maison: "M4 11l8-7 8 7 M6 9.5V20h12V9.5 M10 20v-5.5h4V20",
    mallette: "M4 8h16v11H4z M9 8V5.5h6V8 M4 13h16",
    livre: "M5 5.5A2.5 2.5 0 0 1 7.5 3H19v15H7.5A2.5 2.5 0 0 0 5 20.5z M5 20.5A2.5 2.5 0 0 0 7.5 21H19v-3",
    code: "M9 7l-5 5 5 5 M15 7l5 5-5 5",
    base: "M5 6.5c0-1.4 3.1-2.5 7-2.5s7 1.1 7 2.5-3.1 2.5-7 2.5-7-1.1-7-2.5z M5 6.5v11c0 1.4 3.1 2.5 7 2.5s7-1.1 7-2.5v-11 M5 12c0 1.4 3.1 2.5 7 2.5s7-1.1 7-2.5",
    serveur: "M4 5h16v6H4z M4 13h16v6H4z M7.5 8v.2 M7.5 16v.2",
    bouclier: "M12 3.5l7 2.5v5.5c0 4.2-2.8 7.4-7 9-4.2-1.6-7-4.8-7-9V6z",
    terminal: "M4 5h16v14H4z M7.5 9.5l3 2.5-3 2.5 M12.5 15h4",
    globe: "M12 3.5a8.5 8.5 0 1 0 0 17a8.5 8.5 0 0 0 0-17z M3.5 12h17 M12 3.5c2.4 2.3 3.6 5.2 3.6 8.5s-1.2 6.2-3.6 8.5c-2.4-2.3-3.6-5.2-3.6-8.5s1.2-6.2 3.6-8.5z",
    ampoule: "M9.5 17.5h5 M10.5 20.5h3 M9.5 17.5c0-1.3-.5-2.1-1.3-2.9a6 6 0 1 1 7.6 0c-.8.8-1.3 1.6-1.3 2.9",
    personne: "M12 4.5a3.5 3.5 0 1 0 0 7a3.5 3.5 0 0 0 0-7z M5 20c.5-3.5 3.3-5.5 7-5.5s6.5 2 7 5.5",
    graphique: "M4 4.5v15h16 M8 15.5v-4 M12 15.5V8 M16 15.5v-6",
    coeur: "M12 19.5l-6.8-6.7a4.2 4.2 0 0 1 6-6l.8.8.8-.8a4.2 4.2 0 0 1 6 6z",
    fiole: "M9.5 4h5 M10.5 4v5.5L5.5 18a1.5 1.5 0 0 0 1.3 2.2h10.4a1.5 1.5 0 0 0 1.3-2.2L13.5 9.5V4 M8 15h8",
  } as const;

  export type NomIcone = keyof typeof TRACES;
</script>

<script lang="ts">
  let { nom, taille = 16 }: { nom: NomIcone; taille?: number } = $props();
</script>

<svg
  width={taille}
  height={taille}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.7"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={TRACES[nom]} />
</svg>

<style>
  svg {
    flex-shrink: 0;
    display: block;
  }
</style>
