#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.reduction_combine`: Combine a reduction partial sum with its original value
///
/// This operation is a composite to do a typical update of a reduction
/// variable. The intention of this operator is to facilitate codegen
/// decisions (such as generate an atomic update). E.g.
///
/// ```text
///   acc.reduction_combine %src into %dest <addi> : memref<i32>
/// ```
///
/// Might lower to something similar to
///
/// ```text
///   %loadSrc = memref.load %src[] : memref<i32>
///   %loadDest = memref.load %dest[] : memref<i32>
///   %combine = arith.addi %loadSrc, %loadDest : i32
///   memref.store %combine, %dest[] : memref<i32>
/// ```
///
/// The $destMemref operand is a "pointer" to the original reduction
/// variable (typically shared). The $srcMemref operand is a "pointer"
/// to the partial sum of the reduction (typically private).
///
/// The $kind is the OpenACC reduction operator that determines how to
/// accumulate the two values.
#[mlir::op("acc.reduction_combine", format = "$srcMemref `into` $destMemref $reductionOperator `:` type($destMemref) attr-dict", traits(SameTypeOperands), effects(custom), ods("reductionOperator" = C::DialectCases("acc.reduction_operator", Pick::OneOf(&["none", "add", "mul", "max", "min", "iand", "ior", "xor", "eqv", "neqv", "land", "lor", "maximumf", "minimumf", "maxnumf", "minnumf"]))))]
pub struct ReductionCombineOp<'a> {
    #[slot(dest_memref_ty, name = "destMemref")]
    pub dest_memref: ValueId,
    #[slot(dest_memref_ty, name = "srcMemref")]
    pub src_memref: ValueId,
    #[attr(name = "reductionOperator", dialect = "acc.reduction_operator")]
    pub reduction_operator: Attribute<'a>,
    pub dest_memref_ty: Type<'a>,
}
