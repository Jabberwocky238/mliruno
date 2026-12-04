#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Performs a `permlanex16.var` operation: a per-lane variable-selector
/// cross-row permutation (each lane in one 16-lane row reads from a
/// per-lane-chosen source lane in the opposite row). Maps to
/// `llvm.amdgcn.permlanex16.var`.
///
/// With per-lane "identity" selectors this realises an XOR-16 swap pattern
/// in pure VALU; with arbitrary selectors it enables general per-lane
/// cross-half-wave permutations. `$fi` and `$boundControl` are immediate
/// i1 attrs matching the underlying intrinsic's modifiers.
///
/// Example:
/// ```mlir
/// %res = rocdl.permlanex16.var %old, %src, %selector, false, true : (i32, i32, i32) -> i32
/// ```
#[mlir::op("rocdl.permlanex16.var", format = "attr-dict $old `,` $src0 `,` $src1 `,` $fi `,` $boundControl `:` functional-type($old $src0 $src1, $res)", results(res), ods("fi" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }, "boundControl" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer, K::Integer, K::Integer], results = [K::Integer]))]
pub struct PermlaneX16VarOp<'a> {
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
