//! Regression tests for nucleon differences that drop below zero.
//! The values are asserted so that these also catch silent wrapping in release builds.

use ::Nuclide::decay::*;
use ::Nuclide::{Isotope, Nuclide, NuclideFraction};

fn nuclide(name: &str) -> Nuclide {
    Nuclide::new(name).unwrap()
}

/// Applies a decay mode to every nuclide, and checks that an impossible daughter
/// is reported as missing and leaves the nuclide untouched.
/// `dp` and `dn` are the changes in proton and neutron count.
fn check_daughter<T: DecayMode>(dp: isize, dn: isize) {
    for parent in Nuclide::list() {
        let (p, n) = parent.proton_neutron();
        let (p, n) = (p as isize + dp, n as isize + dn);

        let expected = if p < 1 || n < 0 {
            None
        } else {
            Nuclide::from_nucleons(p as usize, n as usize)
        };
        assert_eq!(parent.daughter_theoretical::<T>(), expected, "{parent}");

        let mut decayed = parent;
        let (energy, particles) = decayed.daughter_energetic::<T>();
        assert!(energy.is_finite(), "{parent}");
        if expected.is_none() {
            assert_eq!(decayed, parent);
            assert!(particles.is_empty(), "{parent}");
        }
    }
}

/// Additionally checks that there is no Q-value if the nucleon count would be negative
fn check_mode<T: DecayMode>(dp: isize, dn: isize) {
    check_daughter::<T>(dp, dn);
    for parent in Nuclide::list() {
        let (p, n) = parent.proton_neutron();
        let q = parent.decay_q::<T>();
        if p as isize + dp < 1 || n as isize + dn < 0 {
            assert!(q.is_nan(), "{parent}: {q}");
        }
    }
}

#[test]
fn nucleon_emission() {
    check_mode::<ProtonEmission<1>>(-1, 0);
    check_mode::<ProtonEmission<2>>(-2, 0);
    check_mode::<ProtonEmission<3>>(-3, 0);
    check_mode::<NeutronEmission<1>>(0, -1);
    check_mode::<NeutronEmission<2>>(0, -2);
    check_mode::<NeutronDeuteron>(-1, -3);
    check_mode::<NeutronTriton>(-1, -4);
}

#[test]
fn alpha_and_cluster_emission() {
    check_mode::<AlphaEmission<1>>(-2, -2);
    check_mode::<AlphaEmission<2>>(-4, -4);
    check_mode::<AlphaNeutron<1>>(-2, -3);
    check_mode::<AlphaNeutron<2>>(-2, -4);
    check_mode::<AlphaNeutron<3>>(-2, -5);
    check_mode::<ClusterDecay<59>>(-6, -6); // C-12
    check_mode::<ClusterDecay<225>>(-14, -20); // Si-34
    check_mode::<DoubleCluster<133, 135>>(-20, -30); // Ne-24 + Ne-26
}

#[test]
fn electron_modes() {
    check_mode::<ElectronCapture<1>>(-1, 1);
    check_mode::<ElectronCapture<2>>(-2, 2);
    check_mode::<ElectronEmission<1>>(1, -1);
    check_mode::<ElectronEmission<2>>(2, -2);
    check_mode::<ElectronNeutron<1>>(1, -2);
    check_mode::<ElectronNeutron<4>>(1, -5);
    check_mode::<ElectronProton<0>>(1, -1);
    check_mode::<ElectronProton<1>>(0, -1);
    check_mode::<ElectronProton<2>>(-1, -1);
    check_mode::<ElectronProton<3>>(-2, -1);
    check_mode::<ElectronAlpha>(-1, -3);
    check_mode::<ElectronDeuteron>(0, -2);
    check_mode::<ElectronTriton>(0, -3);
}

#[test]
fn positron_modes() {
    check_mode::<PositronEmission<1>>(-1, 1);
    check_mode::<PositronEmission<2>>(-2, 2);
    check_mode::<PositronProton<1>>(-2, 1);
    check_mode::<PositronProton<2>>(-3, 1);
    check_mode::<PositronProton<3>>(-4, 1);
    check_mode::<PositronAlpha>(-3, -1);
}

