//! Bioacoustic measurements for validating creature calls against published values and, when
//! available, appropriately licensed reference recordings: the parameters field studies report
//! (duration, f0, peak frequency, spectral centroid, bandwidth, pulse rate, envelope, noisiness)
//! and a spectrogram similarity.
//!
//! Offline analysis only: these allocate, and never run on the audio thread. Reference audio is
//! never read by the engine; a caller loads it (the CLI does) and passes samples in.

use super::fft::{Fft, hann, next_pow2};
use super::pitch::{YinOpts, yin_pitch};
use crate::math::{exp, js_max, js_min, log10, sqrt};

/// A call's measured acoustic parameters.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CallMeasures {
    /// sounding time above the envelope threshold (s), summed over segments
    pub duration: f64,
    /// number of separate sounding segments (grunts in a double grunt, pulses)
    pub segments: usize,
    /// median f0 over voiced frames (Hz); 0 if fewer than a fifth of frames are voiced
    pub f0_median: f64,
    /// 10th and 90th percentile of the voiced f0 track (Hz)
    pub f0_low: f64,
    pub f0_high: f64,
    /// fraction of sounding frames YIN called voiced
    pub voiced_fraction: f64,
    /// frequency of the highest long-term spectral energy above 20 Hz (Hz)
    pub peak_freq: f64,
    /// power-weighted mean frequency (Hz)
    pub centroid: f64,
    /// frequency range holding the central 90% of spectral power (Hz)
    pub band_low: f64,
    pub band_high: f64,
    /// spectral flatness 0 (tonal) … 1 (white noise), power-weighted over sounding frames
    pub flatness: f64,
    /// dominant amplitude-modulation rate of the envelope (Hz), 0 if none is clear
    pub am_rate: f64,
    /// how strong that modulation is (normalised autocorrelation at its lag, 0..1)
    pub am_depth: f64,
    /// time of the envelope's maximum relative to the sounding span (0 = start, 1 = end)
    pub peak_position: f64,
}

/// RMS envelope in frames of `hop` samples.
pub fn envelope(x: &[f32], hop: usize) -> Vec<f64> {
    x.chunks(hop).map(|c| sqrt(c.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / c.len() as f64)).collect()
}

/// Sounding frames: envelope within `db` dB of its maximum.
pub fn sounding(env: &[f64], db: f64) -> Vec<bool> {
    let max = env.iter().cloned().fold(0.0, f64::max);
    let thr = max * exp(-db / 20.0 * core::f64::consts::LN_10);
    env.iter().map(|e| max > 0.0 && *e >= thr).collect()
}

fn percentile(v: &mut [f64], q: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[js_min((q * (v.len() - 1) as f64).round(), (v.len() - 1) as f64) as usize]
}

/// Long-term power spectrum (linear) over the sounding frames, `nfft` points.
pub fn long_term_spectrum(x: &[f32], fs: f64, nfft: usize, mask: &[bool], hop: usize) -> (Vec<f64>, Vec<f64>, f64) {
    let fft = Fft::new(nfft);
    let win = hann(nfft);
    let mut acc = vec![0.0; nfft / 2];
    let mut flat_num = 0.0;
    let mut flat_den = 0.0;
    let mut start = 0usize;
    while start + nfft <= x.len() {
        let centre = (start + nfft / 2) / hop;
        if centre < mask.len() && mask[centre] {
            let mut re: Vec<f64> = (0..nfft).map(|i| x[start + i] as f64 * win[i]).collect();
            let mut im = vec![0.0; nfft];
            fft.transform(&mut re, &mut im);
            let mut frame_pow = 0.0;
            let mut log_sum = 0.0;
            let mut lin_sum = 0.0;
            let lo = js_max(1.0, (20.0 * nfft as f64 / fs).ceil()) as usize;
            let hi = js_min((nfft / 2) as f64, (8000.0 * nfft as f64 / fs).floor()) as usize;
            for k in 0..nfft / 2 {
                let p = re[k] * re[k] + im[k] * im[k];
                acc[k] += p;
                if k >= lo && k < hi {
                    frame_pow += p;
                    log_sum += crate::math::ln(p + 1e-30);
                    lin_sum += p;
                }
            }
            let n = (hi - lo) as f64;
            if lin_sum > 0.0 {
                let flat = exp(log_sum / n) / (lin_sum / n);
                flat_num += flat * frame_pow;
                flat_den += frame_pow;
            }
        }
        start += nfft / 4;
    }
    let freqs = (0..nfft / 2).map(|k| k as f64 * fs / nfft as f64).collect();
    (freqs, acc, if flat_den > 0.0 { flat_num / flat_den } else { 0.0 })
}

