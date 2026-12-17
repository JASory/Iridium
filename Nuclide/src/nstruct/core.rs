use crate::nuclidedata::{index::{SYMBOL,SYMBOL_INDEX},lang::*, spinparity::SPIN_PARITY};
use crate::mmodel::mass_model;
use crate::constant::*;
use crate::decay::dhelper::theoretical_mass;
use crate::traits::{ChemElement,Isotope};





/// Efficient representation of nuclide
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Nuclide {
     idx: usize,
}

impl std::fmt::Display for Nuclide {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (z, n) = self.isotope();
        write!(f, "{}-{}", SYMBOL[z - 1], n)
    }
}

impl std::str::FromStr for Nuclide{

     type Err = &'static str;
     
  fn from_str(input: &str) -> Result<Self,Self::Err>{
      match Nuclide::new(input){
         Some(x) => Ok(x), 
         None => Err("Parsing error"),
      }
     } 
  
  }

impl Nuclide {

/// Initializes a new Nuclide from  a string representation.
/// Currently the input must be of the form {Symbol}-{Nucleon count}
/// ```
///         use ::Nuclide::Nuclide;
///          
///         let u235 = Nuclide::new("U-235").unwrap();
///         assert_eq!(u235.to_string(),"U-235");
/// ```
    pub fn new(input: &str) -> Option<Nuclide> {
        let [symbol, nucleons_str]: [&str; 2] = input.split('-')
            .collect::<Vec<&str>>()
            .try_into()
            .ok()?;

        let nucleons = nucleons_str.parse::<usize>().ok()?;

        let z_offset = SYMBOL.iter().position(|&element_str| element_str == symbol)?;
        let (start, a_min, a_max) = SYMBOL_INDEX[z_offset];
        (a_min..=a_max).contains(&nucleons)
            .then(|| Nuclide {idx: start + nucleons - a_min}) // lazy, overflows if out of range
    }
    
    /// In : proton, neutron
    /// Out: Nuclide  
    pub fn from_nucleons_unchecked(protons: usize, neutrons: usize) -> Self{
        let (start, a_min, _) = SYMBOL_INDEX[protons - 1];
        let a = protons + neutrons;
        Nuclide {idx: start + a - a_min}
    }

    /// In: proton, neutron 
    /// Returns None if the Nuclide doesn't exist
    pub fn from_nucleons(protons: usize, neutrons: usize) -> Option<Self> {
        if protons == 0 {
            return None;
        }

        let (start, a_min, a_max) = *SYMBOL_INDEX.get(protons - 1)?;
        // Decay modes pass wrapped (negative) neutron counts, which overflow here
        let a = protons.checked_add(neutrons)?;
        (a_min..=a_max).contains(&a)
            .then(|| Nuclide {idx: start + a - a_min}) // lazy, overflows if out of range
    }
    
    /// Construct a nuclide from the unique index. Avoid direct use as no checks are performed to ensure that it is valid
    pub fn assign(idx: usize) -> Self {
        Self { idx }
    }
    
   /// Transforms a nuclide from the unique index.
    pub fn change(&mut self, idx: usize) {
        self.idx = idx;
    }
    
    /// Returns the approximate atomic mass, in daltons, and binding energy, in MeV, of a nuclide, theorectical or real, using the DZ-10 mass model.
    /// The model is not suited to light nuclides, below roughly 8 protons or 8 neutrons
    pub fn create(z: usize, n: usize) -> (f64, f64) {
        (theoretical_mass(z, n), mass_model(z + n, z))
    }
    
    /// Returns the underlying unique value. Can be used in conjunction with "assign" and "change" to rapidly create or
    /// convert nuclides without decay
    pub fn nuclide_index(&self) -> usize {
        self.idx
    }

    /// Returns the atomic number and the nucleon count
    pub fn isotope(&self) -> (usize, usize) {
        let z = self.atomic_num() as usize;
        let (start, a_min, _) = SYMBOL_INDEX[z - 1];
        let a = self.idx - start + a_min;
        (z, a)
    }
    
    ///Returns the element name.     
    pub fn element_name(&self, lang: Lang) -> String {
        let idx = self.atomic_num().wrapping_sub(1) as usize;
        match lang{
          Lang::En => NAME_EN[idx].to_string(),
          Lang::Es => NAME_ES[idx].to_string(),
          Lang::Pl => NAME_PL[idx].to_string(),
          Lang::De => NAME_DE[idx].to_string(),
          Lang::Fr => NAME_FR[idx].to_string(),
          Lang::Ru => NAME_RU[idx].to_string(),
        }
    }

