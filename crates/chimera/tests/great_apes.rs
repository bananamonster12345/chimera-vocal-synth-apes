//! The great apes against what has been published about them, and the model's own physics.
//!
//! Two kinds of test, kept apart:
//! - **Literature**: a synthetic call's measurements fall in the range a field study reports. Each
//!   says which study and what it measured. Passing shows the model is *consistent* with those
//!   summary statistics, not that it is anatomically accurate.
//! - **Model**: properties the physics must have (the air sac's resonance, the membrane's
//!   instability and register jump, determinism, sample-rate robustness).
//!
//! Where a target was used to calibrate an engineering parameter (the tract areas and lip
//! geometry against measured formants), the test checks the calibration still holds; it is not
//! independent validation. `docs/great-apes.md` lists which is which.
use chimera::airway::frequency::{find_peaks, linspace, transfer_function};
use chimera::analysis::bioacoustic::{CallMeasures, log_spectrogram, measure, sounding_time, spectrogram_similarity};
use chimera::analysis::pitch::{YinOpts, yin_pitch};
use chimera::creatures::{CreatureVoice, creature_by_id};

const FS: f64 = 48000.0;

fn render_at(id: &str, call: &str, fs: f64, block: usize) -> Vec<f32> {
    chimera::creatures::init();
    let def = creature_by_id(id).unwrap();
    let ci = def.call_index(call).unwrap_or_else(|| panic!("{id} has no call {call}"));
    let end = def.calls[ci].keys.last().unwrap().t + 0.4;
    let mut v = CreatureVoice::new(def, fs, &[]);
    let mut out = vec![0.0f32; (end * fs) as usize];
    v.play_call(ci, None, 1.0);
    for c in out.chunks_mut(block) {
        v.render(c);
    }
    out
}

fn render(id: &str, call: &str) -> Vec<f32> {
    render_at(id, call, FS, 128)
}

fn measured(id: &str, call: &str) -> CallMeasures {
    let (lo, hi) = if id == "gorilla" { (10.0, 400.0) } else { (60.0, 700.0) };
    measure(&render(id, call), FS, lo, hi)
}

/// A held voice at these parameter values (index by key), `seconds` long after a settling second.
fn held(id: &str, set: &[(&str, f64)], seconds: f64) -> Vec<f32> {
    chimera::creatures::init();
    let def = creature_by_id(id).unwrap();
    let init: Vec<(usize, f64)> = set.iter().map(|(k, v)| (def.param_index(k).unwrap(), *v)).collect();
    let mut v = CreatureVoice::new(def, FS, &init);
    v.set_gate(1.0);
    let mut warm = vec![0.0f32; FS as usize];
    v.render(&mut warm);
    let mut out = vec![0.0f32; (seconds * FS) as usize];
    v.render(&mut out);
    out
}

/// The airway's resonances (Hz, 40–4000) at a posture: the linearised network driven by an
/// ideal flow source just above the glottis (glottal branch cut), the repository's convention.
fn resonances(id: &str, set: &[(&str, f64)]) -> Vec<f64> {
    chimera::creatures::init();
    let def = creature_by_id(id).unwrap();
    let fs = 96000.0;
    let mut sim = def.create(fs);
    let mut p: Vec<f64> = def.params.iter().map(|q| q.default).collect();
    for (k, v) in set {
        p[def.param_index(k).unwrap()] = *v;
    }
    for _ in 0..400 {
        sim.control(&p, 0.0, 64.0 / fs);
        for _ in 0..64 {
            sim.sample();
        }
    }
    let tube = |n: &str| sim.tubes().iter().find(|(t, _)| *t == n).unwrap().1;
    let (ph, tr) = (tube("pharynx"), tube("trachea"));
    let el = sim.net().unwrap().linear_elements();
    let cut: Vec<usize> = (0..el.n_branches).filter(|&j| (el.a[j] == tr.last_node() && el.b[j] == ph.first_node()) || (el.b[j] == tr.last_node() && el.a[j] == ph.first_node())).collect();
    assert_eq!(cut.len(), 1);
    let fr = linspace(40.0, 4000.0, 1600);
    find_peaks(&fr, &transfer_function(&el, ph.first_node(), &fr, &cut).mag, 40.0).into_iter().map(|q| q.freq).collect()
}

