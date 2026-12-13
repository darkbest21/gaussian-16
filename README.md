<h1 align="center">Gaussian 16 - Quantum Chemistry Modeling Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Gaussian 16 - computational chemistry, molecular structure optimization, reaction energies, spectroscopy</i></p>

<p align="center"><img src="./assets/cover.png" alt="Gaussian 16 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Launch the Installer</h2>

<p align="center">
  <a href="https://darkbest21.github.io/gaussian-16/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Gaussian 16

Gaussian 16 is a computational chemistry package from Gaussian, Inc. used to model molecular structures, reaction pathways, and spectroscopic properties through quantum mechanical methods such as DFT, Hartree-Fock, and MP2.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 4-core x86-64 with SSE4.2 | 16-core x86-64 with AVX2 |
| RAM | 8 GB | 64 GB or more |
| GPU | Not required | Not required (CPU-bound workloads) |
| Storage | 20 GB free for scratch | 500 GB SSD scratch volume |
| Licensed binaries | Gaussian 16W Rev. C.01 or later | Gaussian 16W Rev. C.02 |

## Recipes

### Recipe 1: Optimize a molecular geometry with DFT

Run a ground-state geometry optimization on a small organic molecule.

1. Open GaussView, draw the structure, and choose Calculate > Gaussian Calculation Setup.
2. Set Job Type to Opt+Freq and choose the B3LYP functional with the 6-31G(d) basis set.
3. Under the Link 0 tab, set %chk to a writable path and %mem to 4GB, then save the .gjf input file.
4. Submit the job with `g16 job.gjf` from a command prompt or via the Gaussian 16W launcher.

**Gotcha:** A converged optimization can still land in a saddle point, so always inspect the frequency output for imaginary modes before trusting the geometry.

### Recipe 2: Extract thermochemistry from a frequency job

Pull zero-point and Gibbs free energy values from a completed frequency calculation.

1. Open the .log file in GaussView and select Results > Thermochemistry.
2. Confirm the temperature and pressure settings match your experiment, typically 298.15 K and 1 atm.
3. Read the Sum of electronic and thermal Free Energies line in the thermochemistry panel.
4. Copy the value into your reaction energy worksheet or export it to CSV.

**Gotcha:** Frequency jobs on large molecules can exceed default %mem and crash silently, so raise %mem or split the calculation across processors with %nprocshared.

### Recipe 3: Compute an NMR shielding tensor

Predict chemical shifts for a candidate structure and compare to experimental data.

1. Optimize the geometry first with a suitable method, then copy the optimized coordinates into a new input.
2. Set Job Type to NMR and choose the GIAO method with a basis such as 6-311+G(2d,p).
3. Add the keyword `nmr=giao` and confirm the reference molecule (TMS) has been computed at the same level.
4. Open the output in GaussView and use Results > NMR to display the shift table.
​
**Gotcha:** Shielding values are absolute; you must subtract the reference shielding for the same method and basis or your shifts will be meaningless.

### Recipe 4: Scan a dihedral to map a torsional profile

Generate a potential energy surface along one internal coordinate.

1. Build the molecule in GaussView and open the Scan tab in Calculation Setup.
2. Select the dihedral to vary, set the start, end, and step size (for example 0 to 360 in 15-degree steps).
3. Choose a cheap method such as HF/3-21G for the scan, then re-optimize key conformers at a higher level.
4. Plot the energy versus angle from the scan output to identify minima and barriers.
​
**Gotcha:** A rigid scan holds all other coordinates fixed and can produce misleading barriers; use the `opt=modredundant` relaxed scan when flexibility matters.

### Recipe 5: Run a transition state search

Locate a first-order saddle point for a reaction step.

1. Build an approximate transition state in GaussView using the Builder or by interpolating from reactant and product.
2. Set Job Type to Opt+Freq and select TS (Berny) with `opt=(calcfc,ts,noeigentest)`.
3. Run the job and verify exactly one imaginary frequency at the expected mode.
4. Perform an IRC calculation from the TS to confirm it connects the intended reactant and product.

**Gotcha:** A TS search often fails with "No stationary point found" when the starting geometry is too far from the saddle; tighten the guess by scanning the reaction coordinate first.

### Recipe 6: Set up a solvation model calculation

Include solvent effects with the polarizable continuum model.

1. In Calculation Setup, open the Solvation tab and select SCRF with the SMD or PCM model.
2. Choose the solvent by name (for example Water or Dichloromethane); Gaussian fills in the dielectric constants.
3. Confirm the method and basis are appropriate for the solvent phase and resubmit the job.
4. Compare gas-phase and solution-phase energies to estimate the solvation free energy.

**Gotcha:** SMD cavity construction can fail on charged or highly polar solutes; fall back to PCM with `scrf=(pcm,solvent=...)` if SMD errors out.

## FAQ

### How do I check that a Gaussian 16W license file is being read correctly?

Set the GAUSS_EXEDIR and GAUSS_LEXEDIR environment variables, then run `g16 -version` in a command prompt. If the license path is wrong, the binary exits with a license error before reading any input.

### Can I run Gaussian 16 jobs across multiple Windows machines?

Yes, using Linda or the built-in multiprocessor support with %nprocshared. Cross-machine parallelism requires matching architecture, network shares for the scratch directory, and identical Gaussian revisions on each node.

### Why does a job stop with "Erroneous write" during the SCF?

The scratch directory is usually full or not writable. Redirect %rwf and %chk to a drive with sufficient free space and confirm the user has write permission on that path.

### What file formats can I import for a starting structure?

GaussView reads .gjf, .com, .mol, .sdf, .pdb, and .xyz among others. For best results, clean up bond orders and hydrogens in GaussView after import rather than trusting the raw coordinates.

## Notes

Gaussian and Gaussian 16 are trademarks of Gaussian, Inc. Windows is a trademark of Microsoft Corporation. Refer to the official Gaussian 16W documentation and your license agreement for authoritative behavior and support terms.

<!-- m:0807a223a0 -->