#[test]
fn q_value_uses_the_daughter() {
    // Q = parent - daughter - emitted particles, in MeV, using masses without atomic electrons
    const DALTON: f64 = 931.49410242;
    const ELECTRON: f64 = 5.48579909070E-4;
    const PROTON: f64 = 1.007276466621;
    const ALPHA: f64 = 4.001506179127;
    use ::Nuclide::ChemElement;

    let nuclear = |name: &str| nuclide(name).am() - nuclide(name).atomic_num() as f64 * ELECTRON;
    let q = |parent: &str, daughter: &str, emitted: f64| {
        (nuclear(parent) - nuclear(daughter) - emitted) * DALTON
    };
    let close = |x: f64, y: f64| assert!((x - y).abs() < 1E-3, "{x} != {y}");

    // A single neutron does not prevent positron emission
    close(nuclide("He-3").decay_q::<PositronEmission<1>>(), q("He-3", "H-3", ELECTRON));
    close(nuclide("Ar-33").decay_q::<PositronProton<1>>(), q("Ar-33", "S-32", ELECTRON + PROTON));
    close(nuclide("Li-11").decay_q::<ElectronProton<2>>(), q("Li-11", "He-9", ELECTRON + 2.0 * PROTON));
    close(nuclide("Bi-212").decay_q::<ElectronAlpha>(), q("Bi-212", "Pb-208", ELECTRON + ALPHA));
    close(nuclide("Na-20").decay_q::<PositronAlpha>(), q("Na-20", "O-16", ELECTRON + ALPHA));
}

#[test]
fn fission_of_light_nuclides() {
    fn check<T: DecayMode>(name: &str) {
        let parent = nuclide(name);
        assert_eq!(parent.daughter_theoretical::<T>(), None, "{name}");
        let mut x = parent;
        let (energy, _) = x.daughter_energetic::<T>();
        assert!(energy.is_finite(), "{name}");
    }

    for name in ["H-1", "H-2", "H-3", "H-7", "He-2", "Li-3"] {
        check::<SpontaneousFission>(name);
    }
    for name in ["H-1", "H-2", "He-2", "Li-3"] {
        check::<ElectronFission>(name);
    }
    for name in ["H-1", "H-2", "H-7", "He-4", "He-7"] {
        check::<PositronFission>(name);
    }

    // Fission still works on heavy nuclides
    let mut cf = nuclide("Cf-252");
    assert_eq!(cf.daughter_energetic::<SpontaneousFission>().1.len(), 1);
    assert_ne!(cf, nuclide("Cf-252"));
}

#[test]
fn separation_energies() {
    for x in Nuclide::list() {
        let (z, n) = x.proton_neutron();
        assert_eq!(x.neutron_separation().is_nan(), n == 0, "{x}");
        // Only H-1 has nothing left after removing a proton
        assert_eq!(x.proton_separation().is_nan(), (z, n) == (1, 0), "{x}");
    }
}

#[test]
fn create_without_protons() {
    let (mass, energy) = Nuclide::create(0, 4);
    assert!(mass.is_finite() && energy.is_finite());
}

#[test]
fn from_nucleons_out_of_range() {
    assert_eq!(Nuclide::from_nucleons(1, usize::MAX), None);
    assert_eq!(Nuclide::from_nucleons(usize::MAX, 1), None);
    assert_eq!(Nuclide::from_nucleons(0, 1), None);
}

#[test]
fn parse_out_of_range() {
    assert_eq!(Nuclide::new("H-0"), None);
    assert_eq!(Nuclide::new("H-8"), None);
    assert_eq!(Nuclide::new(&format!("He-{}", usize::MAX)), None);
}

#[test]
fn fraction_with_fewer_nucleons_than_protons() {
    assert!(NuclideFraction::from_nucleon_fractions(6, &[(5, 1.0)]).is_none());
    assert!(NuclideFraction::from_nucleon_fractions(6, &[(12, 0.99), (0, 0.01)]).is_none());
    assert!(NuclideFraction::from_nucleon_fractions(6, &[(12, 0.99), (13, 0.01)]).is_some());
}