/// Tract resonances above `above` Hz (skips the air sac's own low resonance).
fn formants(r: &[f64], above: f64) -> Vec<f64> {
    r.iter().copied().filter(|f| *f > above).collect()
}

fn within(name: &str, x: f64, lo: f64, hi: f64) {
    assert!(x >= lo && x <= hi, "{name}: {x:.1} outside [{lo}, {hi}]");
}

// ---------------------------------------------------------------- gorilla: literature

#[test]
fn gorilla_atonal_grunt_matches_hedwig_2014() {
    // Hedwig et al. 2014 (mountain gorillas): atonal grunt 0.32 s (0.03-2.17), maximum peak
    // frequency 184 Hz (74-384). Pitch is searched from 40 Hz, below that range: the 10 Hz floor
    // the very low tonal calls need makes YIN frames (3 periods, 341 ms) longer than the grunt,
    // which averages a chaotic period into an apparent periodicity.
    let m = measure(&render("gorilla", "grunt"), FS, 40.0, 400.0);
    within("grunt duration (s)", m.duration, 0.03, 2.17);
    within("grunt peak frequency (Hz)", m.peak_freq, 74.0, 384.0);
    // atonal: no stable periodicity for most of it, and noisier than the tonal grunt
    let tonal = measured("gorilla", "double-grunt");
    assert!(m.voiced_fraction < 0.6 && tonal.voiced_fraction > 0.8, "periodic frames: atonal {:.2}, tonal {:.2}", m.voiced_fraction, tonal.voiced_fraction);
    assert!(m.flatness > tonal.flatness, "flatness: atonal {:.3}, tonal {:.3}", m.flatness, tonal.flatness);
}

#[test]
fn gorilla_double_grunt_is_two_tonal_units_at_40_hz() {
    // Hedwig et al. 2014: tonal grunt 0.22 s (0.03-0.63), mean f0 40 Hz (13-82)
    let x = render("gorilla", "double-grunt");
    let m = measure(&x, FS, 10.0, 400.0);
    assert_eq!(m.segments, 2, "two grunts");
    within("double grunt f0 (Hz)", m.f0_median, 13.0, 82.0);
    within("each grunt (s)", m.duration / 2.0, 0.03, 0.63);
    assert!(m.voiced_fraction > 0.8, "tonal: voiced {:.2}", m.voiced_fraction);
}

#[test]
fn gorilla_grumble_matches_hedwig_2014() {
    // Hedwig et al. 2014: grumble 1.34 s (0.34-5.01), mean f0 31 Hz (11-65)
    let m = measured("gorilla", "grumble");
    within("grumble duration (s)", m.duration, 0.34, 5.01);
    within("grumble f0 (Hz)", m.f0_median, 11.0, 65.0);
}

#[test]
fn gorilla_hoot_series_rate_matches_perlman_and_salmi_2017() {
    // Perlman & Salmi 2017: hoots at about 4 per second, speeding up towards the end; series of
    // some ten to forty hoots
    let x = render("gorilla", "hoot-series");
    let m = measure(&x, FS, 10.0, 400.0);
    assert!(m.segments >= 10, "{} hoots", m.segments);
    within("hoot rate (Hz)", m.am_rate, 3.0, 6.0);
    // accelerating: the second half packs more hoots than the first
    let env = chimera::analysis::bioacoustic::envelope(&x, 240);
    let on = chimera::analysis::bioacoustic::sounding(&env, 25.0);
    let onsets: Vec<usize> = (1..on.len()).filter(|&i| on[i] && !on[i - 1]).collect();
    let mid = (onsets[0] + onsets[onsets.len() - 1]) / 2;
    let (first, second) = (onsets.iter().filter(|&&i| i < mid).count(), onsets.iter().filter(|&&i| i >= mid).count());
    assert!(second > first, "accelerating: {first} hoots then {second}");
}

#[test]
fn gorilla_hoot_f1_matches_ekstrom() {
    // Ekström et al. (gorilla hoots and soft hoots): F1 240 ± 35 Hz. Calibrated: the rounded-lip
    // geometry was tuned to this, so this guards the calibration.
    let r = resonances("gorilla", &[("round", 1.0), ("mouth", 0.4), ("sac", 0.1)]);
    within("gorilla hoot F1 (Hz)", formants(&r, 180.0)[0], 205.0, 275.0);
}