/// Dominant envelope modulation between `lo` and `hi` Hz (autocorrelation of the mean-removed
/// envelope over the sounding span, sampled every `hop` samples).
pub fn modulation(env: &[f64], fs: f64, hop: usize, lo: f64, hi: f64) -> (f64, f64) {
    let rate = fs / hop as f64;
    let mean = env.iter().sum::<f64>() / env.len().max(1) as f64;
    let e: Vec<f64> = env.iter().map(|v| v - mean).collect();
    let r0: f64 = e.iter().map(|v| v * v).sum();
    if r0 <= 0.0 {
        return (0.0, 0.0);
    }
    let min_lag = js_max(1.0, (rate / hi).floor()) as usize;
    let max_lag = js_min((e.len() / 2) as f64, (rate / lo).ceil()) as usize;
    let r = |lag: usize| -> f64 { (0..e.len() - lag).map(|i| e[i] * e[i + lag]).sum::<f64>() / r0 };
    // local maxima of the autocorrelation, then the shortest lag within 85% of the strongest: a
    // pattern repeating every 2 pulses (alternating pulse strength) also peaks at twice the lag,
    // and taking the highest peak would halve the rate (an octave error, as in pitch tracking)
    let mut peaks: Vec<(usize, f64)> = Vec::new();
    let mut prev = r(min_lag.saturating_sub(1).max(1));
    for lag in min_lag..=max_lag {
        let cur = r(lag);
        let next = if lag < max_lag { r(lag + 1) } else { f64::NEG_INFINITY };
        if cur > prev && cur >= next {
            peaks.push((lag, cur));
        }
        prev = cur;
    }
    let top = peaks.iter().map(|p| p.1).fold(0.0, f64::max);
    let best = peaks.iter().copied().find(|p| p.1 >= 0.85 * top).unwrap_or((0, 0.0));
    if best.0 == 0 || best.1 < 0.2 { (0.0, best.1.max(0.0)) } else { (rate / best.0 as f64, best.1) }
}

/// Sounding segments as frame ranges: runs of sounding frames, bridging gaps under 15 ms and
/// dropping runs under 20 ms.
fn runs(mask: &[bool], hop: usize, fs: f64) -> Vec<(usize, usize)> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for (i, on) in mask.iter().enumerate() {
        if *on {
            match runs.last_mut() {
                Some((_, end)) if i - *end <= 3 => *end = i,
                _ => runs.push((i, i)),
            }
        }
    }
    runs.retain(|(a, b)| (b - a + 1) * hop >= (fs * 0.02) as usize);
    runs
}

/// Sounding time (s) and number of segments: the cheap part of [`measure`].
pub fn sounding_time(x: &[f32], fs: f64) -> (f64, usize) {
    let hop = js_max(1.0, (fs * 0.005).round()) as usize;
    let r = runs(&sounding(&envelope(x, hop), 25.0), hop, fs);
    (r.iter().map(|(a, b)| (b - a + 1) as f64 * hop as f64 / fs).sum(), r.len())
}

/// Measure a call. `min_f0`/`max_f0` bound the pitch search (field studies set them per species).
pub fn measure(x: &[f32], fs: f64, min_f0: f64, max_f0: f64) -> CallMeasures {
    let hop = js_max(1.0, (fs * 0.005).round()) as usize; // 5 ms
    let env = envelope(x, hop);
    let mask = sounding(&env, 25.0);
    let mut m = CallMeasures::default();
    let runs = runs(&mask, hop, fs);
    m.segments = runs.len();
    m.duration = runs.iter().map(|(a, b)| (b - a + 1) as f64 * hop as f64 / fs).sum();
    let (span_a, span_b) = (runs.first().map_or(0, |r| r.0), runs.last().map_or(0, |r| r.1));
    if span_b > span_a {
        let peak_i = (span_a..=span_b).max_by(|a, b| env[*a].partial_cmp(&env[*b]).unwrap()).unwrap();
        m.peak_position = (peak_i - span_a) as f64 / (span_b - span_a) as f64;
    }
    // f0 track: YIN frames of at least three periods of the lowest f0
    let frame = next_pow2(3.0 * fs / min_f0).max(1024);
    let mut f0s = Vec::new();
    let mut frames = 0usize;
    let mut start = 0usize;
    let step = (fs * 0.01) as usize;
    while start + frame <= x.len() {
        let centre = (start + frame / 2) / hop;
        if centre < mask.len() && mask[centre] {
            frames += 1;
            let f: Vec<f64> = x[start..start + frame].iter().map(|v| *v as f64).collect();
            let p = yin_pitch(&f, fs, YinOpts { min_f0: Some(min_f0), max_f0: Some(max_f0), threshold: Some(0.25) });
            if p.f0 > 0.0 {
                f0s.push(p.f0);
            }
        }
        start += step;
    }
    m.voiced_fraction = if frames > 0 { f0s.len() as f64 / frames as f64 } else { 0.0 };
    if m.voiced_fraction >= 0.2 {
        m.f0_median = percentile(&mut f0s.clone(), 0.5);
        m.f0_low = percentile(&mut f0s.clone(), 0.1);
        m.f0_high = percentile(&mut f0s, 0.9);
    }
    // spectrum: ~2.7 Hz resolution resolves the gorilla's 30 Hz fundamentals
    let nfft = next_pow2(fs / 3.0);
    let (freqs, pow, flat) = long_term_spectrum(x, fs, nfft, &mask, hop);
    m.flatness = flat;
    let lo = freqs.iter().position(|f| *f >= 20.0).unwrap_or(0);
    let total: f64 = pow[lo..].iter().sum();
    if total > 0.0 {
        // the peak of a smoothed spectrum, 1/6 octave wide (plus two bins) (field studies read
        // peak frequency from spectrograms of ~100 Hz bandwidth; a single FFT bin of a noisy call
        // is not stable)
        let df = freqs[1];
        let mut best = (lo, 0.0f64);
        for i in lo..pow.len() {
            let half = freqs[i] * 0.0578 / df + 2.0;
            let (a, b) = ((i as f64 - half).max(lo as f64) as usize, js_min(i as f64 + half, (pow.len() - 1) as f64) as usize);
            let v = pow[a..=b].iter().sum::<f64>() / (b - a + 1) as f64;
            if v > best.1 {
                best = (i, v);
            }
        }
        m.peak_freq = freqs[best.0];
        m.centroid = (lo..pow.len()).map(|i| freqs[i] * pow[i]).sum::<f64>() / total;
        let mut cum = 0.0;
        for i in lo..pow.len() {
            cum += pow[i];
            if m.band_low == 0.0 && cum >= 0.05 * total {
                m.band_low = freqs[i];
            }
            if cum >= 0.95 * total {
                m.band_high = freqs[i];
                break;
            }
        }
    }
    let sound_env: Vec<f64> = if span_b > span_a { env[span_a..=span_b].to_vec() } else { env.clone() };
    let (rate, depth) = modulation(&sound_env, fs, hop, 1.5, 20.0);
    m.am_rate = rate;
    m.am_depth = depth;
    m
}

