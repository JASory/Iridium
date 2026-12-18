#![allow(non_snake_case)]

  mod baryon;
  mod lepton;
  mod quark;
  mod photon;
  mod meson;

 pub use crate::quark::Quark;
 pub use crate::quark::AntiQuark;
  
 pub use crate::baryon::Baryon;
 pub use crate::baryon::AntiBaryon;
  
 pub use crate::lepton::Lepton;
 pub use crate::lepton::AntiLepton;
 
 pub use crate::meson::Meson;
 pub use crate::meson::AntiMeson;

 

#[cfg(test)]
mod tests {
    use crate::*;

    fn close(x: f64, y: f64) {
        assert!((x - y).abs() < 1E-9 * y.abs().max(1.0), "{x} != {y}");
    }

    #[test]
    fn antiparticles_have_opposite_charge() {
        close(AntiBaryon::Proton(0.0).charge(), -Baryon::Proton(0.0).charge());
        close(AntiBaryon::Neutron(0.0).charge(), 0.0);
        close(AntiQuark::Up.charge(), -Quark::Up.charge());
        close(AntiQuark::Down.charge(), -Quark::Down.charge());
        close(AntiQuark::Charm.charge(), -Quark::Charm.charge());
        close(AntiQuark::Strange.charge(), -Quark::Strange.charge());
        close(AntiQuark::Top.charge(), -Quark::Top.charge());
        close(AntiQuark::Bottom.charge(), -Quark::Bottom.charge());
        // An antiproton consists of two up and one down antiquark
        close(2.0 * AntiQuark::Up.charge() + AntiQuark::Down.charge(), -1.0);
    }

    #[test]
    fn masses() {
        close(Meson::Kaon(0.0).rest_mass(), 493.677);
        close(Quark::Bottom.rest_mass(), 4180.0);
        assert!((Baryon::Proton(0.0).rest_mass_kg() / 1.67262E-27 - 1.0).abs() < 1E-4);
    }

    #[test]
    fn momentum_satisfies_the_energy_relation() {
        for energy in [0.0, 0.5, 10.0, 5000.0] {
            let proton = Baryon::Proton(energy);
            let mass = proton.rest_mass();
            close(proton.momentum().powi(2) + mass * mass, (energy + mass).powi(2));
            // Massless particles have a momentum equal to their energy
            close(Lepton::ElectronNeutrino(energy).momentum(), energy);
        }
    }
}
