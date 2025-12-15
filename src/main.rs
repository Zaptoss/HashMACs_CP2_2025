use clap::Parser;
use hashmacs_cp2_2025::hellman_table::HellmanTable;
use rand::rngs::StdRng;
use rand::{RngCore, SeedableRng, random};
use rayon::prelude::*;
use sha2::{Digest, Sha512};
use std::time::Instant;

/// Hellman attack
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Table size
    #[arg(short, default_value_t = 20)]
    k_pow: u32,

    /// Chain length
    #[arg(short, default_value_t = 10)]
    l_pow: u32,

    #[arg(long = "tvc", default_value_t = 10_000)]
    test_values_count: u64,

    /// PRNG seed to reproduce experiments
    #[arg(long)]
    seed: Option<u64>,

    /// Don't estimate attack success
    #[arg(long)]
    no_estimate: bool,

    /// Use modified Hellman attack with many tables
    #[arg(long)]
    many_tables: bool,
}

fn hellman_success_probability(n: f64, m: usize, t: usize) -> f64 {
    let t_f = t as f64;
    // Probability can't be negative, so
    // when prob < 0 - just skip (this value very small)
    let m_use = m.min(((n - 1.0) / t_f).floor() as usize);

    let mut sum = 0.0f64;

    for i in 1..=m_use {
        let i_f = i as f64;
        let x = (i_f * t_f) / n;
        let l = (t as f64 + 1.0) * (-x).ln_1p();
        let one_minus_pow = -l.exp_m1();
        let numer = one_minus_pow - x;

        sum += numer / (i_f * t_f);
    }

    sum
}

fn main() {
    let args = Args::parse();

    println!("k = 2^{}", args.k_pow);
    println!("l = 2^{}", args.l_pow);

    let seed = args.seed.unwrap_or_else(|| random());

    println!("Using seed: {}", seed);

    let mut r_rng = StdRng::seed_from_u64(seed);

    let k = 1u64.checked_shl(args.k_pow).unwrap_or(0);
    let l = 1u64.checked_shl(args.l_pow).unwrap_or(0);

    // Estimate success probability
    if !args.no_estimate {
        let success_prob = hellman_success_probability(2f64.powf(32.0), k as usize, l as usize);
        if args.many_tables {
            let success_prob = 1.0 - (1.0 - success_prob).powi(k as i32);
            println!("Success prob: {success_prob}");
        } else {
            println!("Success prob: {success_prob}");
        }
    } else {
        println!("Success prob: (disabled)");
    }

    let mut r = [0u8; (128 - 32) / 8];
    if args.many_tables {
        let start = Instant::now();
        let hellman_tables: Vec<HellmanTable<Sha512>> = (0..k)
            .map(|i| {
                r_rng.fill_bytes(&mut r);
                HellmanTable::new(r, k, l, seed ^ i ^ 11111)
            })
            .collect();
        let elapsed = start.elapsed();
        println!("Tables generated in: {:.3} s", elapsed.as_secs_f64());

        let start = Instant::now();
        let successes: usize = (0..args.test_values_count)
            .into_par_iter()
            .map(|i| {
                let mut rng = StdRng::seed_from_u64(seed ^ i ^ 22222);

                let mut msg = [0u8; 32];
                rng.fill_bytes(&mut msg);

                let digest = Sha512::digest(&msg);
                let mut h_target = [0u8; 4];
                h_target.copy_from_slice(&digest[digest.len() - 4..]);

                let mut found = false;
                for hellman_table in hellman_tables.iter() {
                    if hellman_table.find_preimage(l, h_target).is_some() {
                        found = true;
                        break;
                    }
                }

                found as usize
            })
            .sum();

        let elapsed = start.elapsed();
        println!("Successes: {}/{}", successes, args.test_values_count);
        println!("Total search time: {:.3} s", elapsed.as_secs_f64());
    } else {
        r_rng.fill_bytes(&mut r);

        let start = Instant::now();
        let hellman_table: HellmanTable<Sha512> = HellmanTable::new(r, k, l, seed ^ 11111);
        let elapsed = start.elapsed();
        println!("Table generated in: {:.3} s", elapsed.as_secs_f64());

        let start = Instant::now();
        let successes: usize = (0..args.test_values_count)
            .into_par_iter()
            .map(|i| {
                let mut rng = StdRng::seed_from_u64(seed ^ i ^ 22222);

                let mut msg = [0u8; 32];
                rng.fill_bytes(&mut msg);

                let digest = Sha512::digest(&msg);
                let mut h_target = [0u8; 4];
                h_target.copy_from_slice(&digest[digest.len() - 4..]);

                hellman_table.find_preimage(l, h_target).is_some() as usize
            })
            .sum();

        let elapsed = start.elapsed();
        println!("Successes: {}/{}", successes, args.test_values_count);
        println!("Total search time: {:.3} s", elapsed.as_secs_f64());
    }
}