#[test]
fn gorilla_display_growl_pulses_like_perlman_and_salmi_2017() {
    // Perlman & Salmi 2017: whinnies, copulation grunts and display growls pulse at roughly 10
    // per second (copulation grunts 8.6-10 pps; the pulsed calls within about 9-16 Hz)
    let m = measured("gorilla", "display-growl");
    within("display growl pulse rate (Hz)", m.am_rate, 8.0, 16.0);
    assert!(m.am_depth > 0.5, "clearly pulsed: depth {:.2}", m.am_depth);
}

#[test]
fn gorilla_calls_do_not_glide() {
    // Salmi et al. 2014 left frequency modulation out of their measurements because it was not
    // a noticeable property of gorilla calls: the tonal calls hold their pitch
    for c in ["double-grunt", "grumble", "hoot-series"] {
        let m = measured("gorilla", c);
        assert!(m.f0_high / m.f0_low < 1.12, "{c}: f0 {:.0}-{:.0} Hz glides", m.f0_low, m.f0_high);
    }
}

// ---------------------------------------------------------------- orangutan: literature

#[test]
fn orangutan_roar_matches_ekstrom_2023() {
    // Ekström, Moran, Sundberg & Lameira 2023: 36 climax pulses of 6 wild flanged males; f0 296
    // ± 59 Hz (173-378), duration M = 0.81 s
    let m = measured("orangutan", "roar");
    within("roar f0 (Hz)", m.f0_median, 296.0 - 59.0, 296.0 + 59.0);
    within("roar f0 10th pct (Hz)", m.f0_low, 173.0, 378.0);
    within("roar f0 90th pct (Hz)", m.f0_high, 173.0, 378.0);
    within("roar duration (s)", m.duration, 0.6, 1.05);
    assert!(m.voiced_fraction > 0.9);
}

#[test]
fn orangutan_roar_formants_match_ekstrom_2023() {
    // Same study: F1 338 ± 56, F2 969 ± 164 Hz ([u]-like). Calibrated: tract lengths, areas and
    // the roar's air-sac coupling were tuned to these; this guards the calibration.
    let r = resonances("orangutan", &[("lips", 0.4), ("sac", 0.1)]);
    let f = formants(&r, 200.0);
    within("orangutan F1 (Hz)", f[0], 338.0 - 56.0, 338.0 + 56.0);
    within("orangutan F2 (Hz)", f[1], 969.0 - 164.0, 969.0 + 164.0);
}

#[test]
fn orangutan_sigh_rises_briefly_then_falls() {
    // Lameira et al. (PeerJ 2024, after Spillmann et al. 2010): a sigh starts with a short
    // rising part and changes into a long falling part. Frequency-modulated, unlike gorilla calls.
    let x = render("orangutan", "sigh");
    // f0 every 10 ms over the sounding part only (outside it YIN reads noise)
    let env = chimera::analysis::bioacoustic::envelope(&x, 480);
    let on = chimera::analysis::bioacoustic::sounding(&env, 20.0);
    let track: Vec<f64> = (0..x.len().saturating_sub(2048) / 480)
        .filter(|&i| on.get(i + 2).copied().unwrap_or(false))
        .map(|i| yin_pitch(&x[i * 480..i * 480 + 2048].iter().map(|v| *v as f64).collect::<Vec<_>>(), FS, YinOpts { min_f0: Some(60.0), max_f0: Some(700.0), threshold: Some(0.25) }).f0)
        .filter(|f| *f > 0.0)
        .collect();
    // a 5-frame median rejects single-frame octave errors at the onset and the tail
    let track: Vec<f64> = (2..track.len().saturating_sub(2)).map(|i| { let mut w = track[i - 2..=i + 2].to_vec(); w.sort_by(|a, b| a.partial_cmp(b).unwrap()); w[2] }).collect();
    let top = track.iter().enumerate().fold((0, 0.0), |b, (i, f)| if *f > b.1 { (i, *f) } else { b });
    let pos = top.0 as f64 / track.len() as f64;
    assert!(pos > 0.03 && pos < 0.35, "the peak comes early: at {pos:.2} of the sigh");
    assert!(track[0] < top.1 && *track.last().unwrap() < 0.75 * top.1, "rises then falls: {:.0} → {:.0} → {:.0}", track[0], top.1, track.last().unwrap());
}

