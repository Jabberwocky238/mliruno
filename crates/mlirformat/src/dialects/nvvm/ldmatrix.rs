use super::*;

use mlircontext::Attr;

/// cooperative matrix load
#[mlir::op(
    "nvvm.ldmatrix",
    format = "$ptr attr-dict `:` functional-type($ptr, $res)",
    traits(I32Attr(num), LLVM_PointerInAddressSpace<3>(ptr), NvvmLdMatrix(num, layout, shape, elt_type, res))
)]
pub struct LdMatrixOp {
    pub ptr: ValueId,
    #[attr(int = "i32")]
    pub num: Attr,
    pub layout: MMALayout,
    pub shape: LdStMatrixShape,
    #[name = "eltType"]
    pub elt_type: LdStMatrixEltType,
    pub res: Ty,
}
