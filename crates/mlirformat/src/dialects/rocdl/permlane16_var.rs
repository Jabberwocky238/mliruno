#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Performs a `permlane16.var` operation: a per-lane variable-selector
/// intra-row permutation (within each 16-lane row). Maps to
/// `llvm.amdgcn.permlane16.var`.
///
/// Each destination lane within a 16-lane row reads its value from the
/// source lane whose index is given by the corresponding per-lane entry
/// in `$src1` (a VGPR). `$fi` and `$boundControl` are immediate i1 attrs
/// matching the underlying intrinsic's modifiers.
///
/// Example:
/// ```mlir
/// %res = rocdl.permlane16.var %old, %src, %selector, false, true : (i32, i32, i32) -> i32
/// ```
#[mlir::op("rocdl.permlane16.var", format = "attr-dict $old `,` $src0 `,` $src1 `,` $fi `,` $boundControl `:` functional-type($old $src0 $src1, $res)", results(res), ods("fi" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }, "boundControl" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer, K::Integer, K::Integer], results = [K::Integer]))]
pub struct Permlane16VarOp<'a> {
    #[slot(old_ty)]
    pub old: ValueId,
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[attr(int = "i1")]
    pub fi: Attribute<'a>,
    #[attr(name = "boundControl", int = "i1")]
    pub bound_control: Attribute<'a>,
    #[dtype(is = i32)]
    pub old_ty: Type<'a>,
    #[dtype(is = i32)]
    pub src0_ty: Type<'a>,
    #[dtype(is = i32)]
    pub src1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
