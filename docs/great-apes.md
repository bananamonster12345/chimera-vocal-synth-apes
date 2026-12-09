# Great apes: gorilla and orangutan

Two physically modelled great apes in the Bestiary, under **Great apes**. Like every creature here,
each call is a simulated airway driven by simulated airflow: no recordings, no samples, no neural
audio. This page says what is modelled, which numbers come from measurements and which are guesses,
how the models are checked, and where they fall short.

**Read this first.** Passing the tests below means the synthetic calls are *consistent with the
published summary statistics* they are compared to. It does not mean the anatomy is right, and it
says nothing about how the calls sound to a gorilla or an orangutan. No licensed reference
recordings were used: a 2025 eLife preprint reports it could not find a comprehensive set of
gorilla or orangutan recordings in the published literature.

## What is shared, what is species-specific

Both apes are built by `crates/chimera/src/creatures/ape.rs` on the existing FDTD airway (no solver
changes). Two things all great apes have and the human voice lacks:

- **A laryngeal air sac.** Great-ape sacs are lateral ventricular: outgrowths of the laryngeal
  ventricles, just above the vocal folds, reaching into the neck, chest and armpits (Hewitt,
  MacLarnon & Jones 2002; Nishimura et al. 2007). Modelled as a compliant, radiating side branch
  joined to the first pharyngeal node through a variable **ostium** port.
- **Vocal membranes.** Thin membranes rising from the vocal folds, present in every nonhuman
  primate studied and lost in humans, make the source prone to frequency jumps, subharmonics and
  chaos (Nishimura et al. 2022). `Membrane` is **phenomenological**, not biomechanical: its
  `engage` control drives the glottis's existing logistic-map bifurcation through an instability
  band (period doubling, then chaos; r = 4 at the centre), and past it jumps to an upper register
  (f0 × 1.6) with hysteresis.

Plus, for the orangutan only, a **front cup**: a 3 cm tube after the lips whose exit narrows for a
hand or a bundle of leaves held to the mouth.

Species-specific: tract lengths and areas, lip geometry, sac size, source settings, and calls.

## Calls and acoustic categories

Categories follow the documented repertoires; not every category is given to both species.
Gorilla calls hold their pitch: Salmi et al. (2014) left frequency modulation out of their
measurements because it was not a noticeable property of gorilla calls.

| Call | Species | Categories |
|---|---|---|
| Grunt (atonal) | gorilla | broadband, noisy/irregular |
| Double grunt (tonal) | gorilla | tonal, harmonic, two units |
| Grumble | gorilla | noisy/irregular, very low |
| Hoot series | gorilla | harmonic, pulsed/rhythmic, complex sequence |
| Display growl | gorilla | pulsed, amplitude-modulated, irregular |
| Long call | orangutan | complex sequence: build-up, roars, sighs, bubbling tail |
| Roar (climax pulse) | orangutan | tonal, harmonic, breathy |
| Sigh | orangutan | frequency-modulated (short rise, long fall) |
| Kiss-squeak (unaided, hand, leaves) | orangutan | broadband, ingressive (sucked in) |

Not modelled: the gorilla scream (no measurements found), chest beats (not vocal), and other
orangutan calls (grumphs, chomps, learned whistles).

## Parameters and their evidence

**M** measured · **E** published estimate or model · **C** calibrated to measured acoustics ·
**A** engineering approximation · **U** uncalibrated (no value found).

### Gorilla (`gorilla.rs`)

| Parameter | Value | Class | Source / note |
|---|---|---|---|
| Atonal grunt: duration, peak frequency | ≈0.32 s; ≈184 Hz (74–384) | M | Hedwig et al. 2014 (mountain gorillas) |
| Tonal grunt: duration, f0 | ≈0.22 s; ≈40 Hz (13–82) | M | Hedwig et al. 2014 |
| Grumble: duration, f0 | ≈1.34 s; ≈31 Hz (11–65) | M | Hedwig et al. 2014 |
| Hoot rate | ≈4/s, accelerating; 10–40 hoots | M | Perlman & Salmi 2017 |
| Display growl, whinny pulse rate | ≈9–10/s | M | Perlman & Salmi 2017 |
| Hoot F1 | 240 ± 35 Hz | M | Ekström et al. (gorilla hoots and soft hoots) |
| Vocal tract length | 22 cm (pharynx 9 + oral 13) | E | value used by Ekström et al. |
| Rounded lips (hoots) | 0.27 cm², 4.5 cm protrusion | C | tuned to hoot F1 |
| Pharynx, oral areas | 8, 7–11 cm² | C/A | enlarged to reach hoot F1 |
| Air sac | 14 cm × 50 cm² (700 cm³), ostium 0.35 cm² | A | no gorilla sac volume found |
| Hoot, display-growl f0 | 180, 90 Hz | U | none published that we found |
| Trachea, nose, walls, source amplitude | — | A | |

### Orangutan, flanged male (`orangutan.rs`)

