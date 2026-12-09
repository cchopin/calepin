import { describe, expect, it } from "vitest";
import { nomCapture } from "./images";

describe("images", () => {
  it("nomme les captures avec la date et l'heure locales", () => {
    expect(nomCapture(new Date(2026, 11, 9, 8, 5, 3))).toBe("capture-20261209-080503");
  });
});
