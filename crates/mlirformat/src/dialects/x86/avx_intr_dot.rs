#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx.intr.dot`: Dot
///
/// Computes the 4-way dot products of the lower and higher parts of the source
/// vectors and broadcasts the two results to the lower and higher elements of
/// the destination vector, respectively. Adding one element of the lower part
/// to one element of the higher part in the destination vector yields the full
/// dot product of the two source vectors.
///
/// Example:
///
/// ```mlir
/// %0 = x86.avx.intr.dot %a, %b : vector<8xf32>
/// %1 = vector.extract %0[%i0] : f32 from vector<8xf32>
/// %2 = vector.extract %0[%i4] : f32 from vector<8xf32>
/// %d = arith.addf %1, %2 : f32
/// ```
#[mlir::op("x86.avx.intr.dot", format = "$a `,` $b attr-dict `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameOperandsAndResultType, X86IntrinsicOp), effects(), kinds(operands = [K::Vector, K::Vector], results = [K::Vector]))]
pub struct DotOp<'a> {
    #[slot(res)]
    pub a: ValueId,
    #[slot(res)]
    pub b: ValueId,
    pub res: Type<'a>,
}
