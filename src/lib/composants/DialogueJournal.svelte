<script lang="ts">
  import { tick } from "svelte";
  import { jour } from "../actions";
  import { annuaire, etat, journal } from "../etat.svelte";
  import { dateDe, decaler, grilleDuMois, joursDuJournal, memeMois } from "../journal";
  import { locale, tr } from "../langue";
  import Icone from "./Icone.svelte";

  const aujourdhui = jour(new Date());
  /** Jour qui porte le clavier ; le mois affiché est le sien. */
  let vise = $state(aujourdhui);
  let grille: HTMLDivElement | undefined = $state();

  const semaines = $derived(grilleDuMois(vise));
  // Relu quand la liste des notes change.
  const avecNote = $derived.by(() => {
    void etat.revision;
    return etat.espaceActif ? joursDuJournal(annuaire(etat.espaceActif).chemins) : new Set<string>();
  });

  const majuscule = (texte: string) => texte.charAt(0).toUpperCase() + texte.slice(1);
  const titreMois = $derived(majuscule(new Intl.DateTimeFormat(locale(), { month: "long", year: "numeric" }).format(dateDe(vise))));
  const enTetes = grilleDuMois("2026-12-07")[1].map((j) => ({
    court: new Intl.DateTimeFormat(locale(), { weekday: "short" }).format(dateDe(j)).replace(".", ""),
    long: new Intl.DateTimeFormat(locale(), { weekday: "long" }).format(dateDe(j)),
  }));
  const dateLongue = (j: string) => majuscule(new Intl.DateTimeFormat(locale(), { dateStyle: "full" }).format(dateDe(j)));
  const libelle = (j: string) => (avecNote.has(j) ? tr("{0}, note déjà écrite", dateLongue(j)) : dateLongue(j));

  const fermer = () => (etat.dialogueJournal = false);

  function choisir(j: string) {
    fermer();
    void journal(j);
  }

  async function viser(j: string) {
    vise = j;
    await tick();
    grille?.querySelector<HTMLButtonElement>(`[data-jour="${j}"]`)?.focus();
  }

  const PAS: Record<string, [number, number]> = {
    ArrowLeft: [-1, 0],
    ArrowRight: [1, 0],
    ArrowUp: [-7, 0],
    ArrowDown: [7, 0],
    PageUp: [0, -1],
    PageDown: [0, 1],
  };

  function surTouche(e: KeyboardEvent) {
    if (e.key === "Escape") {
      fermer();
      return;
    }
    const pas = PAS[e.key];
    if (!pas || e.metaKey || e.ctrlKey || e.altKey) return;
    e.preventDefault();
    void viser(decaler(vise, pas[0], pas[1]));
  }
</script>

<svelte:window onkeydown={surTouche} />

<div class="voile" role="presentation" onclick={fermer}>
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="dialogue" role="dialog" aria-modal="true" tabindex="-1" aria-labelledby="titre-dialogue-journal" onclick={(e) => e.stopPropagation()}>
    <h2 id="titre-dialogue-journal">{tr("Journal à une date")}</h2>
    <div class="mois">
      <button class="fleche" title={tr("Mois précédent")} aria-label={tr("Mois précédent")} onclick={() => void viser(decaler(vise, 0, -1))}>
        <Icone nom="chevron-gauche" taille={14} />
      </button>
      <strong aria-live="polite">{titreMois}</strong>
      <button class="fleche" title={tr("Mois suivant")} aria-label={tr("Mois suivant")} onclick={() => void viser(decaler(vise, 0, 1))}>
        <Icone nom="chevron-droit" taille={14} />
      </button>
    </div>
    <div class="grille" role="grid" aria-labelledby="titre-dialogue-journal" bind:this={grille}>
      <div class="semaine" role="row">
        {#each enTetes as enTete (enTete.long)}
          <span class="entete" role="columnheader" aria-label={enTete.long}>{enTete.court}</span>
        {/each}
      </div>
      {#each semaines as semaine (semaine[0])}
        <div class="semaine" role="row">
          {#each semaine as j (j)}
            <!-- svelte-ignore a11y_autofocus -->
            <button
              class="jour"
              class:hors={!memeMois(j, vise)}
              class:aujourdhui={j === aujourdhui}
              class:note={avecNote.has(j)}
              role="gridcell"
              data-jour={j}
              tabindex={j === vise ? 0 : -1}
              autofocus={j === vise}
              aria-label={libelle(j)}
              aria-current={j === aujourdhui ? "date" : undefined}
              title={libelle(j)}
              onclick={() => choisir(j)}
            >
              {Number(j.slice(8))}
            </button>
          {/each}
        </div>
      {/each}
    </div>
    <p>{tr("Un point marque les jours qui ont déjà une note. Les autres sont créés à l'ouverture.")}</p>
    <div class="boutons">
      <button onclick={() => void viser(aujourdhui)}>{tr("Revenir à aujourd'hui")}</button>
      <span class="pousse"></span>
      <button onclick={fermer}>{tr("Annuler")}</button>
    </div>
  </div>
</div>

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 14vh;
    background: rgba(0, 0, 0, 0.3);
  }
  .dialogue {
    width: min(340px, 92vw);
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    background: var(--fond);
    border: 1px solid var(--bord);
    border-radius: 10px;
    box-shadow: 0 12px 40px rgba(0, 0, 0, 0.3);
    outline: none;
  }
  h2 {
    margin: 0;
    font-size: 15px;
  }
  .mois {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .mois strong {
    flex: 1;
    text-align: center;
  }
  .fleche {
    display: flex;
    padding: 5px 7px;
  }
  .grille {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .semaine {
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 2px;
  }
  .entete {
    padding: 2px 0 4px;
    color: var(--texte-discret);
    font-size: 11.5px;
    text-align: center;
  }
  .jour {
    position: relative;
    height: 34px;
    padding: 0;
    border-color: transparent;
    background: transparent;
    font-variant-numeric: tabular-nums;
  }
  .jour:hover {
    background: var(--fond-survol);
  }
  .jour.hors {
    color: var(--texte-discret);
    opacity: 0.6;
  }
  .jour.aujourdhui {
    border-color: var(--accent);
    font-weight: 600;
  }
  .jour.note::after {
    content: "";
    position: absolute;
    left: 50%;
    bottom: 3px;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 2px;
    background: var(--accent);
  }
  p {
    margin: 0;
    color: var(--texte-discret);
    font-size: 12px;
    line-height: 1.5;
  }
  .boutons {
    display: flex;
    gap: 8px;
  }
  .pousse {
    flex: 1;
  }
</style>
