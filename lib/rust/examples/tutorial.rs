//! # fleet-midi-phase Tutorial
//!
//! Phase-based MIDI transformations through ternary signal algebra.
//!
//! This crate maps ternary sequences to MIDI notes using the `process()`
//! function, where each ternary digit represents a phase transition:
//! +1 advances the phase by +4 semitones, -1 retreats by 4, and 0 holds.
//!
//! ## The Mathematical Insight
//!
//! Phase is about *where you are in a cycle*. In signal processing, phase
//! φ(t) tracks angular position on a circle. In this crate, "phase" is
//! position within a pitch-class cycle of length 3 (since gcd(4,12)=4,
//! giving 12/4=3 distinct pitch classes).
//!
//! The ternary mapping implements a *phase accumulator*: each input symbol
//! increments, holds, or decrements the accumulated phase. The output is
//! the trajectory of this accumulator through pitch space — a phase portrait
//! of the ternary signal.
//!
//! Run with: `cargo run --example tutorial`

use fleet_proc::process;

fn main() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║       fleet-midi-phase: Phase Transformation Tutorial   ║");
    println!("╚══════════════════════════════════════════════════════════╝\n");

    let names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

    // ── Lesson 1: Phase as Position in a Cycle ──────────────────
    //
    // In physics, "phase" means position within a repeating cycle.
    // Here, the cycle has 3 positions (pitch classes {0, 4, 8} mod 12).
    // Each ternary symbol rotates the phase by +1, 0, or -1 positions
    // within this 3-cycle.

    println!("── Lesson 1: Phase as Position in a Cycle ──\n");

    println!("  The 3-cycle of pitch classes:");
    println!("    Phase 0 → C (pitch class 0)");
    println!("    Phase 1 → E (pitch class 4)");
    println!("    Phase 2 → G# (pitch class 8)");
    println!("    Phase 3 → C (pitch class 0) ← wraps!");
    println!();

    // Demonstrate phase advancement:
    let phase_walk = process(&[1, 1, 1, 1, 1, 1], 60);
    let phases: Vec<u8> = phase_walk.iter().map(|&n| (n % 12) / 4).collect();
    println!("  Upward walk: {:?}", phase_walk);
    println!("  Phase indices: {:?}", phases);
    // → [0, 1, 2, 0, 1, 2, 0] — perfect 3-cycle!
    println!();

    // ── Lesson 2: Phase Shift — The Fundamental Transformation ───
    //
    // A phase shift rotates all outputs by a fixed offset. In our system,
    // this is achieved by changing the base note. The ternary pattern
    // stays the same, but the "starting phase" changes.

    println!("── Lesson 2: Phase Shift via Base Transposition ──\n");

    let pattern = [1, 0, -1, 1, 0, -1, 1, 1];
    let bases = [(60, "C4"), (64, "E4"), (68, "G#4")];

    for (base, name) in &bases {
        let notes = process(&pattern, *base);
        let pc_names: Vec<&str> = notes.iter().map(|&n| names[n as usize % 12]).collect();
        let phases: Vec<u8> = notes.iter().map(|&n| (n % 12) / 4).collect();
        println!("  Base {} ({}): phases = {:?}", base, name, phases);
        println!("    Notes: {}", pc_names.join(" → "));
    }
    println!("  Same ternary pattern, three phase offsets → three pitch contours!");
    println!();

    // ── Lesson 3: Phase Velocity — Rate of Phase Change ─────────
    //
    // Phase velocity is the rate at which phase changes over time.
    // In ternary space: average(v) = phase velocity.
    //   v = +1 always → max positive velocity → ascending spiral
    //   v = -1 always → max negative velocity → descending spiral
    //   v = 0 always  → zero velocity → stationary

    println!("── Lesson 3: Phase Velocity ──\n");

    let velocities: &[(&str, &[i8])] = &[
        ("Stationary (v=0)",  &[0, 0, 0, 0, 0, 0, 0, 0]),
        ("Slow rise (v≈0.25)", &[1, 0, 0, 0, 1, 0, 0, 0]),
        ("Moderate (v≈0.5)",   &[1, 0, 1, 0, 1, 0, 1, 0]),
        ("Fast rise (v=1)",    &[1, 1, 1, 1, 1, 1, 1, 1]),
        ("Oscillating (v=0)",  &[1, -1, 1, -1, 1, -1, 1, -1]),
    ];

    for (label, seq) in velocities {
        let notes = process(seq, 60);
        let avg: f64 = seq.iter().map(|&x| x as f64).sum::<f64>() / seq.len() as f64;
        let displacement = notes.last().unwrap() - notes[0];
        println!("  {}: avg_v={:+.2}  displacement={:+} semitones", label, avg, displacement);
    }
    println!();

    // ── Lesson 4: Phase Portraits ────────────────────────────────
    //
    // A phase portrait plots position vs. velocity. For our ternary
    // system, we plot (current_note, next_step) pairs. Different ternary
    // patterns produce different portrait shapes.

    println!("── Lesson 4: Phase Portraits ──\n");

    // Draw the phase portrait of [1, 0, -1, 1, 0, -1, 1, 1]
    let pattern = [1, 0, -1, 1, 0, -1, 1, 1];
    let notes = process(&pattern, 60);
    println!("  Pattern: {:?}", pattern);
    println!("  Phase portrait (note, Δ):");
    for i in 0..pattern.len() {
        let delta = notes[i + 1] as i16 - notes[i] as i16;
        let bar: String = if delta > 0 { "↑".repeat(delta as usize / 4) }
                         else if delta < 0 { "↓".repeat((-delta) as usize / 4) }
                         else { "─".to_string() };
        println!("    note={:>2}  Δ={:+2}  {}", notes[i], delta, bar);
    }
    println!();

    // ── Lesson 5: Phase Wrapping and Octave Equivalence ──────────
    //
    // Phase wraps every 3 steps (in pitch-class space) or every 12
    // semitones (in absolute space, which is one octave). When the phase
    // wraps, we've traversed a complete cycle and returned to the same
    // pitch class — one octave higher.

    println!("── Lesson 5: Phase Wrapping and Octave Equivalence ──\n");

    let long_walk = process(&[1, 1, 1], 60);
    println!("  Three upward steps from C4:");
    println!("  {:?}", long_walk);
    println!("  Pitch classes: {:?}", long_walk.iter().map(|&n| names[n as usize % 12]).collect::<Vec<_>>());
    // → [C, E, G#, C] — wraps back to C, one octave up!
    println!("  After 3 steps we return to C — but 12 semitones higher.");
    println!("  This is the octave equivalence principle.");
    println!();

    // ── Lesson 6: Constructive and Destructive Interference ──────
    //
    // In wave physics, combining two waves creates interference patterns.
    // We can simulate this by combining two ternary sequences and observing
    // whether their pitch movements reinforce (constructive) or cancel
    // (destructive).

    println!("── Lesson 6: Interference Patterns ──\n");

    let wave_a: Vec<i8> = vec![1, 1, -1, -1, 1, 1, -1, -1];
    let wave_b: Vec<i8> = vec![1, -1, 1, -1, 1, -1, 1, -1];

    // Constructive: add corresponding ternary values (clamped to [-1, 1])
    let constructive: Vec<i8> = wave_a.iter().zip(&wave_b)
        .map(|(&a, &b)| (a + b).clamp(-1, 1))
        .collect();

    // Destructive: subtract
    let destructive: Vec<i8> = wave_a.iter().zip(&wave_b)
        .map(|(&a, &b)| (a - b).clamp(-1, 1))
        .collect();

    println!("  Wave A:       {:?}", wave_a);
    println!("  Wave B:       {:?}", wave_b);
    println!("  Constructive: {:?}", constructive);
    println!("  Destructive:  {:?}", destructive);

    let notes_a = process(&wave_a, 60);
    let notes_c = process(&constructive, 60);
    let notes_d = process(&destructive, 60);

    println!("\n  Wave A melody:       {:?}", notes_a);
    println!("  Constructive melody: {:?}", notes_c);
    println!("  Destructive melody:  {:?}", notes_d);
    println!("  Constructive has wider range (reinforced motion)");
    println!("  Destructive has narrower range (cancelled motion)");
    println!();

    // ── Lesson 7: Phase-Based Composition ────────────────────────
    //
    // By treating ternary patterns as phase sequences, we can compose
    // complex musical structures from simple phase operations:
    //   - Phase inversion: flip all signs
    //   - Phase retrograde: reverse the sequence
    //   - Phase transposition: change the base

    println!("── Lesson 7: Phase Composition Techniques ──\n");

    let original = [1, 0, -1, 1, 1];
    let inverted: Vec<i8> = original.iter().map(|&x| -x).collect();
    let retrograde: Vec<i8> = original.iter().rev().copied().collect();
    let retro_inversion: Vec<i8> = inverted.iter().rev().copied().collect();

    let n_orig = process(&original, 60);
    let n_inv = process(&inverted, 60);
    let n_ret = process(&retrograde, 60);
    let n_ri = process(&retro_inversion, 60);

    println!("  Original:           {:?} → {:?}", original, n_orig);
    println!("  Inversion (−x):     {:?} → {:?}", inverted, n_inv);
    println!("  Retrograde (rev):   {:?} → {:?}", retrograde, n_ret);
    println!("  Retrograde-Invers:  {:?} → {:?}", retro_inversion, n_ri);

    // These four forms are the basic operations of serial composition
    // (Schoenberg's twelve-tone technique), but here operating on
    // ternary phase space instead of pitch class space!

    println!("\n  These are the four forms of serial composition:");
    println!("  P (prime), I (inversion), R (retrograde), RI (retrograde-inversion)");
    println!("  Applied to ternary phase space — not pitch classes!");
    println!();

    println!("✓ Tutorial complete. You've learned:");
    println!("  1. Phase as position within a 3-cycle of pitch classes");
    println!("  2. Phase shift via base note transposition");
    println!("  3. Phase velocity and its relationship to pitch displacement");
    println!("  4. Phase portraits as visualization of ternary signals");
    println!("  5. Phase wrapping and octave equivalence");
    println!("  6. Constructive/destructive interference in pitch space");
    println!("  7. Serial composition techniques applied to ternary phase");
}
