#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.VectorShuffle`: Select arbitrary components from two vectors to make a new vector.
///
/// Result Type must be an OpTypeVector. The number of components in Result
/// Type must be the same as the number of Component operands.
///
/// Vector 1 and Vector 2 must both have vector types, with the same
/// Component Type as Result Type. They do not have to have the same number
/// of components as Result Type or with each other. They are logically
/// concatenated, forming a single vector with Vector 1's components
/// appearing before Vector 2's. The components of this logical vector are
/// logically numbered with a single consecutive set of numbers from 0 to N
/// - 1, where N is the total number of components.
///
/// Components are these logical numbers (see above), selecting which of the
/// logically numbered components form the result. Each component is an
/// unsigned 32-bit integer.  They can select the components in any order
/// and can repeat components. The first component of the result is selected
/// by the first Component operand,  the second component of the result is
/// selected by the second Component operand, etc. A Component literal may
/// also be FFFFFFFF, which means the corresponding result component has no
/// source and is undefined. All Component literals must either be FFFFFFFF
/// or in [0, N - 1] (inclusive).
///
/// Note: A vector “swizzle” can be done by using the vector for both Vector
/// operands, or using an OpUndef for one of the Vector operands.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.VectorShuffle [1: i32, 3: i32, 5: i32] %vector1, %vector2 :
///   vector<4xf32>, vector<2xf32> -> vector<3xf32>
/// ```
#[mlir::op("spirv.VectorShuffle", format = "attr-dict $components $vector1 `,` $vector2 `:` type($vector1) `,` type($vector2) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector], results = [K::Vector]))]
pub struct VectorShuffleOp<'a> {
    #[slot(vector1_ty)]
    pub vector1: ValueId,
    #[slot(vector2_ty)]
    pub vector2: ValueId,
    pub components: Attribute<'a>,
    pub vector1_ty: Type<'a>,
    pub vector2_ty: Type<'a>,
    pub result: Type<'a>,
}
