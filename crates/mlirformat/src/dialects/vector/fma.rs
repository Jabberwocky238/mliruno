#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.fma`: vector fused multiply-add
///
/// Multiply-add expressions operate on n-D vectors and compute a fused
/// pointwise multiply-and-accumulate: `$result = $lhs * $rhs + $acc`.
/// All operands and result have the same vector type. The semantics
/// of the operation correspond to those of the `llvm.fma`
/// [intrinsic](https://llvm.org/docs/LangRef.html#int-fma). In the
/// particular case of lowering to LLVM, this is guaranteed to lower
/// to the `llvm.fma.*` intrinsic.
///
/// Example:
///
/// ```mlir
/// %3 = vector.fma %0, %1, %2: vector<8x16xf32>
/// ```
#[mlir::op("vector.fma", format = "$lhs `,` $rhs `,` $acc attr-dict `:` type($lhs)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable), effects(), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct FMAOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[slot(result)]
    pub acc: ValueId,
    pub result: Type<'a>,
}
