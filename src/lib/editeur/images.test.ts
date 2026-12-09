import { describe, expect, it } from "vitest";
import { imagesDeposees, nomCapture, nomImage, nomPiece } from "./images";

const DATE = new Date(2026, 11, 9, 8, 5, 3);

describe("images", () => {
  it("nomme les captures avec la date et l'heure locales", () => {
    expect(nomCapture(DATE)).toBe("capture-20261209-080503");
  });

  it("garde le nom des fichiers déposés, nettoyé", () => {
    expect(nomImage("Schéma réseau (v2).PNG", DATE)).toBe("Schéma-réseau-v2");
    expect(nomImage("plan_salle-serveurs.jpeg", DATE)).toBe("plan_salle-serveurs");
    expect(nomImage("../../etc/passwd.png", DATE)).toBe("etc-passwd");
  });

  it("horodate les images sans nom utile", () => {
    expect(nomImage("image.png", DATE)).toBe("capture-20261209-080503");
    expect(nomImage("", DATE)).toBe("capture-20261209-080503");
    expect(nomImage("???.png", DATE)).toBe("capture-20261209-080503");
  });

  it("ne retient que les images parmi les fichiers déposés", () => {
    const fichiers = [{ type: "image/png" }, { type: "application/pdf" }, { type: "image/jpeg" }];
    expect(imagesDeposees({ files: fichiers } as unknown as DataTransfer)).toHaveLength(2);
    expect(imagesDeposees(null)).toEqual([]);
  });
});

describe("pièces jointes", () => {
  it("garde le nom et l'extension, nettoyés", () => {
    const date = new Date(2026, 11, 9, 8, 5, 3);
    expect(nomPiece("Requête lente (v2).SQL", date)).toBe("Requête-lente-v2.sql");
    expect(nomPiece("rapport.final.pdf", date)).toBe("rapport-final.pdf");
    expect(nomPiece("Makefile", date)).toBe("Makefile");
  });
});
