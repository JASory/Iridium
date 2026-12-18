//! Tests for the selection and products of decays

use ::Nuclide::decay::*;
use ::Nuclide::{Isotope, Nuclide, Particle};

fn nuclide(name: &str) -> Nuclide {
    Nuclide::new(name).unwrap()
}

#[test]
fn rare_branches_share_the_lifetime() {
    // 1.38% of Ac-227 decays by alpha emission
    let parent = nuclide("Ac-227");
    let lifetime = parent.mean_lifetime::<TotalDecay>();
    let mut alphas = 0;
    for _ in 0..5000 {
        let mut x = parent;
        let (_, particles) = x.decay::<TotalDecay>(lifetime * 1.001);
        assert_ne!(x, parent);
        if matches!(particles[0], Particle::Alpha(_)) {
            alphas += 1;
        }

        let mut x = parent;
        x.decay::<TotalDecay>(lifetime * 0.999);
        assert_eq!(x, parent);
    }
    // Expected 69, with a standard deviation of 8
    assert!((10..150).contains(&alphas), "{alphas}");
}

#[test]
fn fission_conserves_nucleons() {
    let mut count = 0;
    for parent in Nuclide::list() {
        let (p, n) = parent.proton_neutron();
        for _ in 0..5 {
            let mut big = parent;
            let (recoil, particles) = big.daughter_energetic::<SpontaneousFission>();
            if particles.is_empty() {
                assert_eq!(big, parent);
                continue;
            }
            let energy = recoil + particles[0].energy();
            assert!(recoil > 0.0 && energy > recoil, "{parent}: {energy}");
            let small = match particles[..] {
                [Particle::Element(small, _)] => small,
                _ => panic!("expected one fragment"),
            };
            let (p1, n1) = big.proton_neutron();
            let (p2, n2) = small.proton_neutron();
            assert_eq!((p1 + p2, n1 + n2), (p, n), "{parent} -> {big} + {small}");
            count += 1;
        }
    }
    assert!(count > 10000);
}

#[test]
fn fission_daughter_is_a_lighter_nuclide() {
    let parent = nuclide("Cf-252");
    for _ in 0..1000 {
        let daughter = parent.daughter::<SpontaneousFission>().unwrap();
        assert!(daughter.isotope().1 >= 126 && daughter.isotope().1 < 252);
    }
}

#[test]
fn boron_17_emits_four_neutrons() {
    let parent = nuclide("B-17");
    assert_eq!(parent.daughter::<ElectronNeutron<4>>(), Some(nuclide("C-13")));
    assert_eq!(parent.daughter::<ClusterDecay<135>>(), None);
    assert!(parent.decay_string().contains("β− + 4n"));

    // 0.4% of decays
    let count = (0..20000)
        .filter(|_| {
            let mut x = parent;
            x.daughter_energetic::<TotalDecay>();
            assert_ne!(x, parent);
            x == nuclide("C-13")
        })
        .count();
    assert!(count > 0);
}

#[test]
fn double_cluster_is_recorded() {
    let neon = Nuclide::list()
        .into_iter()
        .filter(|x| x.decay_string().contains("Ne-24 + Ne-26"))
        .collect::<Vec<_>>();
    assert!(!neon.is_empty());
    for x in neon {
        assert!(x.daughter::<DoubleCluster<133, 135>>().is_some());
        assert!(x.daughter::<DoubleCluster<135, 133>>().is_some());
        assert!(x.branching_ratio::<DoubleCluster<133, 135>>() > 0.0);
    }
}

#[test]
fn recorded_fission_is_possible() {
    for parent in Nuclide::list() {
        if parent.decay_string().contains("SF") {
            let mut x = parent;
            let fissions = [
                x.daughter_energetic::<SpontaneousFission>(),
                { x = parent; x.daughter_energetic::<ElectronFission>() },
                { x = parent; x.daughter_energetic::<PositronFission>() },
            ];
            assert!(fissions.iter().any(|(_, p)| matches!(p.last(), Some(Particle::Element(..)))), "{parent}");
        }
    }
}

#[test]
fn decay_series_end() {
    for (parent, end) in [("U-235", "Pb-207"), ("Th-232", "Pb-208"), ("U-238", "Pb-206")] {
        let mut x = nuclide(parent);
        x.decay::<TotalDecay>(5E+20);
        assert_eq!(x, nuclide(end));
    }
}
