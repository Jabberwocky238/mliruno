use crate::{OpId, Rewriter};
use mlirformat::omp;

pub struct OmpCanon;


impl OmpCanon {
    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(OmpAtomicUpdate);
    }
}
