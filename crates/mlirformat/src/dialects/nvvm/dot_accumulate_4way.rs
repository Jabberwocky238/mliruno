#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.dot.accumulate.4way`: Four-way byte dot product-accumulate instruction
///
/// Performs a four-way byte dot-product which is accumulated in a 32-bit
/// result.
/// Operand `a` and `b` are vectors of 4 bytes between which the dot product is
/// computed.
///
/// The `a_type` and `b_type` attributes specify the type of the elements in `a`
/// and `b` respectively.
/// If `a_type` or `b_type` is `signed`, then the elements in the corresponding
/// vector are sign-extended to 32-bit before the dot product is computed.
/// If `a_type` or `b_type` is `unsigned`, then the elements in the
/// corresponding vector are zero-extended to 32-bit instead.
///
/// Operand `c` is a 32-bit integer to which the result is accumulated. It is
/// treated as holding a signed integer if any of `a_type` or `b_type` is `s8`.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#integer-arithmetic-instructions-dp4a)
#[mlir::op("nvvm.dot.accumulate.4way", format = "$a $a_type `,` $b $b_type `,` $c attr-dict `:` type($a) `,` type($b)", results(res), ods("a_type" = C::DialectCases("nvvm.dot_accumulate_type", Pick::OneOf(&["signed", "unsigned"])), "b_type" = C::DialectCases("nvvm.dot_accumulate_type", Pick::OneOf(&["signed", "unsigned"]))), kinds(operands = [K::Vector, K::Vector, K::Integer], results = [K::Integer]))]
pub struct DotAccumulate4WayOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(dialect = "nvvm.dot_accumulate_type")]
    pub a_type: Attribute<'a>,
    #[attr(dialect = "nvvm.dot_accumulate_type")]
    pub b_type: Attribute<'a>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    #[dtype(is = i32)]
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
