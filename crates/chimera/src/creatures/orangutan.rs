//! Bornean orangutan, flanged adult male (Pongo pygmaeus wurmbii): a large laryngeal air sac,
//! breathy, [u]-like long-call pulses through rounded, protruded lips, and kiss-squeaks sucked in
//! through pursed lips, sometimes into a hand or a bundle of leaves.
//!
//! Evidence classes (see `docs/great-apes.md` for the full table):
//! - **Measured** (Ekström, Moran, Sundberg & Lameira 2023, 36 climax pulses of six wild flanged
//!   males): f0 296 ± 59 Hz (173–378), pulse duration ≈0.81 s, F1 338 ± 56 Hz, F2 969 ± 164 Hz,
//!   breathy to the ear (incomplete glottal closure).
//! - **Published model** (same paper, Wormfrek tube model): a 12 cm tract lengthened by 3 cm of
//!   protruded lips of 0.4 cm², with an air-sac cavity, predicts F1 273 Hz, F2 1070 Hz. Its
//!   lengths and lip area are used here; they are the authors' assumptions, not measurements.
//! - **Observed** (Spillmann et al. 2010; Lameira et al.): long calls run from a grumbling
//!   build-up through climax pulses (roars: high) to sighs (low, a short rise then a long fall)
//!   and a bubbling tail-off.
//! - **Observed** (Hardus et al. 2009): the kiss-squeak is a sharp intake of air through pursed
//!   lips, brief, noisy and atonal; a hand, and more so leaves, lower its peak frequency without
//!   changing its duration or power.
//! - **Engineering approximation**: areas, trachea and nose, the air sac's size, the hand and
//!   leaf geometry, wall properties, source amplitude.
//! - **Uncalibrated**: the kiss-squeak's absolute peak frequency and duration (reported only in
//!   figures), sigh and grumble f0, the long call's timing.

use super::ape::{ApeAirway, ApeSpec, Membrane, Pulser, SacSpec, ape_airway};
use super::build::{CMH2O, fill_areas};
use super::mammal::{mammal_noise, step_glottis};
use super::types::{CallDef, CallKey, CreatureDef, CreatureGroup, CreatureSim, Curve, GateTimes, ParamDef};
use crate::airway::network::{AirwayNetwork, Tube};
use crate::math::{js_max, js_min};

pub const PITCH: usize = 0;
pub const PRESSURE: usize = 1;
pub const MEMBRANE: usize = 2;
pub const LIPS: usize = 3;
pub const SAC: usize = 4;
pub const BREATH: usize = 5;
pub const INHALE: usize = 6;
pub const CUP: usize = 7;
pub const PULSE_RATE: usize = 8;
pub const PULSE: usize = 9;

/// Fraction of the oral tube that is protruded lip (3 cm, after the published tube model).
pub const LIP_SPAN: f64 = 3.0 / 12.0;

pub const SPEC: ApeSpec = ApeSpec {
    trachea: (20.0, 3.5),
    pharynx: (9.0, 3.5),
    // 9 cm of mouth + 3 cm of protruded lips; lengths and areas calibrated to the measured F1/F2
    oral: (12.0, 6.0),
    nasal: (9.0, 2.0),
    sac: SacSpec { length: 12.0, area: 45.0, ostium: 0.35, radiation: 0.4 },
    cup: Some(3.0),
    wall_radiation: 0.3,
};

