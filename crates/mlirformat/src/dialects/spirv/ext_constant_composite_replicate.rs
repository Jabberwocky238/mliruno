#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.EXT.ConstantCompositeReplicate`: Declare a new replicated composite constant op.
///
/// Represents a splat composite constant i.e., all elements of composite constant
/// have the same value.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.EXT.ConstantCompositeReplicate [1 : i32] : vector<2xi32>
/// %1 = spirv.EXT.ConstantCompositeReplicate [1 : i32] : !spirv.array<2 x vector<2xi32>>
/// %2 = spirv.EXT.ConstantCompositeReplicate [dense<[1, 2]> : vector<2xi32>] : !spirv.array<2 x vector<2xi32>>
/// ```
#[mlir::op("spirv.EXT.ConstantCompositeReplicate", format = "` ` `[` $value `]` `:` type($replicated_constant) attr-dict", results(replicated_constant), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct EXTConstantCompositeReplicateOp<'a> {
    pub value: Attribute<'a>,
    pub replicated_constant: Type<'a>,
}
