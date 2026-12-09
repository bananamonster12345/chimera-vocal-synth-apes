import { useRef } from "react";
import { usePhosphor } from "../usePhosphor.ts";
import { engine } from "../../audio/AudioEngine.ts";
import { useStore } from "../store.ts";
import { TEXT, V } from "../colors.ts";
import { beamPts, label, LABEL_MIN, seg, type Pt } from "../render/vector.ts";

const FMIN = 20, FMAX = 12000;
const DB_LO = -100, DB_HI = -25;
/** waveform window (s): long enough for a few cycles of a gorilla's 30 Hz grumble */
const WAVE_S = 0.1;

/**
 * Any creature's live output, in two traces: the waveform (top, the last 100 ms, triggered on a
 * rising zero crossing so periodic calls stand still) and the spectrum on a log axis down to 20 Hz
 * (bottom), with the peak frequency and the spectral centroid read out. Nothing here depends on
 * the creature: it reads the same analysers as the spectrogram.
 */
export function CreatureScope() {
  const buf = useRef<{ wave: Float32Array | null; bins: Float32Array | null }>({ wave: null, bins: null });
  const ref = usePhosphor(({ ctx, w, h }) => {
    const b = buf.current;
    const started = useStore.getState().started;
    const left = 40, right = w - 12;
    const split = Math.round(h * 0.42);
    // ---- waveform
    const wTop = 18, wBot = split - 10, wMid = (wTop + wBot) / 2;
    seg(ctx, left, wMid, right, wMid, V.blueDim, 1);
    label(ctx, "WAVE", 6, wTop + 8, { size: LABEL_MIN, color: TEXT.secondary, ls: 0.14 });
    const scope = engine.analyserScope;
    if (scope && started) {
      if (!b.wave || b.wave.length !== scope.fftSize) b.wave = new Float32Array(scope.fftSize);
      scope.getFloatTimeDomainData(b.wave as Float32Array<ArrayBuffer>);
      const x = b.wave;
      const n = Math.min(x.length, Math.round(WAVE_S * engine.sampleRate));
      // trigger: the last rising zero crossing that still leaves a full window after it
      let start = Math.max(0, x.length - n);
      for (let i = x.length - n - 1; i > Math.max(1, x.length - 2 * n); i--) {
        if (x[i - 1] < 0 && x[i] >= 0) {
          start = i;
          break;
        }
      }
      let peak = 1e-4;
      for (let i = start; i < start + n; i++) peak = Math.max(peak, Math.abs(x[i]));
      const gain = Math.min(30, 0.9 / peak);
      const pts: Pt[] = [];
      const step = Math.max(1, Math.floor(n / (right - left)));
      for (let i = 0; i < n; i += step) pts.push([left + (i / n) * (right - left), wMid - x[start + i] * gain * (wBot - wTop) / 2]);
      beamPts(ctx, pts, V.green, 1.3);
      label(ctx, `${(WAVE_S * 1000).toFixed(0)} MS`, right, wBot + 2, { size: LABEL_MIN, color: TEXT.secondary, align: "right", ls: 0.1 });
    }
    // ---- spectrum
    const sTop = split + 14, sBot = h - 22;
    const fx = (f: number) => left + ((Math.log(f) - Math.log(FMIN)) / (Math.log(FMAX) - Math.log(FMIN))) * (right - left);
    const dy = (db: number) => sBot - (Math.max(0, Math.min(1, (db - DB_LO) / (DB_HI - DB_LO)))) * (sBot - sTop);
    for (const f of [50, 100, 200, 500, 1000, 2000, 5000, 10000]) {
      seg(ctx, fx(f), sTop, fx(f), sBot, V.frame, 1);
      label(ctx, f >= 1000 ? `${f / 1000}K` : `${f}`, fx(f), sBot + 14, { size: LABEL_MIN, color: TEXT.secondary, align: "center", ls: 0.1 });
    }
    label(ctx, "SPEC", 6, sTop + 8, { size: LABEL_MIN, color: TEXT.secondary, ls: 0.14 });
    const an = engine.analyser;
    if (!an || !started) {
      label(ctx, "START AUDIO TO SEE THE SOUND", left, sTop + 20, { size: LABEL_MIN, color: TEXT.secondary, ls: 0.16 });
      return;
    }
    const nb = an.frequencyBinCount;
    if (!b.bins || b.bins.length !== nb) b.bins = new Float32Array(nb);
    an.getFloatFrequencyData(b.bins as Float32Array<ArrayBuffer>);
    const binHz = engine.sampleRate / an.fftSize;
    const pts: Pt[] = [];
    let best = -Infinity, bestF = 0, pw = 0, pwf = 0;
    const cols = Math.max(32, Math.floor(right - left));
    for (let c = 0; c < cols; c++) {
      const f0 = FMIN * Math.pow(FMAX / FMIN, c / cols), f1 = FMIN * Math.pow(FMAX / FMIN, (c + 1) / cols);
      let db = -Infinity;
      for (let k = Math.max(1, Math.floor(f0 / binHz)); k <= Math.min(nb - 1, Math.ceil(f1 / binHz)); k++) db = Math.max(db, b.bins[k]);
      if (!Number.isFinite(db)) continue;
      pts.push([fx(Math.sqrt(f0 * f1)), dy(db)]);
    }
    for (let k = 1; k < nb; k++) {
      const f = k * binHz;
      if (f < FMIN || f > FMAX) continue;
      const db = b.bins[k];
      if (db > best) {
        best = db;
        bestF = f;
      }
      const p = Math.pow(10, db / 10);
      pw += p;
      pwf += p * f;
    }
    beamPts(ctx, pts, V.amber, 1.3);
    if (best > DB_LO + 10) {
      const cen = pwf / pw;
      seg(ctx, fx(bestF), sTop, fx(bestF), sBot, V.white, 1, { dash: [3, 3] });
      seg(ctx, fx(cen), sTop, fx(cen), sBot, V.pink, 1, { dash: [2, 4] });
      const hz = (f: number) => (f >= 1000 ? `${(f / 1000).toFixed(2)} KHZ` : `${Math.round(f)} HZ`);
      label(ctx, `PEAK ${hz(bestF)}`, right, sTop + 2, { size: LABEL_MIN, color: TEXT.primary, align: "right", ls: 0.1 });
      label(ctx, `CENTROID ${hz(cen)}`, right, sTop + 18, { size: LABEL_MIN, color: TEXT.primary, align: "right", ls: 0.1 });
    }
  });
  return <canvas ref={ref} className="instrument-canvas" aria-label="Waveform and spectrum of the creature's output" role="img" />;
}
