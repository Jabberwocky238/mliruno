//! What omp's canonicalization patterns ask of a registry

use mlircontext::Contains;
use mlirformat::omp;

/// mlirformat's registry (properties by name) with the ops omp's patterns look at or make
pub(super) trait OmpRegistry<'a>: mlirformat::Registry<'a> + Contains<omp::AtomicUpdateOp<'a>> + Contains<omp::AtomicWriteOp<'a>> + Contains<omp::YieldOp<'a>> {}

impl<'a, O> OmpRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<omp::AtomicUpdateOp<'a>> + Contains<omp::AtomicWriteOp<'a>> + Contains<omp::YieldOp<'a>> {}
