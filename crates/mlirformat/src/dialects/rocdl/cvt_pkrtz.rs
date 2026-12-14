use super::*;

/// Convert two f32 input into a vector<2xf16>
#[mlir::op(
    "rocdl.cvt.pkrtz",
    format = "attr-dict $srcA `,` $srcB `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, F32(src_a), F32(src_b), LLVM_Type(res))
)]
pub struct CvtPkRtzOp {
    #[name = "srcA"]
    #[dtype(is = f32)]
    pub src_a: ValueId,
    #[name = "srcB"]
    #[dtype(is = f32)]
    pub src_b: ValueId,
    pub res: Type<'static>,
}
