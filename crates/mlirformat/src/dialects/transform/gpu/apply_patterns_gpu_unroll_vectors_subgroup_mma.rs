use super::*;

#[mlir::op(
    "transform.apply_patterns.gpu.unroll_vectors_subgroup_mma",
    format = "`[` $m `,` $n `,` $k `]` attr-dict"
)]
pub struct ApplyUnrollVectorsSubgroupMmaOp {
    #[attr(int = "i64")]
    pub m: Attribute<'static>,
    #[attr(int = "i64")]
    pub n: Attribute<'static>,
    #[attr(int = "i64")]
    pub k: Attribute<'static>,
}
