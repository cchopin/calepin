import { describe, expect, it } from "vitest";
import { depuisFrappe, lisible } from "./raccourcis";

const frappe = (code: string, mods: string = "") => ({
  code,
  metaKey: mods.includes("m"),
  ctrlKey: mods.includes("c"),
  altKey: mods.includes("a"),
  shiftKey: mods.includes("s"),
});

describe("depuisFrappe", () => {
  it("note la frappe comme Tauri l'attend", () => {
    expect(depuisFrappe(frappe("KeyM", "ms"))).toBe("CmdOrCtrl+Shift+M");
    expect(depuisFrappe(frappe("KeyR", "mcas"))).toBe("CmdOrCtrl+Ctrl+Alt+Shift+R");
    expect(depuisFrappe(frappe("Digit4", "a"))).toBe("Alt+4");
    expect(depuisFrappe(frappe("F6"))).toBe("F6");
  });

  it("attend une touche principale et un modificateur", () => {
    expect(depuisFrappe(frappe("ShiftLeft", "ms"))).toBeNull();
    expect(depuisFrappe(frappe("KeyM"))).toBeNull();
    expect(depuisFrappe(frappe("KeyM", "s"))).toBeNull();
    expect(depuisFrappe(frappe("Enter", "m"))).toBeNull();
    expect(depuisFrappe(frappe("F25"))).toBeNull();
  });
});

describe("lisible", () => {
  it("affiche les touches en français", () => {
    expect(lisible("CmdOrCtrl+Shift+M")).toBe("Cmd+Maj+M");
    expect(lisible("cmd + alt + R")).toBe("Cmd+Option+R");
    expect(lisible("Control+F6")).toBe("Ctrl+F6");
    expect(lisible("")).toBe("");
  });
});
