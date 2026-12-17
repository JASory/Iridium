//! Checks binding, separation and decay energies against evaluated values (MeV)

use ::Nuclide::decay::*;
use ::Nuclide::{ChemElement, Isotope, Nuclide, Particle};

fn nuclide(name: &str) -> Nuclide {
    Nuclide::new(name).unwrap()
}

fn close(x: f64, expected: f64, error: f64) {
    assert!((x - expected).abs() < error, "{x} != {expected}");
}

#[test]
fn binding_energy() {
    close(nuclide("H-1").binding_energy(), 0.0, 1E-4);
    close(nuclide("H-2").binding_energy(), 2.2246, 1E-3);
    close(nuclide("H-3").binding_energy(), 8.4818, 1E-3);
    close(nuclide("He-4").binding_energy(), 28.296, 2E-3);
    close(nuclide("Fe-56").binding_energy(), 492.26, 2E-2);
    close(nuclide("U-238").binding_energy(), 1801.69, 0.1);
}

#[test]
fn masses_agree_with_the_mass_model() {
    // Catches mistyped entries in the mass table. The model is unsuited to light nuclides
    for x in Nuclide::list() {
        let (z, n) = x.proton_neutron();
        if z >= 8 && n >= 8 {
            close(x.binding_energy(), Nuclide::create(z, n).1, 10.0);
        }
    }
}

#[test]
fn separation_energy() {
    close(nuclide("H-2").neutron_separation(), 2.2246, 1E-3);
    close(nuclide("H-2").proton_separation(), 2.2246, 1E-3);
    close(nuclide("H-3").neutron_separation(), 6.2572, 1E-3);
    close(nuclide("He-4").neutron_separation(), 20.578, 2E-3);
    close(nuclide("He-4").proton_separation(), 19.814, 2E-3);
    close(nuclide("O-16").neutron_separation(), 15.664, 2E-3);
    close(nuclide("O-16").proton_separation(), 12.127, 2E-3);
}

#[test]
fn q_values() {
    close(nuclide("H-3").decay_q::<ElectronEmission<1>>(), 0.01859, 1E-4);
    close(nuclide("C-14").decay_q::<ElectronEmission<1>>(), 0.15648, 1E-4);
    close(nuclide("F-18").decay_q::<PositronEmission<1>>(), 0.6339, 1E-3);
    close(nuclide("F-18").decay_q::<ElectronCapture<1>>(), 1.6559, 1E-3);
    close(nuclide("U-238").decay_q::<AlphaEmission<1>>(), 4.270, 2E-3);
    close(nuclide("Li-5").decay_q::<ProtonEmission<1>>(), 1.965, 1E-2);
    close(nuclide("H-4").decay_q::<NeutronEmission<1>>(), 1.600, 1E-2);
    close(nuclide("Ra-223").decay_q::<ClusterDecay<61>>(), 31.83, 1E-2); // C-14
}

/// The daughter and particles must share exactly the released energy
fn check_conservation<T: DecayMode>() {
    let mut count = 0;
    for parent in Nuclide::list() {
        if parent.daughter_theoretical::<T>().is_none() {
            continue;
        }
        let q = parent.decay_q::<T>();
        if q.is_nan() {
            continue;
        }
        let mut x = parent;
        let (recoil, particles) = x.daughter_energetic::<T>();
        let total = recoil + particles.iter().map(energy).sum::<f64>();
        close(total, q, 1E-6);
        count += 1;
    }
    assert!(count > 0);
}

fn energy(particle: &Particle) -> f64 {
    use Pion::{AntiLepton, Baryon, Lepton};
    match particle {
        Particle::Baryon(Baryon::Proton(e) | Baryon::Neutron(e)) => *e,
        Particle::Lepton(Lepton::Electron(e) | Lepton::ElectronNeutrino(e)) => *e,
        Particle::AntiLepton(AntiLepton::Electron(e) | AntiLepton::ElectronNeutrino(e)) => *e,
        Particle::Alpha(e) | Particle::Deuteron(e) | Particle::Triton(e) => *e,
        Particle::Element(_, e) => *e,
        _ => panic!("unexpected particle"),
    }
}

#[test]
fn energy_is_conserved() {
    check_conservation::<ProtonEmission<2>>();
    check_conservation::<NeutronEmission<2>>();
    check_conservation::<NeutronDeuteron>();
    check_conservation::<NeutronTriton>();
    check_conservation::<AlphaEmission<1>>();
    check_conservation::<AlphaNeutron<2>>();
    check_conservation::<ElectronCapture<1>>();
    check_conservation::<ElectronEmission<1>>();
    check_conservation::<ElectronEmission<2>>();
    check_conservation::<ElectronNeutron<2>>();
    check_conservation::<ElectronProton<1>>();
    check_conservation::<ElectronAlpha>();
    check_conservation::<ElectronDeuteron>();
    check_conservation::<ElectronTriton>();
    check_conservation::<PositronEmission<1>>();
    check_conservation::<PositronProton<2>>();
    check_conservation::<PositronAlpha>();
    check_conservation::<ClusterDecay<61>>();
    check_conservation::<DoubleCluster<133, 135>>();
    check_conservation::<DoubleCluster<176, 178>>();
}

#[test]
fn mass_model_accuracy() {
    let (mut squares, mut count) = (0.0, 0);
    for x in Nuclide::list() {
        let (z, n) = x.proton_neutron();
        if z >= 8 && n >= 8 {
            squares += (x.binding_energy() - Nuclide::create(z, n).1).powi(2);
            count += 1;
        }
    }
    let rms = (squares / count as f64).sqrt();
    assert!(rms < 1.5, "{rms}");
}

#[test]
fn created_mass_is_atomic() {
    for name in ["O-16", "Fe-56", "Pb-208", "U-238"] {
        let x = nuclide(name);
        let (z, n) = x.proton_neutron();
        let (mass, energy) = Nuclide::create(z, n);
        // The masses must only differ by the error of the binding energy
        close((x.am() - mass) * 931.49410242, energy - x.binding_energy(), 1E-3);
    }
}
