//! Shared anatomy for the great apes (gorilla, orangutan): what both have that the human voice and
//! the other mammals here lack.
//!
//! - **Laryngeal air sac.** Every great ape has large, soft-walled lateral ventricular sacs: they
//!   grow out of the laryngeal ventricles, between the false and the true vocal folds, and reach
//!   into the neck, chest and armpits (Hewitt, MacLarnon & Jones 2002; Nishimura et al. 2007).
//!   Modelled as a compliant, radiating side branch joined just above the glottis through a
//!   variable *ostium* port. Acoustically it is a Helmholtz-like resonator hung off the tract,
//!   which adds a low resonance and shifts the tract's own (de Boer 2009).
//! - **Vocal membranes.** Thin membranes rising from the vocal folds, present in every nonhuman
//!   primate and lost in humans, make the source prone to frequency jumps, subharmonics and chaos
//!   (Nishimura et al. 2022). [`Membrane`] is a *phenomenological* stand-in, not a biomechanical
//!   membrane: it drives the existing glottis's bifurcation (`chaos`) through an instability band
//!   and, past it, jumps (with hysteresis) to an upper register.
//! - **A front cup** (optional): a short tube after the lips, standing for a hand or a bundle of
//!   leaves held to the mouth (orangutan kiss-squeaks, Hardus et al. 2009). Open, it is as wide as
//!   free air; closing its exit adds a front cavity and a constriction, which lowers the call.
//!
//! Every dimension here is an engineering approximation unless the creature's file says otherwise
//! (see `docs/great-apes.md` for which numbers are measured, published estimates or calibrated).

use super::build::{TubeArea, TubeOpts, lungs, tube};
use super::mammal::MammalAirway;
use crate::airway::network::{AirwayNetwork, PortSpec, Tube};
use crate::math::{PI, js_max, js_min, pow, sin, sqrt};
use crate::physics::{WALL_NASAL, WALL_SOFT, WALL_TRACHEA, WallParams};
use crate::sources::glottis::{GlottisParams, ParametricGlottis};

/// Air-sac wall: far more compliant than the tract's soft tissue (an inflatable sac under skin).
/// Engineering approximation: no published wall impedance for ape air sacs was found.
pub const WALL_SAC: WallParams = WallParams { mass: 1.8, resistance: 1400.0, stiffness: 6.0e4 };

#[derive(Clone, Copy, Debug)]
pub struct SacSpec {
    /// sac length (cm) and cross-section (cm²): their product is the sac's volume
    pub length: f64,
    pub area: f64,
    /// ostium area (cm²) with the sac fully open to the larynx
    pub ostium: f64,
    /// fraction of the sac wall's motion that radiates (through the skin of neck and chest)
    pub radiation: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct ApeSpec {
    /// (length cm, area cm²)
    pub trachea: (f64, f64),
    pub pharynx: (f64, f64),
    pub oral: (f64, f64),
    pub nasal: (f64, f64),
    pub sac: SacSpec,
    /// a front cup after the lips (length cm); `None`: the lips radiate directly
    pub cup: Option<f64>,
    /// fraction of tract wall motion that radiates
    pub wall_radiation: f64,
}

/// The airway's free-air width for an open cup (cm²): wide enough to leave the lips' radiation
/// nearly as it was.
pub const CUP_OPEN: f64 = 40.0;

/// The cup's cavity (cm²): the space between lips and palm, an engineering approximation.
pub const CUP_CAVITY: f64 = 14.0;

pub struct ApeAirway {
    /// the shared mammal parts (lungs, trachea, glottis, pharynx, oral, velum, nasal)
    pub m: MammalAirway,
    pub sac: Tube,
    /// the ostium port (sac entrance)
    pub ostium: usize,
    pub ostium_max: f64,
    pub cup: Option<Tube>,
    pub cup_area: Vec<f64>,
    pub sac_area: Vec<f64>,
}

pub fn ape_airway(fs: f64, s: ApeSpec) -> ApeAirway {
    let mut net = AirwayNetwork::new(fs);
    let soft = TubeOpts { wall: Some(WALL_SOFT), wall_radiation: Some(s.wall_radiation), ..Default::default() };
    let trachea = tube(&mut net, "trachea", fs, s.trachea.0, TubeArea::Uniform(s.trachea.1), TubeOpts { wall: Some(WALL_TRACHEA), coarse: Some(1.6), max: Some(60.0), ..Default::default() });
    let pharynx = tube(&mut net, "pharynx", fs, s.pharynx.0, TubeArea::Uniform(s.pharynx.1), TubeOpts { perimeter_factor: Some(1.3), ..soft });
    let oral = tube(&mut net, "oral", fs, s.oral.0, TubeArea::Uniform(s.oral.1), TubeOpts { perimeter_factor: Some(1.5), ..soft });
    let nasal = tube(&mut net, "nasal", fs, s.nasal.0, TubeArea::Uniform(s.nasal.1), TubeOpts { wall: Some(WALL_NASAL), perimeter_factor: Some(2.6), viscous_factor: Some(2.0), ..Default::default() });
    let sac = tube(&mut net, "sac", fs, s.sac.length, TubeArea::Uniform(s.sac.area), TubeOpts { wall: Some(WALL_SAC), wall_radiation: Some(s.sac.radiation), perimeter_factor: Some(1.2), min: Some(4.0), ..Default::default() });
    let lung_node = lungs(&mut net, trachea.first_node(), s.trachea.1);
    let glottis = net.add_port(trachea.last_node(), pharynx.first_node(), PortSpec::new(0.0, 0.4).kinetic(0.37, 1.0).slit(sqrt(s.trachea.1) * 0.9));
    // the ventricles open just above the folds: the sac hangs off the first pharyngeal node
    let ostium = net.add_port(pharynx.first_node(), sac.first_node(), PortSpec::new(0.0, 0.8).kinetic(0.4, 0.9));
    net.connect(pharynx.last_node(), oral.first_node());
    let velum = net.add_port(pharynx.last_node(), nasal.first_node(), PortSpec::new(0.0, 1.0).kinetic(0.3, 0.8));
    net.add_radiation(nasal.last_node());
    let cup = s.cup.map(|len| {
        let c = tube(&mut net, "cup", fs, len, TubeArea::Uniform(CUP_CAVITY), TubeOpts { wall: Some(WALL_SOFT), viscous_factor: Some(2.5), min: Some(3.0), ..Default::default() });
        net.connect(oral.last_node(), c.first_node());
        net.add_radiation(c.last_node());
        c
    });
    if cup.is_none() {
        net.add_radiation(oral.last_node());
    }
    net.finalize();
    let m = MammalAirway {
        net,
        trachea,
        pharynx,
        oral,
        nasal: Some(nasal),
        lungs: lung_node,
        glottis,
        velum: Some(velum),
        glottis_src: ParametricGlottis::new(fs),
        phar_area: vec![0.0; pharynx.n],
        oral_area: vec![0.0; oral.n],
    };
    ApeAirway { m, sac, ostium, ostium_max: s.sac.ostium, cup_area: vec![0.0; cup.map_or(0, |c| c.n)], cup, sac_area: vec![s.sac.area; sac.n] }
}

impl ApeAirway {
    /// Open the sac's ostium (0..1 of its full area).
    pub fn set_sac(&mut self, open: f64) {
        let a = self.ostium_max * js_min(1.0, js_max(0.0, open));
        self.m.net.set_port_target(self.ostium, a);
    }

