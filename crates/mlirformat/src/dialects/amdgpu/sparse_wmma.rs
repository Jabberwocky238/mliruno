use super::*;

/// MLIR wrapper for gfx12+ sparse wmma instructions
#[mlir::op(
    "amdgpu.sparse_wmma",
    format = "$m `` `x` `` $n `` `x` `` $k $sourceA `*` $sourceB `+` $destC `sparse` `(` $sparseIdx `:` type($sparseIdx) `)` attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d))
)]
pub struct SparseWMMAOp {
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
    #[name = "unsignedA"]
    pub unsigned_a: bool,
    #[name = "unsignedB"]
    pub unsigned_b: bool,
    #[name = "reuseA"]
    pub reuse_a: bool,
    #[name = "reuseB"]
    pub reuse_b: bool,
    pub clamp: bool,
    pub wave64: bool,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
