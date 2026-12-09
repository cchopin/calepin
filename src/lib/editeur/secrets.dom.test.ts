// @vitest-environment jsdom
import { EditorState } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { afterEach, describe, expect, it, vi } from "vitest";
import { decorer, secrets, type SecretTrouve } from "./secrets";

const lignesMarquees = (vue: EditorView) =>
  [...vue.dom.querySelectorAll(".cm-secret")].map((l) => l.textContent);

afterEach(() => vi.useRealTimers());

describe("decorer", () => {
  it("marque les lignes signalées et ignore celles hors du document", () => {
    const etat = EditorState.create({ doc: "a\nb\nc" });
    const jeu = decorer(etat, [
      { ligne: 3, regle: "Mot de passe" },
      { ligne: 1, regle: "Token GitHub" },
      { ligne: 1, regle: "Token GitHub" },
      { ligne: 9, regle: "x" },
      { ligne: 0, regle: "x" },
    ]);
    const positions: number[] = [];
    jeu.between(0, etat.doc.length, (de) => void positions.push(de));
    expect(positions).toEqual([0, 4]);
  });
});

describe("secrets", () => {
  it("analyse à l'ouverture puis après une pause de frappe", async () => {
    vi.useFakeTimers();
    const analyser = vi.fn(async (_: EditorState, texte: string): Promise<SecretTrouve[]> =>
      texte.split("\n").flatMap((l, i) => (l.includes("ghp_") ? [{ ligne: i + 1, regle: "Token GitHub" }] : [])),
    );
    const vue = new EditorView({
      parent: document.body,
      state: EditorState.create({ doc: "titre\ntoken ghp_abc\nfin", extensions: [secrets(analyser)] }),
    });
    await vi.advanceTimersByTimeAsync(10);
    expect(lignesMarquees(vue)).toEqual(["token ghp_abc"]);
    expect(vue.dom.querySelector(".cm-secret")?.getAttribute("title")).toContain("Token GitHub");

    // Le secret est retiré : la marque disparaît après la pause, pas avant.
    vue.dispatch({ changes: { from: 6, to: 19, insert: "rien" } });
    vue.dispatch({ changes: { from: 0, insert: "x" } });
    await vi.advanceTimersByTimeAsync(300);
    expect(analyser).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(600);
    expect(analyser).toHaveBeenCalledTimes(2);
    expect(lignesMarquees(vue)).toEqual([]);
    vue.destroy();
  });

  it("une analyse en échec ne casse pas l'éditeur", async () => {
    vi.useFakeTimers();
    const vue = new EditorView({
      parent: document.body,
      state: EditorState.create({ doc: "a", extensions: [secrets(async () => Promise.reject(new Error("hs")))] }),
    });
    await vi.advanceTimersByTimeAsync(10);
    expect(lignesMarquees(vue)).toEqual([]);
    vue.destroy();
  });
});