| Parameter | Value | Class | Source / note |
|---|---|---|---|
| Climax pulse f0 | 296 ± 59 Hz (173–378) | M | Ekström, Moran, Sundberg & Lameira 2023, 36 pulses, 6 wild males |
| Climax pulse duration | ≈0.81 s | M | same |
| F1, F2 | 338 ± 56, 969 ± 164 Hz ([u]-like) | M | same |
| Breathy voice (incomplete closure) | — | M (qualitative) | same |
| Long-call phases, pulse types | build-up, roars, sighs, bubbles | M (qualitative) | Spillmann et al. 2010; Lameira et al. 2024 |
| Lip protrusion, lip area | 3 cm, 0.4 cm² | E | published Wormfrek tube model (authors' assumption) |
| Tract length | 21 cm (pharynx 9 + oral 12 incl. lips) | C | lengthened from the model's 15 cm to reach F2 |
| Pharynx, oral areas | 3.5, 6 cm² | C/A | |
| Roar air-sac coupling | 0.1 of a 0.35 cm² ostium | C | see "the air-sac result" |
| Air sac | 12 cm × 45 cm² (540 cm³) | A | no orangutan sac volume found |
| Kiss-squeak: ingressive, through pursed lips | — | M (qualitative) | Hardus et al. 2009 |
| Hand / leaves lower peak frequency; duration unchanged | — | M (relation) | Hardus et al. 2009 |
| Kiss-squeak absolute frequency and duration | ≈0.16 s | U | reported only in figures |
| Hand and leaf geometry | cavity 14 cm², exit 1.2 / 0.45 cm² | A | |
| Sigh, grumble f0; long-call timing | — | U/A | |

### Both

| Parameter | Value | Class | Note |
|---|---|---|---|
| Vocal membranes: instability, register jumps exist | — | M (qualitative) | Nishimura et al. 2022 |
| Membrane jump ratio, thresholds | ×1.6; 0.7 up, 0.5 down | U | experimental |
| Air-sac wall impedance | mass 1.8, R 1400, K 6·10⁴ (CGS) | A | |
| Internal simulation rate | 96 kHz (2× at 48 kHz) | design | keeps the timbre the same at 48 and 96 kHz |

## The air-sac result

Computed with the airway's frequency-domain oracle (the same lumped elements as the simulation,
glottis cut, so the result does not depend on the source), opening the sac:

- **adds a low resonance** (≈100–120 Hz), the sac and ostium acting as a Helmholtz resonator, and
- **raises the tract's own resonances**: above the sac's frequency the ostium acts like a vent at
  the glottal end, moving the tract from closed-open towards open-open behaviour. Orangutan F1 at
  the roar's posture goes from 337 Hz (sac closed) to ≈444 Hz (sac coupling 0.7).

This matches what Ekström et al. (2023) cite from de Boer (2009): air sacs introduce low-frequency
resonances and shift the others up. The consequence is the interesting part: **the measured
orangutan formants are reproduced only with the sac weakly coupled** (closed: 337/1018 Hz; at 0.1:
≈362/1042 Hz; measured 338/969). The published Wormfrek model gets low formants differently, by
placing the sac *in series* with the tract; the anatomy puts it to the side. Either the sac is
acoustically almost closed during climax pulses, or the real tract is longer than assumed. Imaging,
or recordings with known body size, could tell these apart. Treat it as a hypothesis the model
raises, not a finding about orangutans.

## Validation

`crates/chimera/tests/great_apes.rs` (17 tests) keeps two kinds apart.

**Literature** (each cites its source; *calibration guards* re-check a tuned value and are not
independent evidence):

| Check | Result |
|---|---|
| Atonal grunt: peak 74–384 Hz, 0.03–2.17 s, aperiodic, noisier than the tonal grunt | ✓ |
| Double grunt: two units, f0 13–82 Hz, each 0.03–0.63 s | ✓ (f0 40 Hz) |
| Grumble: f0 11–65 Hz, 0.34–5.01 s | ✓ (f0 31 Hz) |
| Hoot series: ≥10 hoots, 3–6/s, accelerating | ✓ |
| Display growl: pulse rate 8–16/s, clearly pulsed | ✓ (9.5/s) |
| Gorilla tonal calls do not glide | ✓ |
| Gorilla hoot F1 within 240 ± 35 Hz | ✓ calibration guard (274 Hz) |
| Roar: median f0 within 296 ± 59 Hz, 10th–90th percentile within 173–378, 0.6–1.05 s | ✓ (272 Hz) |
| Roar F1, F2 within one SD | ✓ calibration guard |
| Sigh: f0 peaks in the first third, then falls below 75% of the peak | ✓ |
| Long call: roars and sighs separate by frequency; loudest in the first half | ✓ |
| Kiss-squeaks: atonal; peak frequency unaided > hand > leaves; same duration | ✓ |

**Model physics**: the sac adds a 70–200 Hz resonance and raises F1; the membranes destabilise
(f0 wanders or periodicity is lost, spectrum fills in) and then jump register by ×1.6 with
hysteresis; every call is deterministic and identical at block sizes 1, 128 and 997; every call
stays finite, audible, out of the limiter and the same length from 16 kHz to 96 kHz; the
spectrogram-similarity tool ranks like with like.

