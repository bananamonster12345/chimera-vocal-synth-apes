# CHIMERA

A physical-modeling voice synthesizer in the browser. Every sound comes from a simulated
airway (lungs, vocal folds or syrinx, a branched vocal tract, lips, nose), not from samples.
The engine is Rust, compiled to WebAssembly for an AudioWorklet; the same code runs natively
for tests and the `chimera` CLI.

## Great apes: what this fork adds

This fork adds two great apes to the Bestiary, a **gorilla** and a **Bornean orangutan**, built the
same way as everything else here: a simulated airway driven by simulated airflow. There are no
recordings and no neural audio; every sound comes from physics. Each call is checked against
published field measurements, and every number in the models is labelled by how much we actually
know about it ([docs/great-apes.md](docs/great-apes.md) has the full evidence tables).

### Why apes needed new anatomy

A human-shaped voice can't make an ape's sounds, because great apes have two things we lost:

- **Laryngeal air sacs.** Every great ape has large, soft-walled sacs growing out of the voice box,
  just above the vocal folds, reaching into the neck and chest (in a big male gorilla, down to the
  armpits). Here the sac is a side chamber joined to the airway through an adjustable opening. An
  air-filled chamber with a narrow neck is a **Helmholtz resonator**, the same physics as blowing
  across a bottle: it adds a deep resonance of its own and shifts the throat's resonances.
- **Vocal membranes.** Thin, ribbon-like membranes rise from the vocal folds of every nonhuman
  primate (Nishimura et al. 2022, *Science*). They make the voice **unstable**: it can suddenly jump
  in pitch, split into subharmonics, or become chaotic. Humans lost them, which is part of why our
  voices are so steady. Here a "Vocal membranes" control pushes the voice source through these
  states: stable, then period doubling, then chaos, then a jump to a higher register.

The orangutan also gets a **cup in front of the lips**, standing for the hand or bundle of leaves
wild orangutans hold to their mouths during one of their calls.

### The calls and the science behind them

**Gorilla** (an adult male: a 22 cm vocal tract, a 700 cm³ air sac)

- **Grunt.** Gorilla close calls are mostly short, quiet grunts. Field recordings of mountain
  gorillas put atonal grunts at about a third of a second, with their energy peaking around 184 Hz
  (Hedwig et al. 2014). "Atonal" means no steady pitch, so the model runs the vocal membranes at
  the centre of their instability band, where the source is chaotic, through a nearly closed mouth.
- **Double grunt.** The tonal version: a steady pitch, astonishingly low, at about **40 Hz** (the
  bottom string of a bass guitar), given as two short units. Gorillas reach pitches this low partly
  because their vocal folds are large and heavy, the same reason a cello sounds lower than a violin.
- **Grumble.** A longer, rumbling contact call at about **31 Hz**, irregular rather than steady.
- **Hoot series.** The long-distance call that builds into a silverback's chest-beating display:
  rounded-lip hoots, about four a second, speeding up towards the end (Perlman & Salmi 2017). The
  rounded, protruded lips are what give hoots their "oo" quality: measured hoots have their first
  resonance (F1) near 240 Hz, and the model's lip shape was tuned to match it.
- **Display growl.** A growl that pulses about ten times a second. Perlman & Salmi suggest gorillas
  may drive pulsed calls like this with their air sacs, so this call opens the sac fully.

Gorilla calls hold their pitch rather than gliding: field researchers left pitch glides out of
their measurements because they aren't a noticeable feature of gorilla calls (Salmi et al. 2014).
So none of the gorilla's calls glide, unlike the orangutan's sighs.

**Orangutan** (a flanged adult male: cheek pads, a huge throat sac)

- **Long call.** A flanged male's signature call, audible a kilometre away through rainforest. It
  has phases (Spillmann et al. 2010): a grumbling build-up, loud climax pulses called **roars**,
  low **sighs**, and a bubbling tail-off. The model plays them in that order.
- **Roar.** One climax pulse. Measured on 36 pulses from six wild males (Ekström et al. 2023):
  about 0.8 s long, pitch near **296 Hz** (the range of a tenor), breathy (the vocal folds don't fully
  close), and with resonances like the human vowel **[u]**, as in "pool". [u] needs rounded,
  pushed-out lips, so the model's lips form a 3 cm tube.
- **Sigh.** Soft and low: a short rise, then a long fall in pitch. The orangutan's calls glide;
  the gorilla's don't.
