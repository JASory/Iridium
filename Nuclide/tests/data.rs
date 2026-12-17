//! Checks the data tables against NUBASE2020 and for values that can not be right

use ::Nuclide::decay::*;
use ::Nuclide::{ChemElement, Element, Isotope, Lang, Nuclide, Particle};

fn nuclide(name: &str) -> Nuclide {
    Nuclide::new(name).unwrap()
}

fn element(symbol: &str) -> Element {
    Element::iter().find(|e| e.symbol() == symbol).unwrap()
}

#[test]
fn half_lives() {
    const DAY: f64 = 86400.0;
    const YEAR: f64 = 365.2422 * DAY;
    for (name, expected) in [
        ("Se-82", 87.6E18 * YEAR),
        ("Cd-113", 8.04E15 * YEAR),
        ("Sm-148", 6.3E15 * YEAR),
        ("Tm-145", 3.17E-6),
        ("Os-184", 11.2E12 * YEAR),
        ("Os-186", 2.0E15 * YEAR),
        ("Pu-244", 81.3E6 * YEAR),
        ("U-238", 4.463E9 * YEAR),
        // These were shifted by one nuclide
        ("Fm-257", 100.5 * DAY),
        ("Md-258", 51.59 * DAY),
        ("No-259", 58.0 * 60.0),
        ("Lr-266", 22.0 * 3600.0),
        ("Db-268", 29.0 * 3600.0),
        ("Lv-293", 0.07),
        ("Og-294", 0.0007),
    ] {
        let half_life = nuclide(name).half_life::<TotalDecay>();
        assert!((half_life / expected - 1.0).abs() < 0.05, "{name}: {half_life} != {expected}");
    }
}

#[test]
fn branching_ratios() {
    fn check<T: DecayMode>(name: &str, expected: f64) {
        let ratio = nuclide(name).branching_ratio::<T>();
        assert!((ratio / expected - 1.0).abs() < 0.01, "{name}: {ratio} != {expected}");
    }
    check::<SpontaneousFission>("Th-232", 1.1E-11);
    check::<SpontaneousFission>("No-254", 0.0017);
    check::<ClusterDecay<61>>("Ra-223", 8.9E-10);
    check::<ClusterDecay<133>>("U-232", 8.9E-12);
    check::<ClusterDecay<178>>("Np-237", 4E-14);
    check::<DoubleCluster<133, 135>>("U-234", 9E-14);
    check::<DoubleCluster<176, 178>>("Pu-238", 6E-17);
    check::<ElectronEmission<1>>("In-114", 0.995);
    check::<ProtonEmission<1>>("I-109", 0.99986);
    check::<AlphaEmission<1>>("At-203", 0.31);
    check::<PositronAlpha>("B-8", 1.0);
}

#[test]
fn recorded_decays_release_energy() {
    // NUBASE2020 only lists these as possible, and their masses are estimates
    const UNCERTAIN: [&str; 2] = ["Ba-113", "Er-142"];

    fn check<T: DecayMode>() {
        for x in Nuclide::list() {
            if x.daughter::<T>().is_some() && !UNCERTAIN.contains(&x.to_string().as_str()) {
                assert!(x.decay_q::<T>() > 0.0, "{x}: {}", x.decay_q::<T>());
            }
        }
    }
    check::<AlphaEmission<1>>();
    check::<ProtonEmission<1>>();
    check::<ProtonEmission<2>>();
    check::<NeutronEmission<1>>();
    check::<NeutronEmission<2>>();
    check::<ElectronCapture<1>>();
    check::<ElectronCapture<2>>();
    check::<ElectronEmission<1>>();
    check::<ElectronEmission<2>>();
    check::<ElectronNeutron<1>>();
    check::<ElectronNeutron<2>>();
    check::<ElectronNeutron<3>>();
    check::<ElectronNeutron<4>>();
    check::<ElectronProton<1>>();
    check::<ElectronAlpha>();
    check::<PositronEmission<1>>();
    check::<PositronProton<1>>();
    check::<PositronProton<2>>();
    check::<PositronAlpha>();
    check::<ClusterDecay<61>>();
    check::<ClusterDecay<133>>();
    check::<ClusterDecay<176>>();
    check::<ClusterDecay<178>>();
    check::<DoubleCluster<133, 135>>();
    check::<DoubleCluster<176, 178>>();
}

#[test]
fn spins_match_the_nucleon_count() {
    for x in Nuclide::list() {
        let (spin, denominator) = x.spin_parity();
        if (spin, denominator) == (127, 127) {
            continue; // unknown
        }
        let expected = if x.isotope().1 % 2 == 1 { 2 } else { 0 };
        assert_eq!(denominator.abs(), expected, "{x}");
        assert!(spin.abs() < 40, "{x}");
    }
}

#[test]
fn electronegativities() {
    for (symbol, thermochemical, pauling) in [
        ("Fe", 2.32, 1.83),
        ("Co", 2.34, 1.88),
        ("Ni", 2.32, 1.91),
        ("Cu", 2.86, 1.90),
        ("Br", 3.45, 2.96),
        ("I", 3.20, 2.66),
        ("Cs", 1.97, 0.79),
        ("Os", 2.72, 2.20),
        ("Ir", 2.79, 2.20),
        ("Pt", 2.98, 2.28),
        ("Au", 2.81, 2.54),
        ("Pb", 2.62, 2.33),
        ("Ra", 2.15, 0.90),
        ("U", 2.45, 1.38),
    ] {
        assert_eq!(element(symbol).electronegativity(), thermochemical, "{symbol}");
        assert_eq!(element(symbol).pauling_en(), pauling, "{symbol}");
    }
}

#[test]
fn covalent_radii() {
    assert_eq!(element("Cu").covalent_radii(3), Some(1.20E-10));
    assert_eq!(element("Ga").covalent_radii(3), Some(1.21E-10));
    for e in Element::iter() {
        for bond in 1..4 {
            let radius = e.covalent_radii(bond).unwrap();
            assert!(radius == 0.0 || (3E-11..3E-10).contains(&radius), "{}", e.symbol());
        }
    }
}

#[test]
fn element_names() {
    for e in Element::iter() {
        for lang in [Lang::En, Lang::Es, Lang::Fr, Lang::Ru, Lang::Pl, Lang::De] {
            let name = e.name(lang);
            assert_eq!(name, name.trim());
            assert_eq!(name.parse::<Element>().unwrap().protons(), e.protons(), "{name}");
        }
    }
    for (name, symbol) in [
        ("Beryllium", "Be"),
        ("Fluorine", "F"),
        ("Tennessine", "Ts"),
        ("Wasserstoff", "H"),
        ("Plata", "Ag"),
        ("Oxígeno", "O"),
        ("Osm", "Os"),
        ("Technet", "Tc"),
    ] {
        assert_eq!(name.parse::<Element>().unwrap().symbol(), symbol, "{name}");
    }
}

#[test]
fn particle_identity() {
    assert_eq!(Particle::Element(nuclide("C-14"), 5.2).identity(), "5.2 MeV C-14");
}