    ///Returns the proton and neutron count
    pub fn proton_neutron(&self) -> (usize, usize) {
        let (z, a) = self.isotope();
        (z, a - z)
    }

    /// Energy in MeV needed to separate into the daughter with z protons and n neutrons, and a free nucleon
    fn separation(&self, z: usize, n: usize) -> f64 {
        if z == 0 {
            // Free neutrons are not bound
            return self.binding_energy();
        }
        match Nuclide::from_nucleons(z, n) {
            Some(daughter) => self.binding_energy() - daughter.binding_energy(),
            None => {
                let (p, a) = self.isotope();
                mass_model(a, p) - mass_model(z + n, z)
            }
        }
    }

    /// Neutron separation energy in MeV. Approximated by the mass model if the daughter is not a known nuclide
    /// # NAN
    /// Returns NAN if the nuclide has no neutrons
    pub fn neutron_separation(&self) -> f64 {
        let (z, n) = self.proton_neutron();
        if n == 0 {
            return f64::NAN;
        }
        self.separation(z, n - 1)
    }
    
    /// Proton separation energy in MeV. Approximated by the mass model if the daughter is not a known nuclide
    /// # NAN
    /// Returns NAN for H-1, which is a single proton
    pub fn proton_separation(&self) -> f64 {
        let (z, n) = self.proton_neutron();
        if (z, n) == (1, 0) {
            return f64::NAN;
        }
        self.separation(z - 1, n)
    }
    
    /// returns a vector of all isotopes of the element
    pub fn isotope_list(&self) -> Vec<Self> {
        let proton = self.atomic_num() as usize;
        let start = SYMBOL_INDEX[proton - 1].0;
        let delta = SYMBOL_INDEX[proton - 1].2 - SYMBOL_INDEX[proton - 1].1;
        let mut n_vector = vec![];
        for i in 0..delta + 1 {
            n_vector.push(Nuclide::assign(start + i))
        }
        n_vector
    }

    /// Returns the nuclide (if it exists) that has swapped proton-neutron count
    pub fn mirror(&self) -> Option<Self> {
        let (z, n) = self.proton_neutron();
        Nuclide::from_nucleons(n, z)
    }
    /*
      isobar = permutations of z+1,n-1 and z-1,n+1

    Iterate through the symbollist


    z-(z-i) n+(z-i)

    check that n+(z-i) is valid for the point z-(z-i)
      */
    /// Produces an iterator of all nuclides sorted by atomic number, e.g all hydrogen isotopes, all helium isotopes, ...
    pub fn list() -> Vec<Self> {
        (0..NUCLIDE_COUNT)
            .map(Nuclide::assign)
            .collect::<Vec<Self>>()
    }
    
    /// Produces a list of all nuclides that share the same atomic number as the selected nuclide
    pub fn isobar_list(&self) -> Vec<Self> {
        let table = Nuclide::list();
        let mut isobars = vec![];
        let a = self.proton_neutron().0 + self.proton_neutron().1;
        for i in table{
            let (z, n) = i.proton_neutron();
            if (z + n) == a {
                isobars.push(i)
            }
        }
        isobars
    }

    /// Produces a list of nuclides that share the same number of neutrons
    pub fn isotone_list(&self) -> Vec<Self> {
        let n = self.proton_neutron().1;

        let mut n_vector = vec![];
        for (idx, el) in SYMBOL_INDEX.iter().enumerate() {
            let n_lo = el.1 - (idx + 1);
            let n_hi = el.2 - (idx + 1);
            if n >= n_lo && n <= n_hi {
                n_vector.push(Nuclide::from_nucleons_unchecked(idx + 1, n))
            }
        }
        n_vector
    }

    /// Returns the spin and parity in the form of a i8 pair, one of which is negatively signed for - parity.
    /// The second number is 2 for half-integer spins, e.g. (3, -2) is 3/2-, and 0 for integer spins, e.g. (-2, 0) is 2-.
    /// If several spins are possible this is the first listed by NUBASE2020, and (127, 127) if it is unknown
    pub fn spin_parity(&self) -> (i8, i8) {
        SPIN_PARITY[self.idx]
    }
    

    
}

