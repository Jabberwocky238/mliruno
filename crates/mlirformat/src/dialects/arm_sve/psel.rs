#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.psel`: Predicate select
///
/// This operation returns the input predicate `p1` or an all-false predicate
/// based on the bit at `p2[index]`. Informally, the semantics are:
/// ```text
/// if p2[index % num_elements(p2)] == 1:
///   return p1 : type(p1)
/// return all-false : type(p1)
/// ```
///
/// Example:
/// ```mlir
/// // Note: p1 and p2 can have different sizes.
/// %pd = arm_sve.psel %p1, %p2[%index] : vector<[4]xi1>, vector<[8]xi1>
/// ```
///
/// Note: This requires SME or SVE2.1 (`+sme` or `+sve2p1` in LLVM target features).
#[mlir::op("arm_sve.psel", format = "$p1 `,` $p2 `[` $index `]` attr-dict `:` type($p1) `,` type($p2)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Index], results = [K::Vector]))]
pub struct PselOp<'a> {
    #[slot(result)]
    pub p1: ValueId,
    #[slot(p2_ty)]
    pub p2: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub p2_ty: Type<'a>,
    #[dtype(is = index)]
    pub index_ty: Type<'a>,
    pub result: Type<'a>,
}