    /// Shape the front cup: 0 = open (free air), 0.5 = a hand, 1 = a bundle of leaves. The cup's
    /// cavity stays; its exit narrows (an engineering approximation of a hand or leaves held to
    /// the mouth, which neither the papers nor any measurement here describe geometrically).
    pub fn set_cup(&mut self, amount: f64) {
        let Some(c) = self.cup else { return };
        let k = js_min(1.0, js_max(0.0, amount));
        // the cavity in front of the lips stays the same (moving it would pump air: a thump);
        // only its exit narrows: free air → a hand's gap (≈1.2 cm²) → leaves (≈0.45 cm²)
        let exit = if k <= 0.5 { CUP_OPEN * pow(1.2 / CUP_OPEN, k / 0.5) } else { 1.2 * pow(0.45 / 1.2, (k - 0.5) / 0.5) };
        let n = c.n;
        for i in 0..n {
            self.cup_area[i] = if i + 1 == n { exit } else { CUP_CAVITY };
        }
        self.m.net.set_tube_targets(c, &self.cup_area, None, None);
    }
}

/// Phenomenological vocal-membrane layer over the parametric glottis.
///
/// `engage` 0..1 is how far the membranes take part in the oscillation:
/// - below ≈0.4 the folds vibrate stably;
/// - through ≈0.4–0.7 the source becomes unstable: period doubling, subharmonics, chaos (the
///   logistic-map bifurcation already in [`ParametricGlottis`]);
/// - past 0.7 the oscillation jumps to an upper register (f0 × [`MEMBRANE_JUMP`]) and stays there
///   until `engage` falls back below 0.5 (hysteresis, as in register breaks).
///
/// The jump ratio and thresholds are experimental parameters: Nishimura et al. (2022) show that
/// membranes produce instability and abrupt frequency jumps, but give no ratio for either ape.
#[derive(Clone, Copy, Debug, Default)]
pub struct Membrane {
    pub upper: bool,
}

/// Upper-register f0 ratio (experimental; requires calibration against recordings).
pub const MEMBRANE_JUMP: f64 = 1.6;

impl Membrane {
    /// Set `g.f0` and `g.chaos` from the commanded f0 and membrane engagement; `rough` is any
    /// extra irregularity the call asks for (added to the membrane's).
    pub fn apply(&mut self, g: &mut GlottisParams, f0: f64, engage: f64, rough: f64) {
        if !self.upper && engage > 0.7 {
            self.upper = true;
        } else if self.upper && engage < 0.5 {
            self.upper = false;
        }
        // instability peaks in the middle of the band and fades into the upper register
        let band = js_max(0.0, 1.0 - (engage - 0.58).abs() / 0.2);
        g.f0 = if self.upper { f0 * MEMBRANE_JUMP } else { f0 };
        // the glottis maps chaos to a logistic map, r = 2.9 + 1.1·chaos: the band's centre reaches
        // fully developed chaos (r = 4); its flanks pass period doubling and, briefly (chaos
        // ≈ 0.84-0.86, r ≈ 3.828-3.842), the period-3 window, as real nonlinear oscillators do
        g.chaos = js_min(1.0, rough + band);
        g.open_quotient = if self.upper { 0.5 } else { g.open_quotient };
    }
}

/// A raised-sine pulse train 0..1 at `rate` Hz with duty `duty`, advanced by `dt`: respiratory or
/// air-sac pulsing of the driving pressure (hoots, display growls, bubbles).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pulser {
    pub phase: f64,
}

impl Pulser {
    pub fn next(&mut self, rate: f64, duty: f64, dt: f64) -> f64 {
        self.phase += rate * dt;
        self.phase -= self.phase.floor();
        let d = js_min(0.95, js_max(0.1, duty));
        if self.phase < d { sin(PI * self.phase / d) } else { 0.0 }
    }
}