/// Log-magnitude spectrogram (dB, floored 60 dB below the maximum) on a mel-like grid: `bands`
/// log-spaced bands between `f_lo` and `f_hi`, frames every `hop_s` seconds. For comparing a
/// synthetic call with a recording at the same scale.
pub fn log_spectrogram(x: &[f32], fs: f64, bands: usize, f_lo: f64, f_hi: f64, hop_s: f64) -> Vec<Vec<f64>> {
    let nfft = next_pow2(fs * 0.04);
    let hop = js_max(1.0, (fs * hop_s).round()) as usize;
    let fft = Fft::new(nfft);
    let win = hann(nfft);
    let edges: Vec<f64> = (0..=bands).map(|b| f_lo * crate::math::pow(f_hi / f_lo, b as f64 / bands as f64)).collect();
    let mut out: Vec<Vec<f64>> = Vec::new();
    let mut start = 0usize;
    while start + nfft <= x.len() {
        let mut re: Vec<f64> = (0..nfft).map(|i| x[start + i] as f64 * win[i]).collect();
        let mut im = vec![0.0; nfft];
        fft.transform(&mut re, &mut im);
        let mut row = vec![0.0; bands];
        for k in 1..nfft / 2 {
            let f = k as f64 * fs / nfft as f64;
            if f < f_lo || f >= f_hi {
                continue;
            }
            let b = edges.iter().position(|e| *e > f).unwrap_or(bands + 1).saturating_sub(1).min(bands - 1);
            row[b] += re[k] * re[k] + im[k] * im[k];
        }
        out.push(row.iter().map(|p| 10.0 * log10(p + 1e-30)).collect());
        start += hop;
    }
    let max = out.iter().flatten().cloned().fold(f64::NEG_INFINITY, f64::max);
    for row in &mut out {
        for v in row.iter_mut() {
            *v = js_max(*v, max - 60.0);
        }
    }
    out
}

/// Similarity of two log spectrograms (0..1): the Pearson correlation of their time-averaged
/// spectral shapes, mapped to 0..1, times the correlation of their (resampled) energy contours.
/// A coarse, level-independent match of spectral envelope and timing, not a perceptual model.
pub fn spectrogram_similarity(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let mean_spec = |s: &[Vec<f64>]| -> Vec<f64> { (0..s[0].len()).map(|k| s.iter().map(|r| r[k]).sum::<f64>() / s.len() as f64).collect() };
    let contour = |s: &[Vec<f64>], n: usize| -> Vec<f64> {
        (0..n).map(|i| { let r = &s[js_min(((i as f64 + 0.5) * s.len() as f64 / n as f64).floor(), (s.len() - 1) as f64) as usize]; r.iter().sum::<f64>() / r.len() as f64 }).collect()
    };
    let corr = |x: &[f64], y: &[f64]| -> f64 {
        let n = x.len().min(y.len()) as f64;
        let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
        let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
        for (p, q) in x.iter().zip(y) {
            sxy += (p - mx) * (q - my);
            sxx += (p - mx) * (p - mx);
            syy += (q - my) * (q - my);
        }
        if sxx <= 0.0 || syy <= 0.0 { 0.0 } else { sxy / sqrt(sxx * syy) }
    };
    let spec = 0.5 * (1.0 + corr(&mean_spec(a), &mean_spec(b)));
    let tc = 0.5 * (1.0 + corr(&contour(a, 64), &contour(b, 64)));
    spec * tc
}
