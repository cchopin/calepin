<script lang="ts">
  import { locale, tr } from "../langue";
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { nomDeBase, titre } from "../chemins";
  import { comparer } from "../diff";
  import { enregistrer, etat, informer, ongletActif, pont } from "../etat.svelte";

  // La note est celle de l'onglet actif à l'ouverture ; le dialogue ne suit pas un changement d'onglet.
  const onglet = ongletActif();
  const nom = onglet ? titre(nomDeBase(onglet.chemin)) : "";

  let versions = $state<api.Version[]>([]);
  let choisie = $state<api.Version | null>(null);
  let ancien = $state<string | null>(null);
  let actuel = $state("");
  let charge = $state(false);
  let occupe = $state(false);
  let erreur = $state<string | null>(null);
  let volets = $state<HTMLElement>();

  const comparaison = $derived(ancien === null ? null : comparer(ancien, actuel));
  const identique = $derived(ancien !== null && ancien === actuel);
  const differences = $derived(
    comparaison ? comparaison.gauche.filter((l) => l.change).length + comparaison.droite.filter((l) => l.change).length : 0,
  );

  const texte = (e: unknown) => (typeof e === "string" ? e : e instanceof Error ? e.message : String(e));
  const fermer = () => (etat.dialogueHistorique = false);

  const jour = new Intl.DateTimeFormat(locale(), { weekday: "short", day: "numeric", month: "long", year: "numeric" });
  const heure = new Intl.DateTimeFormat(locale(), { hour: "2-digit", minute: "2-digit" });
  const dater = (iso: string) => {
    const date = new Date(iso);
    return Number.isNaN(date.getTime()) ? iso : tr("{0} à {1}", jour.format(date), heure.format(date));
  };

  onMount(async () => {
    if (!onglet) return fermer();
    try {
      await enregistrer(onglet.id);
      actuel = pont.texte(onglet.id) ?? onglet.contenu;
      versions = await api.historiqueNote(onglet.espace, onglet.chemin);
      if (versions.length > 0) await choisir(versions[0]);
    } catch (e) {
      erreur = texte(e);
    } finally {
      charge = true;
    }
  });

  async function choisir(version: api.Version) {
    if (!onglet) return;
    choisie = version;
    erreur = null;
    try {
      const lu = await api.versionNote(onglet.espace, version.commit, version.chemin);
      // Une réponse arrivée après un autre choix est ignorée.
      if (choisie !== version) return;
      ancien = lu;
      await tick();
      for (const volet of volets?.querySelectorAll(".texte") ?? []) {
        (volet.querySelector(".change") ?? volet.firstElementChild)?.scrollIntoView({ block: "center" });
      }
    } catch (e) {
      if (choisie === version) {
        ancien = null;
        erreur = texte(e);
      }
    }
  }

  async function restaurer() {
    if (!onglet || ancien === null || occupe) return;
    occupe = true;
    erreur = null;
    try {
      // Le texte actuel entre d'abord dans l'historique : la restauration ne fait rien perdre.
      await enregistrer(onglet.id);
      await api.enregistrerVersion(onglet.espace).catch(() => {});
      await api.ecrireNote(onglet.espace, onglet.chemin, ancien);
      pont.remplacer(onglet.id, ancien);
      onglet.contenu = ancien;
      onglet.modifie = false;
      informer(tr("Version du {0} restaurée.", choisie ? dater(choisie.date) : ""));
      fermer();
    } catch (e) {
      erreur = texte(e);
    } finally {
      occupe = false;
    }
  }

  function clavier(e: KeyboardEvent) {
    if (e.key === "Escape") return fermer();
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    const i = versions.findIndex((v) => v === choisie);
    const suivante = versions[i + (e.key === "ArrowDown" ? 1 : -1)];
    if (suivante) {
      e.preventDefault();
      void choisir(suivante);
    }
  }
</script>

<svelte:window onkeydown={clavier} />

<div class="voile" role="presentation" onclick={fermer}>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
  <div
    class="dialogue"
    role="dialog"
    aria-modal="true"
    aria-labelledby="titre-dialogue-historique"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
  >
    <header>
      <h2 id="titre-dialogue-historique">{tr("Historique de {0}", nom)}</h2>
      {#if versions.length > 0}
        <span class="compte">{versions.length} {versions.length > 1 ? "versions" : "version"}</span>
      {/if}
    </header>

    {#if charge && versions.length === 0 && !erreur}
      <p class="vide">
        {tr("Cette note n'a pas encore de version enregistrée. Une version est créée à chaque synchronisation de l'espace.")}
      </p>
    {:else}
      <div class="corps">
        <ul class="liste" aria-label={tr("Versions")}>
          {#each versions as version (version.commit)}
            <li>
              <button class:choisie={version === choisie} onclick={() => void choisir(version)}>
                <span class="date">{dater(version.date)}</span>
                <span class="detail">
                  {version.auteur}{version.chemin !== onglet?.chemin ? `, sous ${version.chemin}` : ""}
                </span>
              </button>
            </li>
          {/each}
        </ul>

        <div class="volets" bind:this={volets}>
          {#if comparaison}
            <section>
              <h3>{choisie ? tr("Version du {0}", dater(choisie.date)) : ""}</h3>
              <div class="texte">
                {#each comparaison.gauche as ligne}
                  <div class="ligne" class:change={ligne.change}>{ligne.texte || " "}</div>
                {/each}
              </div>
            </section>
            <section>
              <h3>{tr("Version actuelle")}</h3>
              <div class="texte">
                {#each comparaison.droite as ligne}
                  <div class="ligne" class:change={ligne.change}>{ligne.texte || " "}</div>
                {/each}
              </div>
            </section>
          {/if}
        </div>
      </div>
    {/if}

    {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}

    <footer>
      {#if comparaison}
        <span class="bilan">
          {identique
            ? tr("Cette version est identique à la note actuelle.")
            : differences > 1 ? tr("{0} lignes diffèrent.", differences) : tr("{0} ligne diffère.", differences)}
        </span>
      {/if}
      <span class="pousse"></span>
      <button onclick={fermer}>{tr("Fermer")}</button>
      <button
        class="principal"
        disabled={occupe || ancien === null || identique}
        title={tr("Le texte actuel est d'abord enregistré dans l'historique, puis remplacé par cette version.")}
        onclick={() => void restaurer()}
      >
        {tr("Restaurer cette version")}
      </button>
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
    width: min(1120px, 95vw);
    height: min(720px, 88vh);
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
  .compte,
  .bilan {
    color: var(--texte-discret);
    font-size: 12px;
  }
  .vide {
    flex: 1;
    margin: 0;
    display: grid;
    place-items: center;
    text-align: center;
    color: var(--texte-discret);
  }
  .corps {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 250px 1fr;
    gap: 12px;
  }
  .liste {
    margin: 0;
    padding: 4px;
    list-style: none;
    overflow-y: auto;
    border: 1px solid var(--bord);
    border-radius: 8px;
  }
  .liste button {
    width: 100%;
    padding: 6px 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    text-align: left;
  }
  .liste button:hover {
    background: var(--fond-survol);
  }
  .liste button.choisie {
    background: var(--accent);
    color: var(--accent-texte);
  }
  .date {
    font-size: 12.5px;
  }
  .detail {
    font-size: 11px;
    opacity: 0.7;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .volets {
    min-width: 0;
    min-height: 0;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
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
  .texte {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 8px 0;
    border: 1px solid var(--bord);
    border-radius: 8px;
    background: var(--code-fond);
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
  .erreur {
    margin: 0;
    color: var(--erreur-texte);
  }
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .pousse {
    flex: 1;
  }
</style>
