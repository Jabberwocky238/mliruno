#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.shape_cast`: shape_cast casts between vector shapes
///
/// Casts to a vector with the same number of elements, element type, and
/// number of scalable dimensions.
///
/// It is currently assumed that this operation does not require moving data,
/// and that it will be folded away before lowering vector operations.
///
/// There is an exception to the folding expectation when targeting
/// llvm.intr.matrix operations. We need a type conversion back and forth from a
/// 2-D MLIR vector to a 1-D flattened LLVM vector.shape_cast lowering to LLVM
/// is supported in that particular case, for now.
///
/// Examples:
///
/// ```mlir
/// %1 = vector.shape_cast %0 : vector<4x3xf32> to vector<3x2x2xf32>
///
/// // with 2 scalable dimensions (number of which must be preserved).
/// %3 = vector.shape_cast %2 : vector<[2]x3x[4]xi8> to vector<3x[1]x[8]xi8>
/// ```
#[mlir::op("vector.shape_cast", format = "$source attr-dict `:` type($source) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct ShapeCastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}