pub struct Orangutan {
    a: ApeAirway,
    tubes: Vec<(&'static str, Tube)>,
    membrane: Membrane,
    pulser: Pulser,
    sac_open: f64,
    inhale: f64,
}

fn create(fs: f64) -> Box<dyn CreatureSim> {
    let mut a = ape_airway(fs, SPEC);
    let g = &mut a.m.glottis_src;
    g.threshold = 2.2 * CMH2O;
    g.params.jitter = 0.008;
    g.params.shimmer = 0.05;
    g.params.drift = 10.0;
    let cup = a.cup.expect("orangutan has a cup");
    let tubes = vec![("trachea", a.m.trachea), ("pharynx", a.m.pharynx), ("oral", a.m.oral), ("nasal", a.m.nasal.expect("ape has a nose")), ("sac", a.sac), ("cup", cup)];
    Box::new(Orangutan { a, tubes, membrane: Membrane::default(), pulser: Pulser::default(), sac_open: 0.0, inhale: 0.0 })
}

impl CreatureSim for Orangutan {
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
        let inhale = p[INHALE];
        self.inhale = inhale;
        let pulse = p[PULSE];
        let ph = self.pulser.next(p[PULSE_RATE], 0.5, dt);
        let drive = 1.0 - pulse + pulse * ph;
        let a = &mut self.a;
        // exhaled calls push; the kiss-squeak sucks air in (negative lung pressure)
        a.m.net.set_fixed_pressure(a.m.lungs, p[PRESSURE] * CMH2O * gate * drive * (1.0 - 2.0 * inhale));
        let breath = p[BREATH];
        let g = &mut a.m.glottis_src.params;
        g.amplitude = 0.3 * (1.0 - inhale);
        g.effort = 0.7;
        g.open_quotient = 0.66;
        g.skew = 0.6;
        g.closure_sharpness = 0.45;
        // breathy: the folds don't meet fully (incomplete closure); inhaling, they stand wide open
        g.abduction = 0.02 + 0.09 * breath + 1.5 * inhale;
        g.chink = 0.012 + 0.05 * breath;
        self.membrane.apply(g, p[PITCH], p[MEMBRANE], 0.0);
        let lips = p[LIPS];
        let ph_areas = fill_areas(a.m.pharynx, |_| SPEC.pharynx.1, &mut a.m.phar_area);
        a.m.net.set_tube_targets(a.m.pharynx, ph_areas, None, None);
        let or_areas = fill_areas(a.m.oral, |u| if u > 1.0 - LIP_SPAN { lips } else { SPEC.oral.1 }, &mut a.m.oral_area);
        a.m.net.set_tube_targets(a.m.oral, or_areas, None, None);
        if let Some(v) = a.m.velum {
            a.m.net.set_port_target(v, 0.08);
        }
        self.sac_open = p[SAC] * (1.0 - inhale);
        a.set_sac(self.sac_open);
        a.set_cup(p[CUP]);
        // aspiration at the glottis while voicing; while sucking in, the turbulence is at the lips
        mammal_noise(&mut a.m, 1.5e-6 * (0.3 + breath) * (1.0 - inhale), Some(js_max(1e-12, 2.2e-4 * inhale)));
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
        out.push(("glottis", js_min(1.0, self.a.m.glottis_src.area / 0.35)));
        out.push(("sac", self.sac_open));
        out.push(("lips", self.inhale));
    }
}

/// Fixed output normalisation (calibrated so the loudest call peaks below the soft clip).
pub const GAIN: f64 = 0.4e-6;

