use rand::{RngCore, SeedableRng, rngs::StdRng};
use rayon::prelude::*;
use sha2::Digest;
use std::{
    collections::{HashMap, HashSet},
    marker::PhantomData,
    sync::{Arc, Mutex},
};

use crate::redundancy_applier::RedundancyApplier;

pub type Startpoint = [u8; 4];
pub type Startpoints = Vec<Startpoint>;

pub type Endpoint = [u8; 4];

pub type Table = HashMap<Endpoint, Startpoints>;

pub struct HellmanTable<D> {
    pub table: Table,
    red_app: RedundancyApplier,
    _digest: PhantomData<D>,
}

impl<D: Digest> HellmanTable<D> {
    pub fn new(r: impl AsRef<[u8]>, k: u64, l: u64, seed: u64) -> Self {
        let red_app = RedundancyApplier::new(r);

        let table = Arc::new(Mutex::new(Table::default()));
        let startpoint_uniqueness = Arc::new(Mutex::new(HashSet::<[u8; 4]>::new()));

        (0..k).into_par_iter().for_each(|i| {
            // Each thread gets a deterministic RNG seeded from (seed ^ i)
            let mut rng = StdRng::seed_from_u64(seed ^ i);
            let table_ref = Arc::clone(&table);
            let spu_ref = Arc::clone(&startpoint_uniqueness);

            // Ensure that all startpoints are unique
            let mut x = [0u8; 4];
            let start_x = loop {
                rng.fill_bytes(&mut x);
                let mut guard = spu_ref.lock().unwrap();
                if !guard.contains(&x) {
                    guard.insert(x);
                    drop(guard);
                    break x;
                }
                drop(guard);
            };

            for _ in 0..l {
                let tmp = x;
                let digest_out = red_app.hash_with_redundancy::<D>(&tmp);
                let dref: &[u8] = digest_out.as_ref();
                x.copy_from_slice(&dref[dref.len() - 4..]);
            }

            let mut guard = table_ref.lock().unwrap();
            guard.entry(x).or_default().push(start_x);
        });

        let table = Arc::try_unwrap(table)
            .map(|m| m.into_inner().unwrap())
            .unwrap_or_else(|arc| arc.lock().unwrap().clone());

        Self {
            table,
            red_app,
            _digest: PhantomData::default(),
        }
    }

    pub fn find_preimage(&self, l: u64, target_hash: [u8; 4]) -> Option<Vec<u8>> {
        let mut y = target_hash;

        for j in 1..=l {
            if let Some(startpoints) = self.table.get(&y) {
                for &startpoint in startpoints.iter() {
                    let mut x = startpoint;
                    for _ in 0..(l - j) {
                        let digest_out = self.red_app.hash_with_redundancy::<D>(&x);
                        let dref: &[u8] = digest_out.as_ref();
                        x.copy_from_slice(&dref[dref.len() - 4..]);
                    }

                    let candidate = self.red_app.apply_redundancy(x);
                    let digest = D::digest(&candidate);

                    if digest[digest.len() - 4..] == target_hash {
                        return Some(candidate);
                    }
                }
            }

            let digest_out = self.red_app.hash_with_redundancy::<D>(&y);
            let dref: &[u8] = digest_out.as_ref();
            y.copy_from_slice(&dref[dref.len() - 4..]);
        }

        None
    }
}
