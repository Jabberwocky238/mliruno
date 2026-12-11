use super::*;

/// MLIR wrapper for CDNA sparse mfma (smfmac) instructions
#[mlir::op(
    "amdgpu.sparse_mfma",
    format = "$m `` `x` `` $n `` `x` `` $k $sourceA `*` $sourceB `+` $destC `sparse` `(` $sparseIdx `:` type($sparseIdx) `)` attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d))
)]
pub struct SparseMFMAOp {
    #[attr(int = "i32")]
    pub m: Attribute<'static>,
    #[attr(int = "i32")]
    pub n: Attribute<'static>,
    #[attr(int = "i32")]
    pub k: Attribute<'static>,
    #[name = "sourceA"]
    pub source_a: ValueId,
    #[name = "sourceB"]
    pub source_b: ValueId,
    #[name = "destC"]
    pub dest_c: ValueId,
    #[name = "sparseIdx"]
    pub sparse_idx: ValueId,
    #[attr(int = "i32", default = "0")]
    pub cbsz: Option<Attribute<'static>>,
    #[attr(int = "i32", default = "0")]
    pub abid: Option<Attribute<'static>>,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