- **Kiss-squeak** (alone, into a hand, into leaves). An alarm call made by sucking air *in* through
  pursed lips, so the model runs the airflow backwards. Wild orangutans sometimes hold a hand or a
  bundle of leaves to their mouth while doing it, which lowers the squeak's pitch. Hardus et al.
  (2009) suggest the point is to sound bigger to a predator: bigger animals make lower sounds. In
  the model, the hand or leaves add a small cavity with a narrow exit in front of the lips, which
  lowers the call's peak frequency, as in the field data.

### A finding the model raised

Opening the air sac adds a deep resonance but also **pushes the throat's other resonances up**,
the effect earlier acoustic work describes (de Boer 2009). That creates a puzzle: real orangutan
roars have low resonances, and the model only matches them when the sac is nearly closed. Either
orangutans keep the sac almost shut during roars, or their vocal tract is longer than assumed.
Recordings of males of known size, or imaging, could tell which. Treat it as a question the model
raises, not a fact about orangutans.

### How it's checked, and what it can't claim

`crates/chimera/tests/great_apes.rs` measures every synthetic call the way field studies do (pitch,
duration, peak frequency, pulse rate, resonances) and checks it against the published values; all
17 tests pass. Passing means the calls are **consistent with published summary statistics**. It
does not prove the anatomy is right, some values were tuned to match, and no real recordings were
used for comparison: few are published, and none suitably licensed were found. Every parameter's
evidence (measured, estimated, tuned, or a guess) is listed in
[docs/great-apes.md](docs/great-apes.md), along with the known limitations.

### Try it

`bun run dev`, open the page, go to **Bestiary → Great apes**, and press a call. Hold **Breathe** and
move the controls to shape the sound yourself. The **Scope** shows the waveform and spectrum live,
the **Airway** shows the sac and lips filling with pressure, and **Export WAV** downloads the call.