pub fn def() -> CreatureDef {
    let k = CallKey::new;
    // every exhaled call starts from the same posture
    let voiced = |pitch: f64, pressure: f64| {
        vec![("gate", 0.0), ("pitch", pitch), ("pressure", pressure), ("inhale", 0.0), ("cup", 0.0), ("pulse", 0.0), ("lips", 0.4), ("sac", 0.1), ("breath", 0.45), ("membrane", 0.2)]
    };
    // the hand or leaves come to the lips first (slowly: a moving hand pumps air), then the
    // breath is sucked in; the hand stays until the call has ended
    let kiss = |cup: f64| {
        vec![
            k(0.0, &[("gate", 0.0), ("inhale", 1.0), ("cup", 0.0), ("lips", 0.0), ("pressure", 9.0), ("pulse", 0.0)]).curve(Curve::Step),
            k(0.25, &[("cup", cup)]),
            k(0.3, &[("gate", 1.0), ("lips", 0.0)]),
            // the pursed lips part a crack: the "kiss"
            k(0.32, &[("lips", 0.12)]).curve(Curve::Step),
            k(0.48, &[("lips", 0.08)]),
            k(0.5, &[("gate", 0.0)]),
            k(0.62, &[("lips", 0.4), ("inhale", 0.0)]).curve(Curve::Step),
        ]
    };
    // one climax pulse (roar): breathy, [u]-like, f0 rising into ~300 Hz and easing off
    let roar = |t: f64, peak: f64| {
        vec![
            k(t, &[("gate", 0.0), ("pitch", peak * 0.82), ("membrane", 0.25), ("lips", 0.4), ("sac", 0.1), ("pressure", 16.0), ("breath", 0.45), ("pulse", 0.0)]),
            k(t + 0.05, &[("gate", 1.0)]),
            k(t + 0.4, &[("pitch", peak)]).curve(Curve::Exp),
            k(t + 0.76, &[("pitch", peak * 0.88), ("gate", 1.0)]).curve(Curve::Exp),
            k(t + 0.82, &[("gate", 0.0)]),
        ]
    };
    // a sigh: low and soft, a short rise then a long fall
    let sigh = |t: f64| {
        vec![
            k(t, &[("gate", 0.0), ("pitch", 150.0), ("pressure", 8.0), ("breath", 0.65), ("lips", 0.6), ("membrane", 0.15)]),
            k(t + 0.04, &[("gate", 1.0)]),
            k(t + 0.18, &[("pitch", 175.0)]).curve(Curve::Exp),
            k(t + 1.15, &[("pitch", 95.0), ("gate", 1.0)]).curve(Curve::Exp),
            k(t + 1.25, &[("gate", 0.0)]),
        ]
    };
    let mut long_call = vec![
        // build-up: grumbling, aperiodic, pulsed
        k(0.0, &[voiced(110.0, 8.0), vec![("membrane", 0.55), ("lips", 0.7), ("sac", 0.6), ("pulse", 0.7), ("pulseRate", 5.0)]].concat()),
        k(0.05, &[("gate", 1.0)]),
        k(2.8, &[("gate", 1.0), ("pressure", 12.0)]),
        k(2.95, &[("gate", 0.0), ("pulse", 0.0)]),
    ];
    for (i, t) in [3.4, 4.8, 6.1, 7.3].iter().enumerate() {
        long_call.extend(roar(*t, [280.0, 300.0, 310.0, 295.0][i]));
    }
    for t in [8.9, 10.5, 12.0] {
        long_call.extend(sigh(t));
    }
    // bubbling tail-off: fast soft pulses
    long_call.extend([
        k(13.5, &[("gate", 0.0), ("pitch", 120.0), ("pressure", 7.0), ("membrane", 0.5), ("pulse", 1.0), ("pulseRate", 9.0), ("lips", 0.7)]),
        k(13.55, &[("gate", 1.0)]),
        k(15.5, &[("gate", 1.0), ("pulseRate", 6.0)]).curve(Curve::Exp),
        k(15.6, &[("gate", 0.0), ("pulse", 0.0)]),
    ]);
    let mut roar_call = vec![k(0.0, &voiced(296.0 * 0.82, 16.0))];
    roar_call.extend(roar(0.0, 296.0));
    let mut sigh_call = vec![k(0.0, &voiced(150.0, 8.0))];
    sigh_call.extend(sigh(0.0));
    CreatureDef {
        id: "orangutan",
        name: "Bornean orangutan",
        latin: "Pongo pygmaeus",
        group: CreatureGroup::Primate,
        blurb: "Breathy, [u]-like long calls through rounded lips and a huge throat sac; kiss-squeaks sucked in through pursed lips, lowered with a hand or leaves.",
        role: "Booming sequences, falling sighs, percussive squeaks",
        oversample: 2,
        gate_times: Some(GateTimes { attack: 0.012, release: 0.05 }),
        params: vec![
            ParamDef::new("pitch", "Pitch", 60.0, 600.0, 296.0).unit("Hz").log().smooth(0.03).pitch(),
            ParamDef::new("pressure", "Breath pressure", 2.0, 35.0, 14.0).unit("cmH₂O").smooth(0.02),
            ParamDef::new("membrane", "Vocal membranes", 0.0, 1.0, 0.2).smooth(0.04),
            ParamDef::new("lips", "Lip opening", 0.02, 6.0, 0.4).unit("cm²").log().smooth(0.01).digits(2),
            ParamDef::new("sac", "Air sac", 0.0, 1.0, 0.1).smooth(0.06),
            ParamDef::new("breath", "Breathiness", 0.0, 1.0, 0.45).smooth(0.04),
            ParamDef::new("inhale", "Exhale ↔ inhale", 0.0, 1.0, 0.0).smooth(0.004),
            ParamDef::new("cup", "Hand ↔ leaves", 0.0, 1.0, 0.0).smooth(0.08),
            ParamDef::new("pulseRate", "Pulse rate", 2.0, 16.0, 7.0).unit("Hz").log().smooth(0.05),
            ParamDef::new("pulse", "Pulsing", 0.0, 1.0, 0.0).smooth(0.03),
        ],
        calls: vec![
            CallDef::new("long-call", "Long call", "Grumbling build-up, four roars, three falling sighs and a bubbling tail-off", Some(296.0), long_call),
            CallDef::new("roar", "Roar", "One climax pulse: about 0.8 s, breathy, [u]-like, near 300 Hz", Some(296.0), roar_call),
            CallDef::new("sigh", "Sigh", "Soft and low: a short rise, then a long fall", Some(150.0), sigh_call),
            CallDef::new("kiss-squeak", "Kiss-squeak", "Air sucked in sharply through pursed lips", None, kiss(0.0)),
            CallDef::new("kiss-hand", "Kiss-squeak, hand", "The same into a hand held to the lips: lower", None, kiss(0.5)),
            CallDef::new("kiss-leaves", "Kiss-squeak, leaves", "Into a bundle of leaves: lower still", None, kiss(1.0)),
        ],
        events: vec![],
        create,
    }
    .settled(0.35)
    .resolved()
}
