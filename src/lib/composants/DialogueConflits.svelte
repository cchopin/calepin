<script lang="ts">
  import { tr } from "../langue";
  import { s } from "../plateforme";
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { comparer } from "../diff";
  import { etat } from "../etat.svelte";
  import { appliquerBilan, signalerErreur, synchro } from "../synchro.svelte";

  let { espace }: { espace: string } = $props();

  let conflits = $state<api.Conflit[]>([]);
  let resolus = $state(0);
  let occupe = $state(true);
  let erreur = $state<string | null>(null);
  const courant = $derived(conflits[0]);
  const comparaison = $derived(
    courant && courant.locale !== null && courant.distante !== null
      ? comparer(courant.locale, courant.distante)
      : null,
  );
  const nomEspace = $derived(etat.espaces.find((e) => e.id === espace)?.nom ?? espace);

  let versions = $state<HTMLElement>();

  // Chaque volet s'ouvre sur sa première différence.
  $effect(() => {
    if (!courant) return;
    void tick().then(() => {
      for (const volet of versions?.querySelectorAll(".texte") ?? []) {
        volet.querySelector(".change")?.scrollIntoView({ block: "center" });
      }
    });
  });

  const fermer = () => (synchro.conflits = null);
  const texte = (e: unknown) => (typeof e === "string" ? e : String(e));

  /** Termine la synchronisation ; un nouveau conflit peut apparaître, il est alors présenté. */
  async function reprendre() {
    // Fermer le dialogue vide la propriété `espace` : elle est lue avant.
    const id = espace;
    try {
      const bilan = await api.continuerSynchro(id);
      appliquerBilan(id, bilan, false);
      if (bilan.issue === "conflit") {
        conflits = await api.listerConflits(id);
        return;
      }
      fermer();
      if (bilan.issue === "secrets") synchro.secrets = id;
    } catch (e) {
      // Conflit réglé mais envoi impossible (hors ligne par exemple) : il sera retenté.
      signalerErreur(id, e);
      try {
        const lu = await api.etatSynchro(id);
        if (synchro.suivis[id]) synchro.suivis[id].etat = lu;
        if (!lu.conflit) fermer();
        else erreur = texte(e);
      } catch {
        erreur = texte(e);
      }
    }
  }

  async function executer(action: () => Promise<void>) {
    if (occupe) return;
    occupe = true;
    erreur = null;
    try {
      await action();
    } catch (e) {
      erreur = texte(e);
    } finally {
      occupe = false;
    }
  }

  const choisir = (choix: api.Choix) =>
    executer(async () => {
      if (!courant) return;
      await api.resoudreConflit(espace, courant.chemin, choix);
      conflits = conflits.slice(1);
      resolus++;
      if (conflits.length === 0) await reprendre();
    });

  const abandonner = () =>
    executer(async () => {
      const id = espace;
      const lu = await api.abandonnerSynchro(id);
      if (synchro.suivis[id]) synchro.suivis[id].etat = lu;
      fermer();
    });

  onMount(async () => {
    try {
      conflits = await api.listerConflits(espace);
      if (conflits.length === 0) await reprendre();
    } catch (e) {
      erreur = texte(e);
    } finally {
      occupe = false;
    }
  });
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") fermer();
  }}
/>

