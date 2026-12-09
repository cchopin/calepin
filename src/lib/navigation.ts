// Parcours des notes visitées : retour en arrière, retour en avant, et notes récentes.

export interface Lieu {
  espace: string;
  chemin: string;
}

const meme = (a: Lieu | undefined, b: Lieu) => a !== undefined && a.espace === b.espace && a.chemin === b.chemin;

const TAILLE_PARCOURS = 100;

/** Pile des notes visitées, comme l'historique d'un navigateur. */
export class Parcours {
  private pile: Lieu[] = [];
  private index = -1;

  /** Note une visite. Revenir sur la note courante ne change rien ; sinon la suite « en avant » est oubliée. */
  visiter(lieu: Lieu) {
    if (meme(this.pile[this.index], lieu)) return;
    this.pile = [...this.pile.slice(0, this.index + 1), { ...lieu }].slice(-TAILLE_PARCOURS);
    this.index = this.pile.length - 1;
  }

  /** Recule (`pas` = -1) ou avance (+1) jusqu'à une note qui existe encore. `null` s'il n'y en a pas. */
  aller(pas: -1 | 1, existe: (lieu: Lieu) => boolean): Lieu | null {
    for (let i = this.index + pas; i >= 0 && i < this.pile.length; i += pas) {
      if (existe(this.pile[i]) && !meme(this.pile[this.index], this.pile[i])) {
        this.index = i;
        return { ...this.pile[i] };
      }
    }
    return null;
  }
}

/** Liste des notes récentes après une visite : la plus récente d'abord, sans doublon. */
export function ajouterRecent(recents: Lieu[], lieu: Lieu, max = 30): Lieu[] {
  return [{ ...lieu }, ...recents.filter((r) => !meme(r, lieu))].slice(0, max);
}

/** Relit une liste de lieux enregistrée ; tout ce qui n'en a pas la forme est écarté. */
export function lireLieux(brut: string | null): Lieu[] {
  try {
    const lu: unknown = JSON.parse(brut ?? "[]");
    if (!Array.isArray(lu)) return [];
    return lu
      .filter((l): l is Lieu => typeof l?.espace === "string" && typeof l?.chemin === "string")
      .map((l) => ({ espace: l.espace, chemin: l.chemin }));
  } catch {
    return [];
  }
}
