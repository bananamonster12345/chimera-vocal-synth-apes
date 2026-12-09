//! Western/mountain gorilla, adult male: a long tract, a large laryngeal air sac reaching into the
//! chest, and vocal folds that make very low, often irregular close calls.
//!
//! Evidence classes (see `docs/great-apes.md` for the full table):
//! - **Measured** (Hedwig et al. 2014, mountain gorillas; summarised in Hedwig et al. 2015):
//!   atonal grunts ≈0.32 s with their energy peak ≈184 Hz (74–384); tonal grunts ≈0.22 s at
//!   f0 ≈40 Hz (13–82); grumbles ≈1.34 s at f0 ≈31 Hz (11–65).
//! - **Measured** (Perlman & Salmi 2017): hoot series ≈4 hoots/s, accelerating towards the end;
//!   whinnies, copulation grunts and display growls pulse at ≈9–10 per second.
//! - **Measured** (Ekström et al., gorilla hoots and soft hoots): F1 ≈240 Hz.
//! - **Observed** (Salmi et al. 2014): frequency modulation is not a noticeable property of
//!   gorilla calls, so none of these calls glides.
//! - **Published estimate**: vocal tract length ≈22 cm (the value Ekström et al. use).
//! - **Engineering approximation**: every area, the trachea, nasal tract and air-sac geometry
//!   (no volumes or areas for gorillas were found), wall properties, source amplitude.
//! - **Uncalibrated**: the f0 of hoots and display growls (no published value was found).

use super::ape::{ApeAirway, ApeSpec, Membrane, Pulser, SacSpec, ape_airway};
use super::build::{CMH2O, fill_areas};
use super::mammal::{mammal_noise, step_glottis};
use super::types::{CallDef, CallKey, CreatureDef, CreatureGroup, CreatureSim, Curve, GateTimes, ParamDef};
use crate::airway::network::{AirwayNetwork, Tube};
use crate::math::js_min;

pub const PITCH: usize = 0;
pub const PRESSURE: usize = 1;
pub const MEMBRANE: usize = 2;
pub const MOUTH: usize = 3;
pub const ROUND: usize = 4;
pub const SAC: usize = 5;
pub const PULSE_RATE: usize = 6;
pub const PULSE: usize = 7;
pub const BREATH: usize = 8;

/// The gorilla's airway. Lengths sum to the published 22 cm tract estimate; areas are
/// approximations scaled from a large male's head.
pub const SPEC: ApeSpec = ApeSpec {
    trachea: (22.0, 4.0),
    pharynx: (9.0, 8.0),
    oral: (13.0, 8.0),
    nasal: (11.0, 2.5),
    sac: SacSpec { length: 14.0, area: 50.0, ostium: 0.35, radiation: 0.4 },
    cup: None,
    wall_radiation: 0.3,
};