<div class="voile" role="presentation">
  <div class="dialogue" role="dialog" aria-modal="true" aria-labelledby="titre-dialogue-conflits">
    <header>
      <h2 id="titre-dialogue-conflits">{tr("Conflit de synchronisation")}</h2>
      {#if courant}
        <span class="compte">{tr("{0} sur {1}", resolus + 1, resolus + conflits.length)}</span>
      {/if}
    </header>

    {#if courant}
      <p>
        <strong>{courant.chemin}</strong> {tr("(espace {0}) a été modifié sur ce Mac et dans le dépôt distant. Rien n'est écrasé tant que vous n'avez pas choisi.", nomEspace)}
      </p>
      <div class="versions" bind:this={versions}>
        {#each [{ titre: tr("Sur ce Mac"), contenu: courant.locale, lignes: comparaison?.gauche, choix: "locale" }, { titre: tr("Dans le dépôt distant"), contenu: courant.distante, lignes: comparaison?.droite, choix: "distante" }] as cote (cote.choix)}
          <section>
            <h3>{cote.titre}</h3>
            {#if courant.binaire}
              <div class="absent">{tr("Fichier non textuel : son contenu ne peut pas être affiché.")}</div>
            {:else if cote.contenu === null}
              <div class="absent">{tr("Fichier supprimé de ce côté.")}</div>
            {:else}
              <div class="texte">
                {#each cote.lignes ?? cote.contenu.split("\n").map((l) => ({ texte: l, change: false })) as ligne, i (i)}
                  <div class="ligne" class:change={ligne.change}>{ligne.texte || " "}</div>
                {/each}
              </div>
            {/if}
            <button disabled={occupe} onclick={() => void choisir(cote.choix as api.Choix)}>{tr("Garder cette version")}</button>
          </section>
        {/each}
      </div>
    {:else if occupe}
      <p>{tr("Reprise de la synchronisation...")}</p>
    {:else if !erreur}
      <p>{tr("Aucun conflit en attente.")}</p>
    {/if}

    {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}

    <footer>
      <button
        disabled={occupe}
        title={tr("L'espace revient à son état d'avant la synchronisation. Le conflit se représentera à la prochaine.")}
        onclick={() => void abandonner()}
      >
        {tr("Annuler la synchronisation")}
      </button>
      <span class="pousse"></span>
      <button onclick={fermer}>{tr("Plus tard")}</button>
      {#if courant}
        <button
          class="principal"
          disabled={occupe}
          title={tr("La version du dépôt distant garde le nom de la note ; celle de ce Mac est conservée dans une copie à côté.")}
          onclick={() => void choisir("deux")}
        >
          {tr("Garder les deux")}
        </button>
      {/if}
    </footer>
  </div>
</div>

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 10;
    display: grid;
    place-items: center;
    background: rgba(0, 0, 0, 0.3);
  }
  .dialogue {
    width: min(980px, 94vw);
    max-height: 88vh;
    padding: 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    background: var(--fond);
    border: 1px solid var(--bord);
    border-radius: 10px;
    box-shadow: 0 12px 40px rgba(0, 0, 0, 0.3);
  }
  header {
    display: flex;
    align-items: baseline;
    gap: 10px;
  }
  h2 {
    margin: 0;
    font-size: 15px;
  }
  .compte {
    color: var(--texte-discret);
    font-size: 12px;
  }
  p {
    margin: 0;
    color: var(--texte-discret);
    line-height: 1.5;
  }
  p strong {
    color: var(--texte);
  }
  .versions {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
    min-height: 0;
    flex: 1;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
    min-height: 0;
  }
  h3 {
    margin: 0;
    font-size: 12px;
    font-weight: 600;
    color: var(--texte-discret);
  }
  .texte,
  .absent {
    flex: 1;
    min-height: 140px;
    max-height: 52vh;
    overflow: auto;
    padding: 8px 0;
    border: 1px solid var(--bord);
    border-radius: 8px;
    background: var(--code-fond);
  }
  .texte {
    font-family: ui-monospace, "SF Mono", Menlo, monospace;
    font-size: 12px;
    line-height: 1.55;
    user-select: text;
    -webkit-user-select: text;
    cursor: text;
  }
  .ligne {
    padding: 0 10px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    border-left: 3px solid transparent;
  }
  .ligne.change {
    background: color-mix(in srgb, var(--attente) 20%, transparent);
    border-left-color: var(--attente);
  }
  .absent {
    display: grid;
    place-items: center;
    padding: 8px 16px;
    text-align: center;
    color: var(--texte-discret);
  }
  section button {
    align-self: flex-start;
  }
  .erreur {
    color: var(--erreur-texte);
  }
  footer {
    display: flex;
    gap: 8px;
  }
  .pousse {
    flex: 1;
  }
</style>
