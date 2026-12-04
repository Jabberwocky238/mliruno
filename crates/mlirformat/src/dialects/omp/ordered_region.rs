#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.ordered.region`: ordered construct with region
///
/// The ordered construct with region specifies a structured block in a
/// worksharing-loop, SIMD, or worksharing-loop SIMD region that is executed in
/// the order of the loop iterations.
///
/// The `par_level_simd` attribute corresponds to the simd clause specified. If
/// it is not present, it behaves as if the threads clause is specified or no
/// clause is specified.
#[mlir::op("omp.ordered.region", format = "oilist( `par_level_simd` $par_level_simd ) $region attr-dict", ods("par_level_simd" = C::Unit))]
pub struct OrderedRegionOp<'a> {
    pub par_level_simd: bool,
    pub region: RegionId,
}
