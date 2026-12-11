use super::*;

/// MLIR wrapper for CDNA mfma instructions
#[mlir::op(
    "amdgpu.mfma",
    format = "$m `` `x` `` $n `` `x` `` $k $sourceA `*` $sourceB `+` $destC attr-dict `blgp` `=` $blgp `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d))
)]
pub struct MFMAOp {
    #[attr(int = "i32")]
    pub m: Attribute<'static>,
    #[attr(int = "i32")]
    pub n: Attribute<'static>,
    #[attr(int = "i32")]
    pub k: Attribute<'static>,
    #[attr(int = "i32", default = "1")]
    pub blocks: Option<Attribute<'static>>,
    #[name = "sourceA"]
    pub source_a: ValueId,
    #[name = "sourceB"]
    pub source_b: ValueId,
    #[name = "destC"]
    pub dest_c: ValueId,
    #[attr(int = "i32", default = "0")]
    pub cbsz: Option<Attribute<'static>>,
    #[attr(int = "i32", default = "0")]
    pub abid: Option<Attribute<'static>>,
    #[attr(dialect = "rocdl<mfma_perm_b", default = "none")]
    pub blgp: Option<Attribute<'static>>,
    #[name = "reducePrecision"]
    pub reduce_precision: bool,
    #[name = "negateA"]
    pub negate_a: bool,
    #[name = "negateB"]
    pub negate_b: bool,
    #[name = "negateC"]
    pub negate_c: bool,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