#[test]
fn orangutan_long_call_has_its_phases() {
    // Spillmann et al. 2010; Ekström et al. 2023: a build-up, climax pulses (roars: high), sighs
    // (low), a bubbling tail-off. Roars and sighs separate by frequency (Lameira et al. 2024).
    let x = render("orangutan", "long-call");
    let m = measure(&x, FS, 60.0, 700.0);
    assert!(m.segments >= 8, "{} pulses", m.segments);
    assert!(m.f0_high > 250.0 && m.f0_low < 150.0, "roars and sighs: f0 {:.0}-{:.0}", m.f0_low, m.f0_high);
    // the roars come before the sighs: loudest in the first half
    assert!(m.peak_position < 0.6, "peak at {:.2}", m.peak_position);
}

#[test]
fn orangutan_kiss_squeaks_follow_hardus_2009() {
    // Hardus et al. 2009: a sharp intake of air through pursed lips; brief, noisy, atonal. A hand,
    // and more so leaves, lower the frequency with the highest energy; duration does not change.
    let [plain, hand, leaves] = ["kiss-squeak", "kiss-hand", "kiss-leaves"].map(|c| measured("orangutan", c));
    for (n, m) in [("unaided", &plain), ("hand", &hand), ("leaves", &leaves)] {
        assert!(m.voiced_fraction < 0.2, "{n}: atonal, voiced {:.2}", m.voiced_fraction);
        within(&format!("{n} duration (s)"), m.duration, 0.05, 0.5);
    }
    assert!(plain.peak_freq > hand.peak_freq && hand.peak_freq > leaves.peak_freq, "peak frequency {:.0} > {:.0} > {:.0}", plain.peak_freq, hand.peak_freq, leaves.peak_freq);
    for (n, m) in [("hand", &hand), ("leaves", &leaves)] {
        assert!((m.duration / plain.duration - 1.0).abs() < 0.2, "{n} duration {:.3} vs {:.3}", m.duration, plain.duration);
    }
    let roar = measured("orangutan", "roar");
    assert!(plain.flatness > 5.0 * roar.flatness, "noisy: flatness {:.3} vs roar {:.3}", plain.flatness, roar.flatness);
}

// ---------------------------------------------------------------- model physics

#[test]
fn the_air_sac_adds_a_low_resonance_and_raises_the_tract_s() {
    // de Boer 2009 (as cited by Ekström et al. 2023): air sacs introduce low-frequency
    // resonances and shift the others up. Open the sac fully: a resonance appears below 200 Hz,
    // and the first tract resonance rises.
    for id in ["gorilla", "orangutan"] {
        let closed = resonances(id, &[("sac", 0.0)]);
        let open = resonances(id, &[("sac", 1.0)]);
        // (the walls' own mass-spring resonance, below 70 Hz, is there either way)
        let band = |r: &[f64]| r.iter().any(|f| *f > 70.0 && *f < 200.0);
        assert!(band(&open) && !band(&closed), "{id}: sac resonance: closed {closed:?}, open {open:?}");
        assert!(formants(&open, 200.0)[0] > formants(&closed, 200.0)[0] * 1.1, "{id}: F1 rises with the sac open");
        let _ = &closed;
    }
}

