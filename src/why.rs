//! "Why It Matters" real-world quantum networking context for all 21 campaign labs
//! (Lab 0 Orientation + Levels 1-20).

#[derive(Debug, Clone, Copy)]
pub struct LabWhy {
    pub headline: &'static str,
    pub real_world_role: &'static str,
    pub tech_spotlight: &'static str,
    pub broader_impact: &'static str,
    pub key_takeaways: &'static [&'static str],
}

pub fn lab_why(idx: usize) -> &'static LabWhy {
    &LAB_WHY[idx.min(LAB_WHY.len() - 1)]
}

pub const LAB_WHY: [LabWhy; 21] = [
    // Lab 0: Optical Bench Orientation & Terminology
    LabWhy {
        headline: "Bridging stationary quantum processors and flying telecom photons is the core engineering challenge of the Quantum Internet.",
        real_world_role: "Quantum computers store information in delicate matter qubits (trapped ions, neutral atoms, superconducting circuits, or solid-state spins), while networks must carry quantum states across kilometers of optical fiber. Unlike classical bits, single photons cannot be amplified with repeaters without destroying their quantum state (No-Cloning Theorem), so every optical stage must preserve wavelength, fidelity, and signal-to-noise ratio.",
        tech_spotlight: "This orientation introduces the four pillars of almost every deployed photonic link: a matter-qubit emitter (780nm trapped ion), a Quantum Frequency Converter (PPLN QFC) to translate into the 1550nm telecom C-band, a narrowband Volume Bragg Grating (VBG) to strip stray pump photons, and a 1.5 K Superconducting Nanowire Single-Photon Detector (SNSPD) capable of counting individual infrared photons with >90% efficiency.",
        broader_impact: "Understanding these four metrics -- wavelength, fidelity, Raman noise, and picosecond timing -- lets engineers read real quantum testbed telemetry from metropolitan networks in Delft, Chicago, Boston, and Hefei.",
        key_takeaways: &[
            "Matter qubits excel at computing and storage; 1550nm photons excel at long-distance travel.",
            "Single-photon detectors are so sensitive that even tiny classical pump leakage must be filtered out.",
            "Every future protocol -- QKD, entanglement swapping, and teleportation -- rests on this physical layer.",
        ],
    },
    // Level 1: The Wavelength Barrier
    LabWhy {
        headline: "Quantum Frequency Conversion unlocks millions of kilometers of existing telecom fiber for quantum processors.",
        real_world_role: "The world's best atomic and ion qubits naturally emit visible or near-infrared photons (780nm for Rubidium, 493nm for Barium, 637nm for Diamond NV). In standard silica SMF-28 telecom fiber, 780nm light loses ~3-4 dB per kilometer (half the photons vanish every ~750 meters), whereas 1550nm C-band light loses only ~0.2 dB/km -- over 15x lower attenuation.",
        tech_spotlight: "Periodically Poled Lithium Niobate (PPLN) waveguides perform Difference Frequency Generation (DFG) using a strong classical pump laser to shift a single photon's color from 780nm to 1550nm while preserving its polarization and phase superposition. Because the bright pump laser triggers spontaneous Raman scattering inside the waveguide, an ultra-narrowband VBG filter is mandatory downstream.",
        broader_impact: "Without low-noise QFC, quantum networks would be trapped inside single buildings. QFC has enabled trapped-ion and neutral-atom entanglement links spanning 33-50+ km of deployed metropolitan fiber in Munich, Innsbruck, and Delft.",
        key_takeaways: &[
            "1550nm C-band is the universal transport layer for terrestrial quantum networking.",
            "QFC translates wavelength without measuring -- and thus without collapsing -- the qubit state.",
            "Pump-induced Raman noise is an unavoidable trade-off that requires narrowband spectral filtering.",
        ],
    },
    // Level 2: Cryostat Obstacles
    LabWhy {
        headline: "Low-loss free-space optical routing is essential inside crowded cryogenic and vacuum quantum laboratories.",
        real_world_role: "Before a quantum photon ever enters a buried fiber trunk, it must navigate tightly packed optical breadboards filled with ultra-high-vacuum chambers, magnetic traps, laser-cooling optics, and 1.5 K-4 K cryostat radiation shields. Every extra fiber splice or glass interface introduces insertion loss that directly lowers entanglement generation rates.",
        tech_spotlight: "High-reflectivity (>99.99%) multi-layer dielectric mirrors steer single photons around opaque hardware with virtually zero absorption or decoherence. Crucially, however, every detour adds physical path length -- a factor that becomes critical once multi-photon timing synchronization enters the picture.",
        broader_impact: "Modern photonic quantum testbeds pair precision free-space alignment benches with photonic integrated circuits (PICs) to shrink room-sized optical tables into rack-mountable telecom modules.",
        key_takeaways: &[
            "Loss before the fiber matters just as much as loss inside the fiber.",
            "Dielectric mirrors preserve quantum coherence far better than lossy metallic mirrors.",
            "Geometric routing directly determines optical flight time (picoseconds of path length).",
        ],
    },
    // Level 3: Long-Haul Attenuation
    LabWhy {
        headline: "Quantum Memories replace classical optical amplifiers, which are forbidden by the No-Cloning Theorem.",
        real_world_role: "Classical fiber networks cross oceans by placing Erbium-Doped Fiber Amplifiers (EDFAs) every ~80 km to clone and boost weak light pulses. Quantum mechanics forbids copying an unknown quantum state (No-Cloning Theorem), so exponential fiber loss limits direct point-to-point fiber links to roughly 100-400 km.",
        tech_spotlight: "A Quantum Memory absorbs a flying photon into a long-lived atomic, ion, or solid-state spin state (such as a Diamond NV center or rare-earth doped crystal). By holding quantum states at intermediate nodes until neighboring links succeed, memories allow long distances to be broken into shorter, high-fidelity segments -- the foundation of quantum repeaters.",
        broader_impact: "Developing memories with millisecond-to-second coherence times, high storage efficiency, and telecom compatibility is one of the highest-priority research frontiers in quantum networking worldwide.",
        key_takeaways: &[
            "Classical amplifiers destroy quantum states; quantum memories buffer them without measurement.",
            "Breaking a long fiber into shorter buffered hops defeats exponential signal loss.",
            "Memory coherence time sets the maximum geographic spacing between quantum network nodes.",
        ],
    },
    // Level 4: Entanglement Swapping (HOM)
    LabWhy {
        headline: "Entanglement Swapping lets two quantum nodes become entangled even though their qubits never met.",
        real_world_role: "In a continental Quantum Internet, Alice in New York and Bob in Chicago cannot easily send a single fragile photon across 1,200 km of fiber. Instead, Alice entangles with a midpoint station, Bob entangles with the same midpoint, and a Bell-State Measurement (BSM) stitches those two links into direct end-to-end entanglement between Alice and Bob.",
        tech_spotlight: "A linear-optics BSM relies on Hong-Ou-Mandel (HOM) two-photon interference on a 50:50 beam splitter. When two completely indistinguishable photons arrive at the exact same instant (within their picosecond coherence window), quantum amplitudes destructively cancel so both photons exit the same port together. Optical Delay Lines match asymmetric fiber paths down to picoseconds so the HOM dip reaches maximum visibility.",
        broader_impact: "Entanglement swapping is the core routing primitive of quantum repeaters and quantum switches, demonstrated in landmark multi-node networks by QuTech (Delft), USTC, and Argonne/Fermilab.",
        key_takeaways: &[
            "HOM interference requires photons to be indistinguishable in wavelength, polarization, and arrival time.",
            "Picosecond synchronization (delay lines and White Rabbit / optical timing distribution) is essential.",
            "Swapping creates end-to-end entanglement across nodes that never exchanged a direct photon.",
        ],
    },
    // Level 5: The Repeater Node
    LabWhy {
        headline: "Combining Quantum Memories with Bell-State Measurements turns isolated links into scalable quantum repeaters.",
        real_world_role: "Entanglement generation across real fibers is probabilistic -- most attempts lose a photon in transit. Without a memory buffer, both arms of a multi-hop link would have to succeed on the exact same clock cycle, causing success probability to plummet exponentially with distance.",
        tech_spotlight: "A true quantum repeater node pairs long-haul fidelity recovery (Quantum Memory) with precision arrival synchronization (Optical Delay Line + BSM). One arm holds its verified state while waiting for the asymmetric partner link to align, transforming exponential failure rates into polynomial scaling.",
        broader_impact: "Repeater architectures (first proposed by Briegel, Dur, Cirac, and Zoller in 1998) are the primary blueprint for bridging intercity and eventually intercontinental distances over fiber.",
        key_takeaways: &[
            "Attenuation management and picosecond timing must be co-engineered at every repeater station.",
            "Buffering one link while syncing another is what makes multi-hop scaling mathematically viable.",
            "This lab captures the core hardware architecture of a Generation-1 Quantum Repeater.",
        ],
    },
    // Level 6: Cross-Axis Multiplexing
    LabWhy {
        headline: "Hardware multiplexing makes large-scale quantum networks economically and physically practical.",
        real_world_role: "Cryogenic optical filters, narrowband cavities, and SNSPD channels are expensive, power-hungry, and compete for limited space inside dilution refrigerators and telecom central offices. Scaling from 2-node lab demos to 100-node metro networks requires sharing precision optics across multiple quantum channels.",
        tech_spotlight: "Because single photons do not interact directly with one another in linear optical media, two orthogonal free-space beams can pass through the same narrowband Volume Bragg Grating without cross-talk. In real telecom systems, engineers generalize this principle using time-division, spatial-mode, and frequency-multiplexed quantum channels.",
        broader_impact: "Multiplexing is widely considered the key to boosting real-world entanglement rates from a few Hz (bits per second) to the kHz-MHz rates needed for distributed quantum computing.",
        key_takeaways: &[
            "Linear photons pass through each other without colliding, enabling shared optical filtering.",
            "Resource sharing lowers cost, cryostat heat load, and rack footprint in network nodes.",
            "Multiplexing across space, time, and frequency is critical for high-rate quantum networking.",
        ],
    },
    // Level 7: Classical Coexistence (WDM)
    LabWhy {
        headline: "Coexistence on 'lit' internet fibers lets quantum networks deploy today without digging new trenches.",
        real_world_role: "Leasing dedicated 'dark fiber' (fibers carrying zero classical traffic) costs tens of thousands of dollars per year per link and is scarce in dense metro corridors. For quantum networking to achieve global adoption, faint single-photon quantum channels must share live 'lit' fibers alongside gigabit/terabit classical internet data.",
        tech_spotlight: "Bright classical lasers (millions of photons per pulse) scatter off silica glass vibrations via Spontaneous Raman Scattering (SpRS), flooding neighboring wavelengths with broadband background photons. Placing narrowband VBG filters AFTER the lit fiber span -- right before the SNSPD -- rejects this accumulated in-fiber Raman floor so single quantum photons remain detectable.",
        broader_impact: "Field trials by Northwestern University, Toshiba, BT, and Deutsche Telekom have demonstrated quantum teleportation and QKD running concurrently with 100+ Gbps classical internet traffic on live commercial fibers.",
        key_takeaways: &[
            "Coexistence avoids the massive civil-engineering cost of dedicated dark fiber.",
            "Filtering must happen AFTER the lit fiber because Raman noise is generated all along the glass.",
            "Spectral + temporal filtering lets single-photon quantum signals survive next to bright data lasers.",
        ],
    },
    // Level 8: Polarization Drift (PMD)
    LabWhy {
        headline: "Active polarization stabilization keeps buried outdoor fiber networks coherent through weather and vibration.",
        real_world_role: "Real fiber cables run under busy highways, across bridges, and through seasonal temperature swings. Tiny mechanical stresses make silica slightly birefringent (Polarization Mode Dispersion, PMD), randomly rotating a photon's polarization state over seconds to minutes.",
        tech_spotlight: "If one photon arrives in '+' polarization and its partner arrives in 'x', they become distinguishable -- destroying Hong-Ou-Mandel interference at a BSM and scrambling QKD bit alignment. Half-Wave Plates (HWPs) and motorized fiber polarization controllers continuously track reference pilots and rotate the frame back without optical loss.",
        broader_impact: "Every real metropolitan fiber testbed (including Chicago's IEQNET and the UK Quantum Network) runs closed-loop automated polarization compensation daemons 24/7 to maintain entanglement visibility.",
        key_takeaways: &[
            "Buried telecom fiber constantly drifts in polarization due to heat, wind, and traffic vibrations.",
            "Even slight polarization mismatch degrades HOM visibility and raises QKD error rates.",
            "Lossless birefringent retarders (HWPs / waveplates) restore full indistinguishability.",
        ],
    },
    // Level 9: Entanglement Distillation
    LabWhy {
        headline: "Entanglement Distillation breaks through raw channel noise limits to reach fault-tolerant QPU fidelity.",
        real_world_role: "Distributed quantum computing links multiple Quantum Processing Units (QPUs) into one larger virtual quantum computer. Running fault-tolerant error-corrected gates across chips demands link fidelities >= 90-99%, which raw long-distance fibers cannot deliver directly after attenuation and gate imperfections.",
        tech_spotlight: "Entanglement Distillation (also called Purification, proposed by Bennett et al. in 1996) consumes two or more lower-fidelity entangled pairs, applies local CNOT/parity operations, and sacrifices one pair to verify and boost the remaining pair's fidelity (here jumping from ~80% to 95%).",
        broader_impact: "Distillation has been demonstrated experimentally in NV-diamond nodes (Delft) and trapped ions (Oxford/Innsbruck), and is a mandatory layer for modular, networked fault-tolerant quantum supercomputers.",
        key_takeaways: &[
            "Raw physical channels rarely meet the >= 90% fidelity needed for distributed QPU gates.",
            "Distillation trades quantity (two noisy pairs) for quality (one high-fidelity pair).",
            "High-fidelity purification bridges noisy networking hardware with fault-tolerant computation.",
        ],
    },
    // Level 10: Hybrid Quantum Network
    LabWhy {
        headline: "Heterogeneous quantum transduction lets totally different quantum hardware platforms interoperate.",
        real_world_role: "Just as the classical internet connects ARM phones, x86 servers, and GPUs via shared IP protocols, the future Quantum Internet will link diverse quantum platforms: trapped ions for ultra-high-fidelity logic, diamond NV centers for compact room-temperature/cryo memories, and neutral atoms or superconducting chips for large-scale computation.",
        tech_spotlight: "Each physical qubit emits at its own atomic transition wavelength (780nm for Rubidium ions vs 637nm for Diamond NV centers). Converting 637nm to 1550nm requires a larger frequency shift and higher pump power, generating substantially more Raman noise (+70 vs +40) -- yet once both are cleanly transduced and filtered into identical 1550nm wavepackets, they can interfere seamlessly at a BSM!",
        broader_impact: "Hybrid transduction erases physical 'wavelength lock-in', allowing best-in-class sensors, memories, and processors from different labs and vendors to share entanglement over one unified telecom backbone.",
        key_takeaways: &[
            "No single qubit hardware wins at every job -- future networks will be hybrid.",
            "1550nm telecom photons act as the common 'lingua franca' across incompatible matter qubits.",
            "Larger wavelength shifts introduce heavier Raman noise budgets that require multi-stage filtering.",
        ],
    },
    // Level 11: Satellite Downlink (ATMOS)
    LabWhy {
        headline: "Satellite-to-ground free-space links overcome the ~400 km fiber barrier to enable a global Quantum Internet.",
        real_world_role: "Because fiber loss grows exponentially with distance, sending a single photon through 1,200 km of fiber succeeds less than once in a billion years. In space, vacuum has virtually zero absorption and only geometric diffraction loss -- photons only traverse ~10-20 km of dense atmosphere right above the ground station.",
        tech_spotlight: "Atmospheric turbulence (air pockets of varying temperature and refractive index) distorts incoming optical wavefronts, causing severe beam wander and coupling loss into ground receivers. Adaptive Optics (AO) measures wavefront distortions in real time and flexes a deformable mirror hundreds of times per second to restore near-diffraction-limited coupling.",
        broader_impact: "China's Micius satellite demonstrated 1,200 km entanglement distribution and intercontinental QKD between Beijing and Vienna; upcoming missions (QEYSSat, Eagle-1, SPOQC) are building commercial and scientific space-quantum backbones.",
        key_takeaways: &[
            "Vacuum space links beat fiber loss by many orders of magnitude beyond ~400-500 km.",
            "Atmospheric turbulence is concentrated in the final kilometers near Earth and is tamed by Adaptive Optics.",
            "Hybrid space-plus-metro-fiber architectures form the leading blueprint for a global Quantum Internet.",
        ],
    },
    // Level 12: BB84 QKD & AES-256
    LabWhy {
        headline: "BB84 QKD uses quantum physics rather than computational hardness to distribute unbreakable symmetric keys.",
        real_world_role: "Today's public-key encryption (RSA, ECC) relies on math problems that a large fault-tolerant quantum computer running Shor's algorithm could break -- creating a 'Harvest Now, Decrypt Later' threat for long-lived government, medical, and financial secrets. Quantum Key Distribution (QKD) establishes shared secret keys whose security is guaranteed by physics, then feeds them into fast symmetric ciphers like FIPS-197 AES-256.",
        tech_spotlight: "Invented by Charles Bennett and Gilles Brassard in 1984 (BB84), Alice encodes random bits onto single photons in randomly chosen rectilinear ('+') or diagonal ('x') bases. After Bob measures in random bases, they publicly sift matching rounds, verify the Quantum Bit Error Rate (QBER <= 11%), and apply SHA-256 privacy amplification to distill a provably secure 256-bit AES key.",
        broader_impact: "BB84 is the most mature commercial quantum networking technology today, already protecting banking backbones, power grids, and metropolitan government links across Europe (EuroQCI), Asia, and North America.",
        key_takeaways: &[
            "QKD does not replace AES-256 -- it continuously refreshes AES-256 with physics-secured keys.",
            "Security holds even against an adversary with unlimited future quantum computing power.",
            "Polarization alignment (HWP) directly controls QBER and determines whether a safe key can be extracted.",
        ],
    },
    // Level 13: Entangled QKD (E91)
    LabWhy {
        headline: "Entanglement-based QKD (E91) lets Alice and Bob certify link security with Bell's Theorem -- even if the source is untrusted.",
        real_world_role: "In prepare-and-measure BB84, Alice must trust her transmitter hardware. In Artur Ekert's 1991 protocol (E91 / BBM92), a central source -- even one operated by an untrusted third party or orbital satellite -- emits entangled EPR pairs to Alice and Bob, who independently verify quantum non-locality using the Bell-CHSH inequality.",
        tech_spotlight: "Classical hidden-variable correlations can never exceed CHSH S = 2.0, while ideal entangled photons reach S = 2*sqrt(2) ~= 2.828. Whenever Alice and Bob measure S > 2.0 alongside QBER <= 11%, quantum mechanics guarantees that the shared randomness did not exist beforehand and could not have been copied in transit.",
        broader_impact: "E91 bridges secure communications with quantum repeaters and orbital entanglement relays, and underpins Device-Independent QKD (DI-QKD) -- the gold standard of cryptographic self-testing.",
        key_takeaways: &[
            "Bell-CHSH violation (S > 2.0) is a live physical proof that entanglement is intact and uncloned.",
            "E91 naturally integrates with satellites and quantum repeaters where the source sits between users.",
            "Entanglement turns a foundational test of quantum mechanics into a practical security monitor.",
        ],
    },
    // Level 14: Eavesdropper & AES Link
    LabWhy {
        headline: "Quantum physics turns passive fiber tapping from an invisible threat into an immediately detectable alarm.",
        real_world_role: "On a classical optical fiber, a skilled attacker can gently bend the glass, siphon 1% of the light onto a tap, and read every packet silently without leaving a trace. In a quantum network, physical eavesdropping is fundamentally observable at the receiver.",
        tech_spotlight: "Because of the No-Cloning Theorem and measurement collapse, an eavesdropper (Eve) executing an intercept-resend attack must guess '+' or 'x' for each photon. Guessing wrong 50% of the time injects ~25% QBER (far above the 11% security ceiling) and collapses Bell CHSH S below 2.0, immediately aborting key generation so operators can isolate and reroute around the compromised trunk.",
        broader_impact: "Modern quantum-secured metro networks pair QKD intrusion detection with software-defined optical switching (SDN) to automatically fail over traffic onto clean physical fiber paths.",
        key_takeaways: &[
            "You cannot filter out an eavesdropper -- physics exposes the tap so you can abort and reroute.",
            "QBER > 11% or CHSH S <= 2.0 acts as an unforgeable physical tamper seal on the fiber.",
            "Physical path diversity + optical switching turns tamper detection into resilient uptime.",
        ],
    },
    // Level 15: Multi-Hop Repeater Chain
    LabWhy {
        headline: "Chained heralded repeaters are how regional quantum networks scale into true continental backbones.",
        real_world_role: "A single repeater station only doubles usable distance. Reaching hundreds or thousands of kilometers between cities requires chaining multiple independent hops: converting heterogeneous matter qubits, verifying Hop-1 entanglement via a heralded BSM, and launching a fresh telecom photon onto Hop-2.",
        tech_spotlight: "Heralding is the secret weapon of practical quantum networking: instead of blindly assuming a photon survived, the midpoint REPEATER only fires its Hop-2 classical feedforward signal when Hop-1 actually succeeded with valid fidelity, noise, timing, and polarization. Downstream nodes then clean Hop-2's lit-fiber noise and restore fidelity via Q-Memory to satisfy a >= 90% QPU target.",
        broader_impact: "Multi-hop heralded architectures are the exact engineering roadmap for connecting quantum data centers across national research networks like ESnet, SURF, and EuroQCI.",
        key_takeaways: &[
            "Heralded BSM events decouple upstream success from downstream transmission.",
            "Real multi-hop trunks must compose every impairment at once: hybrid sources, PMD, delay, lit fiber, and loss.",
            "Chaining heralded hops is the architectural core of scalable quantum internet routing.",
        ],
    },
    // Level 16: Satellite E91 QKD
    LabWhy {
        headline: "Hybrid Space-to-Fiber Entanglement Links unite global satellite reach with last-mile metropolitan fiber.",
        real_world_role: "Satellites cannot beam photons directly into every basement server room or hospital data center, and terrestrial fiber cannot easily cross oceans alone. The real global Quantum Internet will be a hybrid space-ground network: orbital EPR satellites link regional optical ground stations, which hand off quantum states into metro fiber rings.",
        tech_spotlight: "This finale integrates the full real-world defense-in-depth stack: Adaptive Optics on both orbital downlinks to beat atmospheric turbulence, QFC + VBG filtering into telecom C-band, physical rerouting around an Eve fiber tap, post-fiber filtering of lit metro Raman noise, and HWP polarization compensation -- all verified live by Bell CHSH S > 2.0 and FIPS-197 AES-256 encryption.",
        broader_impact: "Programs like the European Quantum Communication Infrastructure (EuroQCI + IRIS2/Eagle-1) and NASA/ESA optical ground station networks are actively building this exact space-to-metro hybrid topology.",
        key_takeaways: &[
            "Global quantum security requires combining orbital free-space links with metro fiber networks.",
            "Every layer -- AO, QFC, VBG, HWP, and tamper-evident E91 -- plays a non-negotiable role.",
            "End-to-end Bell certification secures the link across both atmospheric and underground segments.",
        ],
    },
    // Level 17: Chromatic Dispersion
    LabWhy {
        headline: "Chromatic Dispersion compensation preserves ultra-short single-photon wavepackets across metropolitan fibers.",
        real_world_role: "High-speed quantum networks use picosecond-wide single-photon pulses to achieve high clock rates and sharp timing resolution. In standard silica fiber (SMF-28 at 1550nm, D ~= 17 ps/(nm*km)), slightly bluer and redder spectral components inside a single photon's wavepacket travel at different group velocities, stretching the pulse in time until it misses narrow coincidence windows.",
        tech_spotlight: "Dispersion Compensating Fiber (DCF) or chirped Fiber Bragg Gratings introduce equal-and-opposite negative group-delay dispersion, snapping a smeared photon wavepacket back to its transform-limited width. Because dispersion is linear and accumulates along the fiber, DCF must be matched to -- and applied after -- the dispersive span.",
        broader_impact: "Non-local dispersion cancellation and precision DCF spools are essential in high-rate entanglement distribution and time-energy entangled QKD over 50-200 km metro loops.",
        key_takeaways: &[
            "Even a single photon has finite spectral bandwidth and stretches in dispersive glass.",
            "Temporal smearing ruins SNSPD timing jitter and kills Hong-Ou-Mandel interference visibility.",
            "DCF spools or chirped gratings reverse group-velocity spread without measuring the qubit.",
        ],
    },
    // Level 18: WDM Wavelength Routing
    LabWhy {
        headline: "Dichroic WDM routers pack many quantum channels onto one fiber without suffering 50% beam-splitter loss.",
        real_world_role: "If you merge two independent beams on a standard 50:50 beam splitter, half of every photon is immediately thrown away into the unused output port -- fatal for multi-photon quantum links. Wavelength-Division Multiplexing (WDM) combines distinct wavelengths onto a single optical axis with >98% efficiency.",
        tech_spotlight: "A thin-film dielectric Dichroic WDM Router acts like clear glass to 1550nm telecom photons while acting like a near-perfect mirror to visible 637nm/780nm photons. By staging frequency conversion asymmetrically (converting one arm before the WDM and the second arm after), both channels merge losslessly onto one shared fiber trunk.",
        broader_impact: "Dense WDM (DWDM) add-drop multiplexers let quantum network operators run dozens of parallel entanglement channels and classical timing/control signals simultaneously inside a single commercial fiber strand.",
        key_takeaways: &[
            "Standard beam splitters waste 50% of photons; dichroic WDM combiners merge colors nearly losslessly.",
            "Color-selective routing enables dense multi-user quantum trunks over existing metro fibers.",
            "WDM is the backbone of multi-channel quantum switches and classical-quantum coexistence.",
        ],
    },
    // Level 19: Dispersive Metro Link
    LabWhy {
        headline: "Real metro QPU interconnects must conquer dispersion, Raman noise, and attenuation together before purification.",
        real_world_role: "Connecting two quantum processors across a city (e.g., university campus to national lab) exposes flying qubits to every real-world telecom impairment simultaneously: attenuation, classical WDM Raman noise, and chromatic pulse broadening.",
        tech_spotlight: "Because Entanglement Distillation requires two crisp, undispersed, low-noise photons arriving within <= 15ps, every impairment must be cleaned in the proper physical order: convert to 1550nm before fiber, strip lit-fiber Raman noise and compensate chromatic dispersion after the fiber spans, sync arrival times with a Delay Line, and purify to >= 90% for the fault-tolerant QPU.",
        broader_impact: "Solving this full physical-layer stack is the prerequisite for 'distributed quantum computing' -- scaling beyond single-cryostat qubit limits by networking multiple modular QPUs over city fiber.",
        key_takeaways: &[
            "Component order is dictated by physics: convert upstream, filter & recompress downstream.",
            "Uncorrected dispersion on even one arm prevents high-fidelity distillation.",
            "Modular networked QPUs depend on combining telecom conditioning with purification.",
        ],
    },
    // Level 20: Quantum Teleportation
    LabWhy {
        headline: "Quantum Teleportation moves an unknown quantum state across barriers without the qubit ever traversing the gap.",
        real_world_role: "Proposed by Bennett, Brassard, Crepeau, Jozsa, Peres, and Wootters in 1993, Quantum Teleportation is the flagship protocol of the Quantum Internet. Rather than risking a precious, fragile computation qubit |Psi> inside a lossy or blocked channel, Alice and Bob first share an expendable entangled EPR pair, then teleport |Psi> directly onto Bob's distant qubit using only a local Bell measurement and two classical bits.",
        tech_spotlight: "When Alice interferes |Psi> with her half of the EPR pair at TELE-BSM within <= 15ps, her original copy of |Psi> is destroyed (obeying No-Cloning) and Bob's distant EPR photon instantaneously projects into |Psi> up to a known Pauli rotation. Once Alice's classical herald arrives (respecting the speed of light -- no faster-than-light signaling!), Bob compensates dispersion (DCF) and applies the Pauli correction (HWP) to recover |Psi> intact.",
        broader_impact: "Quantum teleportation has been demonstrated over 143 km free-space (Canary Islands), 1,400 km ground-to-satellite (Micius), and live classical internet fibers (Northwestern 2024). It is the core mechanism for blind quantum cloud computing, distributed quantum gates, and ultra-long-baseline quantum telescope arrays.",
        key_takeaways: &[
            "Teleportation transfers quantum information -- not matter -- using entanglement + classical bits.",
            "Classical feedforward preserves causality (no FTL) and tells Bob which Pauli correction to apply.",
            "Teleportation lets delicate compute qubits travel safely across networks built from noisy links.",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::build_levels;

    #[test]
    fn why_covers_all_levels_and_uses_safe_glyphs() {
        let levels = build_levels();
        assert_eq!(
            LAB_WHY.len(),
            levels.len(),
            "LAB_WHY must have a 1:1 entry for every campaign lab (Lab 0 + Levels 1-20)"
        );
        let disallowed = ['→', '←', '↔', '★', '☆', '✓', '✔', '✗', '✘', '▶'];
        for (idx, w) in LAB_WHY.iter().enumerate() {
            assert!(!w.headline.trim().is_empty(), "lab {idx} headline empty");
            assert!(!w.real_world_role.trim().is_empty(), "lab {idx} real_world_role empty");
            assert!(!w.tech_spotlight.trim().is_empty(), "lab {idx} tech_spotlight empty");
            assert!(!w.broader_impact.trim().is_empty(), "lab {idx} broader_impact empty");
            assert!(w.key_takeaways.len() >= 2, "lab {idx} needs at least 2 takeaways");
            for field in [w.headline, w.real_world_role, w.tech_spotlight, w.broader_impact]
                .into_iter()
                .chain(w.key_takeaways.iter().copied())
            {
                for ch in disallowed {
                    assert!(
                        !field.contains(ch),
                        "lab {idx} Why text contains unsupported glyph '{ch}': {field}"
                    );
                }
            }
        }
    }
}
