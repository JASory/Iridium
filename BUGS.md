# Known bugs

Found by reviewing the code and cross-checking the data tables at commit `96b8015`.
The descriptions of fixed bugs are of the code before the fix.
"From reading" marks bugs that were not reproduced by running the code.

## Calculations

| # | Status | Bug |
|---|---|---|
| 1 | Fixed | `mass_model` (`mmodel.rs`) returns the wrong one of its two candidate energies, as the final `de > 0` test is backwards. The RMS error against the stored masses is 7.8 MeV, and 1.3 MeV with the test flipped (nuclides with at least 8 protons and 8 neutrons). **Fix:** The test was flipped. Tests: `mass_model_accuracy`, `masses_agree_with_the_mass_model` |
| 2 | Fixed | `decay::<TotalDecay>` (`isotope.rs`) compares the time with the lifetime of the chosen branch instead of the nuclide, so rare branches are under-counted. 1.4% of Ac-227 nuclei never decay after five mean lifetimes. **Fix:** The total lifetime is used for every branch. Test: `rare_branches_share_the_lifetime` |
| 3 | Fixed | `SpontaneousFission` (`decay/internal.rs`) does not conserve nucleons. In about a third of runs the fragments do not add up to the parent. **Fix:** Fragments are chosen as pairs of known nuclides with all of the nucleons. Tests: `fission_conserves_nucleons`, `fission_daughter_is_a_lighter_nuclide` |
| 4 | Fixed | `Nuclide::create` (`nstruct/core.rs`) returns a mass without electrons, unlike `am()`. It is about 4 MeV too low for O-16. **Fix:** Electrons are included. Test: `created_mass_is_atomic` |

## Decay modes

| # | Status | Bug |
|---|---|---|
| 5 | Fixed | Mode codes 49 and 50 are swapped between `decay_index`, `decay_select` and `decay_string`, so the β− + 4n decay of B-17 is treated as Ne-26 emission. `ClusterDecay<135>` (Ne-26) returns 39, the code of Mg-28 + Mg-30. **Fix:** 49 is β− + 4n and 50 is Ne-26 everywhere. Tests: `mode_codes_are_consistent`, `boron_17_emits_four_neutrons` |
| 6 | Fixed | `DoubleCluster<133,135>` (Ne-24 + Ne-26) is never recognised as a recorded mode, and is labelled "Ne-20 + Ne-24". The magnesium pair uses Mg-27 instead of Mg-28, and has no mode code. **Fix:** The codes, label and isotopes were corrected, using `DoubleCluster<176,178>` for magnesium. Tests: `mode_codes_are_consistent`, `double_cluster_is_recorded` |
| 19 | Fixed | Fission fragments are chosen at random without regard to energy, so about 8% of splits of nuclides that fission have a negative Q-value. Found while fixing 3. **Fix:** Only splits that release energy are chosen, each being equally likely. This is not a realistic fragment distribution. Tests: `fission_conserves_nucleons`, `recorded_fission_is_possible` |

## Data

The references are NUBASE2020 and the papers cited in the README.

| # | Status | Bug |
|---|---|---|
| 7 | Fixed | `DECAY_CHAIN` has undefined mode codes: 75 (No-251), 108 (Np-237), 128 and 170 (U-232), 170 (U-234). C-11 has a probability without a mode. Pu-238 and Cm-242 use 29 (Ne-24 + Ne-26), which belongs to U-234. **Fix:** The modes are those of NUBASE2020. Tests: `decay_table_is_valid`, `branching_ratios` |
| 8 | Fixed | `HALF_LIFE` is shifted by one nuclide from Fm-241 into the superheavy elements, e.g. Md-259 has the value of Md-258. No-249 is 0. The shift ends at Lv-294. **Fix:** The extra value at Fm-241 was removed. Lv-294 is not in NUBASE2020 and has the value of Lv-293 as an estimate. No-248 has the upper limit of 2 μs. Test: `half_lives` |
| 9 | Fixed | The half-life of Pu-244 is 2.566E10 s (813 years) instead of about 81.3 million years. **Fix:** Corrected, as well as Se-82, Cd-113, Sm-148, Tm-145, Os-184 and Os-186, which were also wrong. Test: `half_lives` |
| 10 | Fixed | `THERMOCHEMICAL_ELECTRO_NEGATIVE` is shifted by two elements from cobalt on, and `PAULING_ELECTRO` by one from iridium on. **Fix:** The missing values of Co, Ni and Ir were added, and the repeated ones of Re and Th removed. Test: `electronegativities` |
| 11 | Fixed | The triple bond `COVALENT_RADII` of Cu and Ga are 10 times too small. **Fix:** Corrected. Test: `covalent_radii` |
| 12 | Fixed | Element names that are not recognised: "Wasserstoff" (listed as "Hydrogen"), "Fluorine" ("Flourine"), "Plata" ("Palta"), "Oxígeno" ("Oxigeno"), and Polish "Osm" and "Technet" (trailing spaces). "Berylium" and "Tennesine" are also misspelt. **Fix:** Corrected, as well as other misspelt Spanish, French and Polish names. Test: `element_names` |
| 13 | Fixed | Spins impossible for the mass number: Li-10, Li-12, B-20, N-10, V-64, As-86, Tc-106, Ir-196. K-37 is 43/2 and Au-198 is 42-. Where several spins are possible, 18 nuclides have the second one in place of the denominator. **Fix:** The first spin listed by NUBASE2020 is used. Te-145, Rg-273, Nh-279 and Mc-287 were 0+, impossible for an odd mass number, and are now unknown. Test: `spins_match_the_nucleon_count` |
| 14 | Fixed | Recorded decays with a negative Q-value, 18 in total. Some may be mass uncertainty, but Pr-141 and Ta-181 are stable and still list beta decays. **Fix:** The modes were corrected from NUBASE2020. Ba-113 and Er-142 (proton emission) remain, as NUBASE2020 lists them and their masses are estimates. Tests: `recorded_decays_release_energy`, `decay_table_is_valid` |
| 20 | Fixed | Branching ratios that differ from NUBASE2020 by more than a factor of 2, many of them by 100 from reading percentages as fractions, e.g. cluster decay of Ra-221 to Ra-224, or swapped, e.g. At-202, At-203 and I-109. Th-232 has 1.1% spontaneous fission instead of 1.1E-9%. Found while fixing 7. **Fix:** Corrected from NUBASE2020. Test: `branching_ratios` |

## Other

| # | Status | Bug |
|---|---|---|
| 15 | Fixed | `Particle::identity` omits the unit for elements, e.g. `5.2C-14`. **Fix:** The unit was added. Test: `particle_identity` |
| 16 | Fixed | `rand` (`rng.rs`) does not compile on 32-bit x86, and ignores a failed `rdrand`. **Fix:** `rdrand` is only used on x86_64, and is retried before falling back to xorshift. No test, as the failure can not be forced |
| 17 | Fixed | The README example expects U-235 to end at Pb-206 instead of Pb-207, and its import does not compile. **Fix:** Corrected, and the example was run. Test: `decay_series_end` |
| 18 | Fixed | `Pion` folder: antiprotons and antiquarks have the wrong charge sign, the kaon mass is that of the neutral pion, the bottom quark mass is 10 times too large, and `momentum` uses the kinetic energy as a velocity. Nuclide uses the crates.io version. **Fix:** Corrected in the folder, with tests in `Pion/lib.rs`. The published Pion 0.0.2 that Nuclide uses still has these bugs, until a new version is released |
