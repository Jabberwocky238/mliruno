use super::*;

/// Extend a fp8 value to a float or a vector of packed fp8 values to two floats
#[mlir::op(
    "amdgpu.ext_packed_fp8",
    format = "attr-dict $source `[` $index `]` `:` type($source) `to` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ExtPackedFp8Op {
    pub source: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'static>,
    pub res: Type<'static>,
}
