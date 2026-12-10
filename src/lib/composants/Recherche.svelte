<script lang="ts">
  import { tr } from "../langue";
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { dossierParent, nomDeBase, titre } from "../chemins";
  import { enregistrerTout, etat, ouvrirA, signaler } from "../etat.svelte";
  import { decouper } from "../palette";

  // La dernière recherche revient à la réouverture, tant que Carnet reste ouvert.
  let requete = $state(sessionStorage.getItem("recherche") ?? "");
  // La recherche porte d'abord sur l'espace affiché ; « Tous les espaces » reste au choix.
  let espace = $state(etat.espaceActif ?? "");
  let resultats = $state<api.Trouve[]>([]);
  let cherche = $state(false);
  let choisie = $state(0);
  let champ: HTMLInputElement;
  let liste: HTMLDivElement;
  let demande = 0;

  const fermer = () => (etat.recherche = false);
  const nomEspace = (id: string) => etat.espaces.find((e) => e.id === id)?.nom ?? id;

  onMount(async () => {
    champ.focus();
    champ.select();
    // Ce qui vient d'être tapé dans les notes ouvertes doit se retrouver.
    await enregistrerTout();
    void chercher();
  });

  async function chercher() {
    const numero = ++demande;
    sessionStorage.setItem("recherche", requete);
    if (requete.trim() === "") {
      resultats = [];
      cherche = false;
      return;
    }
    try {
      const trouves = await api.rechercher(requete, espace || null);
      if (numero !== demande) return;
      resultats = trouves;
      cherche = true;
      choisie = 0;
    } catch (e) {
      signaler(e);
    }
  }

  let minuterie: ReturnType<typeof setTimeout>;
  function saisie() {
    clearTimeout(minuterie);
    minuterie = setTimeout(() => void chercher(), 120);
  }

  function ouvrir(resultat: api.Trouve | undefined, ligne?: number) {
    if (!resultat) return;
    fermer();
    void ouvrirA(resultat.espace, resultat.chemin, ligne ?? resultat.extraits[0]?.ligne);
  }

  async function touche(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      fermer();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const n = resultats.length;
      if (n === 0) return;
      choisie = (choisie + (e.key === "ArrowDown" ? 1 : n - 1)) % n;
      await tick();
      liste.querySelector(".choisie")?.scrollIntoView({ block: "nearest" });
    } else if (e.key === "Enter") {
      e.preventDefault();
      ouvrir(resultats[choisie]);
    }
  }
</script>

<div class="voile" role="presentation" onclick={fermer}>
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="recherche" role="dialog" aria-modal="true" aria-label={tr("Rechercher dans les notes")} tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={touche}>
    <div class="barre">
      <input
        bind:this={champ}
        bind:value={requete}
        oninput={saisie}
        type="text"
        spellcheck="false"
        autocomplete="off"
        placeholder={tr("Rechercher dans les notes")}
      />
      <select bind:value={espace} onchange={() => void chercher()} aria-label={tr("Espace")}>
        <option value="">{tr("Tous les espaces")}</option>
        {#each etat.espaces as e (e.id)}<option value={e.id}>{e.nom}</option>{/each}
      </select>
    </div>
    <div class="liste" bind:this={liste}>
      {#each resultats as resultat, i (resultat.espace + ":" + resultat.chemin)}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="resultat" class:choisie={i === choisie} onmousemove={() => (choisie = i)}>
          <button class="note" onclick={() => ouvrir(resultat)}>
            <strong>{titre(nomDeBase(resultat.chemin))}</strong>
            <span>{[nomEspace(resultat.espace), dossierParent(resultat.chemin)].filter(Boolean).join(" / ")}</span>
            {#if resultat.lignes > resultat.extraits.length}
              <span class="compte">{tr("{0} lignes", resultat.lignes)}</span>
            {/if}
          </button>
          {#each resultat.extraits as extrait (extrait.ligne)}
            <button class="extrait" title={tr("Ouvrir la note à cette ligne")} onclick={() => ouvrir(resultat, extrait.ligne)}>
              <span class="numero">{extrait.ligne}</span>
              <span class="texte">
                {#each decouper(extrait.texte, extrait.marques) as morceau}{#if morceau.marque}<mark>{morceau.texte}</mark>{:else}{morceau.texte}{/if}{/each}
              </span>
            </button>
          {/each}
        </div>
      {:else}
        <p>
          {#if cherche}
            {tr("Aucune note ne contient ces mots.")}
          {:else}
            {tr("Tous les mots tapés doivent être dans la note. Les accents et les majuscules ne comptent pas ; des guillemets cherchent une expression exacte.")}
          {/if}
        </p>
      {/each}
    </div>
  </div>
</div>

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 20;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 9vh;
    background: rgba(0, 0, 0, 0.3);
  }
  .recherche {
    width: min(720px, 94vw);
    display: flex;
    flex-direction: column;
    background: var(--fond-flottant);
    border: 1px solid var(--bord);
    border-radius: 12px;
    box-shadow: 0 16px 48px rgba(0, 0, 0, 0.35);
    overflow: hidden;
    outline: none;
  }
  .barre {
    display: flex;
    align-items: center;
    gap: 8px;
    padding-right: 10px;
    border-bottom: 1px solid var(--bord);
  }
  input[type="text"]:focus-visible {
    outline: none;
  }
  input[type="text"] {
    flex: 1;
    min-width: 0;
    padding: 14px 16px;
    font-size: 15px;
    border: none;
    border-radius: 0;
    background: transparent;
    color: var(--texte);
    outline: none;
    box-shadow: none;
  }
  .liste {
    max-height: min(520px, 68vh);
    overflow: auto;
    padding: 6px;
  }
  .resultat {
    padding: 4px;
    border-radius: 8px;
  }
  .resultat.choisie {
    background: var(--fond-survol);
  }
  .resultat button {
    width: 100%;
    display: flex;
    align-items: baseline;
    gap: 10px;
    border: none;
    background: transparent;
    text-align: left;
    box-shadow: none;
    border-radius: 6px;
  }
  .note {
    padding: 5px 8px;
  }
  .note span {
    font-size: 12px;
    color: var(--texte-discret);
  }
  .note .compte {
    margin-left: auto;
  }
  .extrait {
    padding: 3px 8px;
    font-size: 12.5px;
    color: var(--texte-discret);
  }
  .extrait:hover {
    background: var(--fond-actif);
  }
  .numero {
    flex: none;
    width: 30px;
    text-align: right;
    font-variant-numeric: tabular-nums;
    opacity: 0.7;
  }
  .texte {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  mark {
    background: var(--accent-doux);
    color: var(--texte);
    font-weight: 600;
    border-radius: 3px;
    padding: 0 1px;
  }
  p {
    margin: 0;
    padding: 14px 10px;
    color: var(--texte-discret);
    line-height: 1.5;
  }
</style>
