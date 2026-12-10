import { describe, expect, it } from "vitest";
import { zoneDepot } from "./depot";

describe("zone de dépôt", () => {
  it("partage une note en deux moitiés", () => {
    expect(zoneDepot(0.1, false, false)).toBe("avant");
    expect(zoneDepot(0.49, false, false)).toBe("avant");
    expect(zoneDepot(0.5, false, false)).toBe("apres");
  });

  it("garde le milieu d'un dossier pour y déposer", () => {
    expect(zoneDepot(0.1, true, false)).toBe("avant");
    expect(zoneDepot(0.5, true, false)).toBe("dans");
    expect(zoneDepot(0.9, true, false)).toBe("apres");
  });

  it("dépose dans un dossier ouvert quand on vise son bas", () => {
    expect(zoneDepot(0.9, true, true)).toBe("dans");
    expect(zoneDepot(0.1, true, true)).toBe("avant");
  });
});
