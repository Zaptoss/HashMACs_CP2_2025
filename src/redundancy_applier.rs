use sha2::{Digest, digest::Output};

pub struct RedundancyApplier(Vec<u8>);

impl RedundancyApplier {
    pub fn new(r: impl AsRef<[u8]>) -> Self {
        Self(r.as_ref().to_vec())
    }

    pub fn apply_redundancy(&self, data: impl AsRef<[u8]>) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.0.len() + data.as_ref().len());
        out.extend_from_slice(&self.0);
        out.extend_from_slice(data.as_ref());
        out
    }

    pub fn hash_with_redundancy<D: Digest>(&self, data: impl AsRef<[u8]>) -> Output<D> {
        let mut hasher = D::new();
        hasher.update(&self.0);
        hasher.update(data.as_ref());
        hasher.finalize()
    }
}