pub struct Gorilla {
    a: ApeAirway,
    tubes: Vec<(&'static str, Tube)>,
    membrane: Membrane,
    pulser: Pulser,
    sac_open: f64,
}

fn create(fs: f64) -> Box<dyn CreatureSim> {
    let mut a = ape_airway(fs, SPEC);
    let g = &mut a.m.glottis_src;
    g.threshold = 2.0 * CMH2O;
    g.params.jitter = 0.012;
    g.params.shimmer = 0.06;
    g.params.drift = 8.0;
    let tubes = vec![("trachea", a.m.trachea), ("pharynx", a.m.pharynx), ("oral", a.m.oral), ("nasal", a.m.nasal.expect("ape has a nose")), ("sac", a.sac)];
    Box::new(Gorilla { a, tubes, membrane: Membrane::default(), pulser: Pulser::default(), sac_open: 0.0 })
}

impl CreatureSim for Gorilla {
    fn net(&self) -> Option<&AirwayNetwork> {
        Some(&self.a.m.net)
    }
    fn net_mut(&mut self) -> Option<&mut AirwayNetwork> {
        Some(&mut self.a.m.net)
    }
    fn tubes(&self) -> &[(&'static str, Tube)] {
        &self.tubes
    }
    fn gain(&self) -> f64 {
        GAIN
    }
    fn control(&mut self, p: &[f64], gate: f64, dt: f64) {
        let pulse = p[PULSE];
        let ph = self.pulser.next(p[PULSE_RATE], 0.55, dt);
        let drive = 1.0 - pulse + pulse * ph;
        let a = &mut self.a;
        a.m.net.set_fixed_pressure(a.m.lungs, p[PRESSURE] * CMH2O * gate * drive);
        let breath = p[BREATH];
        let g = &mut a.m.glottis_src.params;
        g.amplitude = 0.45;
        g.effort = 0.75;
        g.open_quotient = 0.6;
        g.skew = 0.6;
        g.closure_sharpness = 0.5;
        g.abduction = 0.02 + 0.1 * breath;
        g.chink = 0.01 + 0.04 * breath;
        self.membrane.apply(g, p[PITCH], p[MEMBRANE], 0.0);
        let mouth = p[MOUTH];
        let round = p[ROUND];
        // lips: spread (an open jaw) or rounded and protruded (hoots); closed, the call leaves
        // through the nose
        let lips = (1.0 - round) * 9.0 * mouth + round * (0.15 + 0.3 * mouth);
        let ph_areas = fill_areas(a.m.pharynx, |_| SPEC.pharynx.1, &mut a.m.phar_area);
        a.m.net.set_tube_targets(a.m.pharynx, ph_areas, None, None);
        let body = 7.0 + 4.0 * mouth;
        // the lips: 2 cm spread, protruding to 4.5 cm when rounded (calibrated to hoot F1)
        let lip_span = 0.15 + 0.2 * round;
        let or_areas = fill_areas(a.m.oral, |u| if u > 1.0 - lip_span { lips } else { body }, &mut a.m.oral_area);
        a.m.net.set_tube_targets(a.m.oral, or_areas, None, None);
        if let Some(v) = a.m.velum {
            a.m.net.set_port_target(v, 0.15 + 1.6 * js_min(1.0, (0.35 - mouth).max(0.0) / 0.35));
        }
        self.sac_open = p[SAC];
        a.set_sac(self.sac_open);
        mammal_noise(&mut a.m, 2.5e-6 * (0.2 + breath * breath), None);
    }
    #[inline]
    fn sample(&mut self) -> f64 {
        step_glottis(&mut self.a.m);
        self.a.m.net.step()
    }
    fn flush_tiny(&mut self) {
        self.a.m.glottis_src.flush_tiny();
    }
    fn source_state(&self, out: &mut Vec<(&'static str, f64)>) {
        out.clear();
        out.push(("glottis", js_min(1.0, self.a.m.glottis_src.area / 0.5)));
        out.push(("sac", self.sac_open));
    }
}

/// Fixed output normalisation (calibrated so the loudest call peaks below the soft clip).
pub const GAIN: f64 = 0.55e-6;

pub fn def() -> CreatureDef {
    let k = CallKey::new;
    // the performer's resting posture for every call to start from
    let rest = |pitch: f64| [("gate", 0.0), ("pitch", pitch)];
    CreatureDef {
        id: "gorilla",
        name: "Gorilla",
        latin: "Gorilla gorilla",
        group: CreatureGroup::Primate,
        blurb: "Very low grunts and grumbles from large vocal folds with vocal membranes, a 22 cm tract, and an air sac that reaches into the chest.",
        role: "Sub-bass grunts, rhythmic hoots and pulsed growls",
        // 2: at 1 a 48 kHz device would simulate at 48 kHz and a 96 kHz one at 96 kHz, and the
        // turbulence (fixed variance per sample) is brighter at the lower rate, enough to bury the
        // grumble's 30 Hz periodicity. At 2 both run at 96 kHz and sound the same.
        oversample: 2,
        gate_times: Some(GateTimes { attack: 0.015, release: 0.05 }),
        params: vec![
            ParamDef::new("pitch", "Pitch", 10.0, 320.0, 40.0).unit("Hz").log().smooth(0.03).pitch(),
            ParamDef::new("pressure", "Breath pressure", 2.0, 35.0, 10.0).unit("cmH₂O").smooth(0.02),
            ParamDef::new("membrane", "Vocal membranes", 0.0, 1.0, 0.2).smooth(0.04),
            ParamDef::new("mouth", "Mouth open", 0.0, 1.0, 0.3).smooth(0.03),
            ParamDef::new("round", "Lip rounding", 0.0, 1.0, 0.0).smooth(0.04),
            ParamDef::new("sac", "Air sac", 0.0, 1.0, 0.5).smooth(0.06),
            ParamDef::new("pulseRate", "Pulse rate", 2.0, 16.0, 4.0).unit("Hz").log().smooth(0.05),
            ParamDef::new("pulse", "Pulsing", 0.0, 1.0, 0.0).smooth(0.03),
            ParamDef::new("breath", "Breathiness", 0.0, 1.0, 0.25).smooth(0.04),
        ],
        calls: vec![
            // broadband / noisy: the membranes at the centre of their instability band (chaotic source),
            // a near-closed mouth, energy peak ~184 Hz
            CallDef::new(
                "grunt",
                "Grunt",
                "Atonal close call: about a third of a second, noisy, through a near-closed mouth",
                Some(110.0),
                vec![
                    k(0.0, &[&rest(110.0)[..], &[("membrane", 0.58), ("mouth", 0.12), ("round", 0.0), ("pulse", 0.0), ("breath", 0.9), ("pressure", 13.0), ("sac", 0.3)]].concat()),
                    k(0.015, &[("gate", 1.0)]),
                    k(0.3, &[("gate", 1.0)]),
                    k(0.33, &[("gate", 0.0)]),
                ],
            ),
            // tonal, very low f0 (~40 Hz), given twice
            CallDef::new(
                "double-grunt",
                "Double grunt",
                "Two short tonal grunts around 40 Hz",
                Some(40.0),
                vec![
                    k(0.0, &[&rest(40.0)[..], &[("membrane", 0.15), ("mouth", 0.25), ("round", 0.0), ("pulse", 0.0), ("breath", 0.2), ("pressure", 11.0), ("sac", 0.5)]].concat()),
                    k(0.015, &[("gate", 1.0)]),
                    k(0.21, &[("gate", 1.0)]),
                    k(0.23, &[("gate", 0.0)]),
                    k(0.48, &[("gate", 0.0)]),
                    k(0.5, &[("gate", 1.0)]),
                    k(0.7, &[("gate", 1.0)]),
                    k(0.72, &[("gate", 0.0)]),
                ],
            ),
            // noisy, irregular phonation, long and very low (~31 Hz)
            CallDef::new(
                "grumble",
                "Grumble",
                "A second and a half of low, irregular rumbling",
                Some(31.0),
                vec![
                    k(0.0, &[&rest(31.0)[..], &[("membrane", 0.5), ("mouth", 0.15), ("round", 0.0), ("pulse", 0.0), ("breath", 0.4), ("pressure", 9.0), ("sac", 0.6)]].concat()),
                    k(0.04, &[("gate", 1.0)]),
                    k(1.3, &[("gate", 1.0)]),
                    k(1.38, &[("gate", 0.0)]),
                ],
            ),
            // harmonic, pulsed, a sequence: rounded-lip hoots accelerating from ~3 to ~6 per second
            CallDef::new(
                "hoot-series",
                "Hoot series",
                "Rounded hoots that speed up, about four a second; f0 uncalibrated",
                Some(180.0),
                vec![
                    k(0.0, &[&rest(180.0)[..], &[("membrane", 0.1), ("mouth", 0.4), ("round", 1.0), ("breath", 0.3), ("pressure", 14.0), ("sac", 0.1), ("pulse", 1.0), ("pulseRate", 3.0)]].concat()),
                    k(0.02, &[("gate", 1.0)]),
                    k(3.2, &[("pulseRate", 6.0)]).curve(Curve::Exp),
                    k(3.3, &[("gate", 0.0)]),
                ],
            ),
            // pulsed, amplitude-modulated at ~9.5 per second (an air-sac hypothesis, Perlman & Salmi)
            CallDef::new(
                "display-growl",
                "Display growl",
                "Pulsed growl at about ten pulses a second, as in a silverback's display; f0 uncalibrated",
                Some(90.0),
                vec![
                    k(0.0, &[&rest(90.0)[..], &[("membrane", 0.45), ("mouth", 0.35), ("round", 0.0), ("breath", 0.35), ("pressure", 16.0), ("sac", 1.0), ("pulse", 0.9), ("pulseRate", 9.5)]].concat()),
                    k(0.02, &[("gate", 1.0)]),
                    k(1.9, &[("gate", 1.0)]),
                    k(2.0, &[("gate", 0.0)]),
                ],
            ),
        ],
        events: vec![],
        create,
    }
    .settled(0.35)
    .resolved()
}