Original CHIMERA by [jamesondh](https://github.com/jamesondh/chimera-vocal-synth); the great apes
were added with Claude (Anthropic).

## Vision & scope

1. **One instrument**: a physically modeled voice (lungs, vocal folds, throat, mouth). No
   samples, no neural audio.
2. **The web app is the primary surface**: anyone should be able to make songs in it without
   an LLM's help. Mobile is the likely next surface. The plugin (CLAP/VST3/AU) still ships, but
   it's secondary.
3. **As realistic as we can make it**: the main push is to see how close the simulation gets to
   a real voice. The robotic, Vocaloid-like sound people like today stays playable as a preset
   ([#93](https://github.com/jamesondh/chimera-vocal-synth/issues/93)).
4. **Languages enter through one shared front-end design**, not one-off hacks. Each needs a
   native speaker's check and must leave English unchanged.
5. **The design language (the vector display) is settled**; the look within it can still evolve.
6. **Nothing copyrighted in git**; MIT; a deterministic, real-time-safe engine.
7. **The 3D head can be worn by a body** ([docs/rig.md](docs/rig.md)), for the videos people
   make with the voice, posed by joint angles or moved by other tools' motion (Mixamo, BVH,
   glTF): a small library, not animation software (no timeline, no renderer).
8. **Not now**: a DAW or sequencer, a light theme, multi-voice dialogue, translating the
   interface (the voice speaks and sings many languages; the labels stay in English).

## What it does

- **Play**: drag the tongue, lips and jaw in a live cutaway of the head; vowel pad, encoders,
  computer keyboard and Web MIDI.
- **Speak**: English text (CMUdict with a letter-to-sound fallback), Turkish or Finnish text
  (EN/TR/FI) or IPA, turned into gestures and prosody, with the gestural score and a consonant chart on screen.
  In IPA mode a notice under the box lists the symbols and marks the voice doesn't say
  (`chimera render speech` prints the same as warnings).
- **Sing**: type words and the **Sing** button sings them to a tune picked by its mood, each line
  fitted to a phrase of it (Tempo and Key on the Voice screen); **Record video** sings it again into a
  9:16 clip to share. The keys sing the same words a syllable at a time, legato or not, onto a
  pitch roll; consonants land before the beat. Lyrics can be English, Turkish or Finnish (chosen
  with EN/TR/FI: Latin script can't tell them apart), Korean (Hangul: one block per note, with Korean sound
  rules), Japanese (kana, one mora per note) or Russian; each language is a front end
  ([docs/language-front-ends.md](docs/language-front-ends.md)).
- **Beatbox**: pads and a step sequencer, every drum an articulatory gesture.
- **Bestiary**: songbird (two-voice syrinx), seal, alligator and elephant, and the great apes: a
  gorilla and an orangutan with laryngeal air sacs and vocal membranes, checked against published
  field measurements ([docs/great-apes.md](docs/great-apes.md)). A scope shows each call's waveform
  and spectrum, and **Export WAV** downloads it.
- **Duet** (`?show=<id>`): two 3D heads replay a pre-rendered song.

Male, female and child bodies blend continuously. Everything on screen animates from live
engine state: pressure in the airway, airflow, the vocal folds, spectra and formants.

## Run it

Needs Rust with the `wasm32-unknown-unknown` target, and Bun.

```sh
bun install
bun run dev        # builds the wasm, then Vite on 127.0.0.1:5317
bun run test       # wasm build, cargo test --workspace, bun test tests
```

The AudioWorklet needs a secure context, so open it on localhost or over HTTPS (for example
`tailscale serve`). Vercel builds it with `vercel.json`.

## As a plugin

Early: a CLAP, VST3 and AU instrument for macOS, and CLAP and VST3 for Windows, with the same UI in
a webview, in a window you can resize. On Linux (CLAP and VST3) the same UI opens in your web browser.
MIDI notes sing the lyrics, one syllable per note (Sing); play the posture you've set (Play); say
the next line of text (Speak); or play mouth drums and hum, with a beat that follows the host's tempo
(Beatbox). Everything saves with the project, and the voice parameters can be automated.

On a Mac (signed and notarised) or on Linux (x86_64), the release installs with one command (or
download it from [chimera.audio/plugin](https://chimera.audio/plugin/)):

```sh
curl -fsSL https://chimera.audio/install.sh | sh
```

To build it yourself, with Xcode's command line tools as well as the above:

```sh
crates/chimera-plugin/macos/build.sh --install
```

Or, with GitHub's `gh` logged in, install CI's newest build without building anything:

```sh
crates/chimera-plugin/macos/update.sh
```

To build it on Linux: `crates/chimera-plugin/linux/build.sh --install`. On Windows, in Git Bash with
Rust's MSVC toolchain: `crates/chimera-plugin/windows/build.sh --install`. The Windows build isn't
released yet. See [docs/plugin.md](docs/plugin.md), "Releases".

Offline renders and measurement:

```sh
cargo run --release -p chimera-cli -- render speech|text|song|notes|beatbox|creature|vowels …
cargo run --release -p chimera-cli -- diagnose       # nasal leakage, formants, bandwidths, pitch
cargo run --release -p chimera-cli -- compare csd    # against a real singer (docs/csd-comparison.md)
cargo run --release -p chimera-cli -- compare tsp    # against 23 real speakers (docs/speech-comparison.md)
bun tools/spectrogram.ts in.wav out.png
bun tools/musicxml-to-notes.ts score.mxl P1 --out p1.json   # a score's part → `render notes` melody
```

## Docs

- [docs/architecture.md](docs/architecture.md): the acoustic model (FDTD airway, sources,
  anatomy, gestures), and its [references and credits](docs/architecture.md#references-and-credits).
- [docs/rust-engine.md](docs/rust-engine.md): the engine's real-time and determinism contract,
  and the browser boundary.
- [docs/ui-redesign.md](docs/ui-redesign.md) and [docs/mockups/](docs/mockups/): the vector
  display look.
- [docs/csd-comparison.md](docs/csd-comparison.md): scoring the voice against the Children's
  Song Dataset.
- [docs/speech-comparison.md](docs/speech-comparison.md): scoring the speech against real
  speakers, phone by phone (the TSP speech database).
- [docs/russian.md](docs/russian.md): how Russian text is read, and what is approximate.
- [docs/turkish.md](docs/turkish.md): how Turkish text is read: k, g and l, ğ, stress.
- [docs/finnish.md](docs/finnish.md): how Finnish text is read: vowel calibration, diphthongs, quantity, clusters.
- [docs/hill-climb/](docs/hill-climb/): the rules and log for tuning the voice one measured
  step at a time.
- [docs/rig.md](docs/rig.md): the body rig the 3D head can be worn on.
- [docs/great-apes.md](docs/great-apes.md): the gorilla and orangutan: anatomy, the evidence for
  every parameter, validation against field measurements, and what is still a guess.

Contributing: see [CONTRIBUTING.md](CONTRIBUTING.md). Agents: see [AGENTS.md](AGENTS.md).

## License

[MIT](LICENSE). Bundled third-party files keep their own licenses: the CMU Pronouncing
Dictionary ([public/data/CMUDICT-LICENSE.txt](public/data/CMUDICT-LICENSE.txt)), the fonts
([public/fonts/](public/fonts/)) and the body rig's mesh (CC0, MakeHuman and MPFB2:
[docs/rig.md](docs/rig.md#provenance)).