**Tools** (`crates/chimera/src/analysis/bioacoustic.rs`): duration and segments, f0 track (YIN),
peak frequency (on a 1/6-octave smoothed spectrum, as field studies read it from ~100 Hz-bandwidth
spectrograms), centroid, 90% bandwidth, spectral flatness, envelope modulation rate and depth (the
shortest strong autocorrelation lag, avoiding the octave error on alternating pulses), and
`spectrogram_similarity` for comparing a synthetic call with a recording when one is available.
Reference audio never enters the engine: a caller loads it and passes samples in.

## Known limitations

- **Calibration is not validation.** The formant matches were tuned, so they show consistency.
- **Most geometry is approximate.** No air-sac volumes, tract areas or wall properties for either
  species were found; see the tables.
- **The membrane model is phenomenological.** Its jump ratio and thresholds are guesses; a
  two-mass or finite-element membrane model would be the principled replacement.
- **Kiss-squeak level.** Hardus et al. found hand and leaves leave maximum power unchanged; here
  they cut the level by 6–10 dB. Either real animals suck harder, or the cup is too lossy.
- **Kiss-squeak frequency is uncalibrated** (≈6 kHz peak unaided): the paper gives values only in
  figures.
- **Gorilla calls were measured on mountain gorillas** (Hedwig) and western gorillas (Salmi;
  Perlman & Salmi); one generic gorilla stands in for both.
- **Cost.** At 96 kHz internally the gorilla takes ≈40% of a core natively (the human voice 28%,
  the orangutan 31%). Running it at 48 kHz is 4.6× cheaper but makes the turbulence brighter (fixed
  variance per sample), enough to bury the grumble's 30 Hz periodicity, and makes the sound depend
  on the device's rate.
- **Export WAV renders on the main thread**: the 16 s long call blocks the page for a second or so.

## Using it

In the web app: **Bestiary → Great apes**, pick a call, shape it with the controls, and watch the
**Scope** (waveform and spectrum, with peak and centroid) and **Airway** (the sac and cup light up
with pressure). **Export WAV** renders the last call from your settings. Offline:
`cargo run --release -p chimera-cli -- render creature …` as for any creature.

## Next steps

1. Licensed reference recordings, scored with `spectrogram_similarity` and `measure`.
2. Replace the membrane layer with a mechanical membrane model and fit its jump ratio.
3. Measure the kiss-squeak's absolute frequency from Hardus et al.'s data and calibrate the lips.
4. Gorilla screams and chest beats; orangutan grumphs; Sumatran versus Bornean long calls.
5. Render export in a worker instead of the main thread.

## References

- Ekström AG, Moran S, Sundberg J, Lameira AR (2023). PREQUEL: supervised phonetic approaches to
  analyses of great ape quasi-vowels. Proc. ICPhS 2023.
- Ekström AG et al. Phonetic properties of chimpanzee, gorilla, and orangutan hoots tell a uniform
  story and point to new frontiers (preprint).
- de Boer B (2009). Acoustic analysis of primate air sacs and their effect on vocalization. JASA
  126, 3329–3343.
- Hardus ME, Lameira AR, van Schaik CP, Wich SA (2009). Tool use in wild orang-utans modifies sound
  production: a functionally deceptive innovation? Proc. R. Soc. B 276, 3689–3694.
- Hedwig D, Robbins MM, Mundry R, Hammerschmidt K, Boesch C (2014). Acoustic structure and variation
  in mountain and western gorilla close calls: a syntactic approach. Behaviour 151, 1091–1120.
- Hewitt G, MacLarnon A, Jones KE (2002). The functions of laryngeal air sacs in primates: a new
  hypothesis. Folia Primatol. 73, 70–94.
- Lameira AR et al. (2024). Vocal complexity in the long calls of Bornean orangutans. PeerJ.
- Nishimura T et al. (2007). Development of the laryngeal air sac in chimpanzees. Int. J. Primatol.
  28, 483–492.
- Nishimura T et al. (2022). Evolutionary loss of complexity in human vocal anatomy as an adaptation
  for speech. Science 377, 760–763.
- Perlman M, Salmi R (2017). Gorillas may use their laryngeal air sacs for whinny-type vocalizations
  and male display. J. Lang. Evol. 2, 126–140.
- Salmi R, Hammerschmidt K, Doran-Sheehy DM (2013). Western gorilla vocal repertoire and contextual
  use of vocalizations. Ethology 119, 831–847.
- Salmi R, Hammerschmidt K, Doran-Sheehy DM (2014). Individual distinctiveness in call types of
  wild western female gorillas. PLoS ONE 9, e101940.
- Spillmann B et al. (2010). Acoustic properties of long calls given by flanged male orang-utans
  (Pongo pygmaeus wurmbii) reflect both individual identity and context. Ethology 116, 385–395.
