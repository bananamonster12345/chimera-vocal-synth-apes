/**
 * The great apes in the UI's view of the engine: their own Bestiary group, a drawing for every
 * creature whose tubes and source glyphs name what the engine reports, and WAV export.
 */
import { describe, expect, test } from "bun:test";
import { initEngine } from "./harness.ts";

await initEngine();
const { CREATURES, creaturePreview, creatureRenderWav } = await import("../src/wasm/engine.ts");

describe("great apes", () => {
  test("gorilla and orangutan are primates, and the only ones", () => {
    expect(CREATURES.filter((c) => c.group === "primate").map((c) => c.id)).toEqual(["gorilla", "orangutan"]);
  });

  test("every creature's drawing names tubes and sources the engine has", () => {
    for (const c of CREATURES) {
      expect(c.visual, c.id).toBeDefined();
      const t = creaturePreview(c.id);
      const tubes = Object.keys(t.tubes);
      for (const v of c.visual.tubes) expect(tubes, `${c.id}: tube ${v.tube}`).toContain(v.tube);
      for (const s of c.visual.sources ?? []) expect(Object.keys(t.source), `${c.id}: source ${s.key}`).toContain(s.key);
    }
  });

  test("a call exports as a 16-bit mono WAV of the call's length", async () => {
    const orangutan = CREATURES.find((c) => c.id === "orangutan")!;
    const call = orangutan.calls.find((c) => c.id === "kiss-hand")!;
    const blob = creatureRenderWav("orangutan", "kiss-hand", {}, 48000);
    expect(blob.type).toBe("audio/wav");
    const b = new DataView(await blob.arrayBuffer());
    const tag = (o: number) => String.fromCharCode(b.getUint8(o), b.getUint8(o + 1), b.getUint8(o + 2), b.getUint8(o + 3));
    expect(tag(0)).toBe("RIFF");
    expect(tag(8)).toBe("WAVE");
    expect(b.getUint16(22, true)).toBe(1);
    expect(b.getUint32(24, true)).toBe(48000);
    expect(b.getUint16(34, true)).toBe(16);
    const seconds = b.getUint32(40, true) / 2 / 48000;
    expect(seconds).toBeCloseTo(call.keys[call.keys.length - 1].t + 0.5, 2);
    let peak = 0;
    for (let i = 44; i < b.byteLength; i += 2) peak = Math.max(peak, Math.abs(b.getInt16(i, true)));
    expect(peak).toBeGreaterThan(1000);
    // deterministic: the same call renders the same bytes
    const again = new Uint8Array(await creatureRenderWav("orangutan", "kiss-hand", {}, 48000).arrayBuffer());
    expect(again).toEqual(new Uint8Array(await blob.arrayBuffer()));
  });
});