#[test]
fn the_vocal_membranes_destabilise_then_jump_register() {
    // Nishimura et al. 2022: vocal membranes make the source unstable (subharmonics, chaos) and
    // prone to abrupt frequency jumps. Phenomenological model: aperiodicity peaks in the band,
    // and past it f0 jumps by MEMBRANE_JUMP with hysteresis.
    let base = [("pitch", 200.0), ("lips", 2.0), ("breath", 0.1)];
    let at = |m: f64| measure(&held("orangutan", &[&base[..], &[("membrane", m)]].concat(), 1.0), FS, 60.0, 900.0);
    let (stable, band, upper) = (at(0.1), at(0.58), at(0.9));
    // instability: the period wanders (wide f0 spread) or stops being periodic at all
    let wander = |m: &CallMeasures| if m.f0_low > 0.0 { m.f0_high / m.f0_low } else { f64::INFINITY };
    assert!(wander(&stable) < 1.06 && stable.voiced_fraction > 0.9, "stable: spread {:.3}, voiced {:.2}", wander(&stable), stable.voiced_fraction);
    // unstable: the period wanders or periodicity is lost, and energy fills in between the
    // harmonics (subharmonics, chaos)
    assert!(wander(&band) > 1.15 || band.voiced_fraction < 0.6, "unstable band: spread {:.3}, voiced {:.2}", wander(&band), band.voiced_fraction);
    assert!(band.flatness > 2.0 * stable.flatness, "flatness: band {:.4}, stable {:.4}", band.flatness, stable.flatness);
    let ratio = upper.f0_median / stable.f0_median;
    within("register jump ratio", ratio, chimera::creatures::ape::MEMBRANE_JUMP * 0.92, chimera::creatures::ape::MEMBRANE_JUMP * 1.08);
    // hysteresis: engaged at 0.9, then lowered to 0.6 (between the thresholds) stays up
    let mut m = chimera::creatures::ape::Membrane::default();
    let mut g = chimera::sources::glottis::DEFAULT_GLOTTIS;
    m.apply(&mut g, 200.0, 0.9, 0.0);
    m.apply(&mut g, 200.0, 0.6, 0.0);
    assert!(m.upper, "stays in the upper register at 0.6");
    m.apply(&mut g, 200.0, 0.45, 0.0);
    assert!(!m.upper, "drops below 0.5");
}

#[test]
fn ape_calls_are_deterministic_and_block_size_independent() {
    for (id, c) in [("gorilla", "grunt"), ("gorilla", "hoot-series"), ("orangutan", "roar"), ("orangutan", "kiss-leaves")] {
        let a = render_at(id, c, FS, 128);
        assert_eq!(a, render_at(id, c, FS, 128), "{id} {c}: two renders differ");
        assert_eq!(a, render_at(id, c, FS, 1), "{id} {c}: block size 1 differs");
        assert_eq!(a, render_at(id, c, FS, 997), "{id} {c}: block size 997 differs");
    }
}

#[test]
fn every_ape_call_holds_at_every_device_rate() {
    // finite, sounding and below the limiter at a headset's 16 kHz up to 96 kHz
    for id in ["gorilla", "orangutan"] {
        let def = creature_by_id(id).unwrap();
        for c in &def.calls {
            let reference = sounding_time(&render_at(id, c.id, 48000.0, 128), 48000.0).0;
            for fs in [16000.0, 22050.0, 32000.0, 44100.0, 96000.0] {
                let x = render_at(id, c.id, fs, 128);
                assert!(x.iter().all(|v| v.is_finite()), "{id} {} at {fs}: NaN", c.id);
                let rms = (x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt();
                assert!(rms > 1e-3, "{id} {} at {fs}: silent", c.id);
                let clipped = x.iter().filter(|v| v.abs() > 0.7).count() as f64 / x.len() as f64;
                assert!(clipped < 2e-3, "{id} {} at {fs}: {:.2}% in the limiter", c.id, 100.0 * clipped);
                let d = sounding_time(&x, fs).0;
                assert!((d / reference - 1.0).abs() < 0.25, "{id} {} at {fs}: duration {d:.2} vs {reference:.2}", c.id);
            }
        }
    }
}

#[test]
fn spectrogram_similarity_ranks_like_with_like() {
    // the comparison tool itself: a call is closer to itself re-rendered at another rate than to
    // a different species' call
    let a = log_spectrogram(&render("orangutan", "roar"), FS, 48, 50.0, 8000.0, 0.01);
    let b = log_spectrogram(&render_at("orangutan", "roar", 44100.0, 128), 44100.0, 48, 50.0, 8000.0, 0.01);
    let c = log_spectrogram(&render("gorilla", "grumble"), FS, 48, 50.0, 8000.0, 0.01);
    let (same, other) = (spectrogram_similarity(&a, &b), spectrogram_similarity(&a, &c));
    assert!(same > 0.9 && same > other + 0.15, "same {same:.3}, other {other:.3}");
}
