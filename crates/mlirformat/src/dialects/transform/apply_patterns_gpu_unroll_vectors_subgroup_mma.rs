#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Unrolls contractions to the target `m`, `n`, and `k` native vector size,
/// along with other vector operations based on expected usage. `transfer_read`
/// ops unroll based on the extract slice shape introduced by unrolling the
/// contractions, while elementwise and `transfer_write` ops unroll to the shape of
/// the C matrix (`m x n`).
///
/// This operation applies to pure vector operations and should be applied before
/// lowering to subgroup_mma ops.
#[mlir::op("transform.apply_patterns.gpu.unroll_vectors_subgroup_mma", format = "`[` $m `,` $n `,` $k `]` attr-dict")]
pub struct ApplyUnrollVectorsSubgroupMmaOp<'a> {
    #[attr(int = "i64")]
    pub m: Attribute<'a>,
    #[attr(int = "i64")]
    pub n: Attribute<'a>,
    #[attr(int = "i64")]
    pub k: Attribute<'a>,
}
