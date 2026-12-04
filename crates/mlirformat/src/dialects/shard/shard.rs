#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.shard`: Annotate on how a tensor is sharded across a shard.
///
/// The shard.shard operation is designed to specify and guide the sharding
///   behavior of a tensor value across a grid topology. This operation has two
///   operands and two optional attributes:
///
///   1. `input`: This operand represents the tensor value that needs to be
///   annotated for sharding.
///
///   2. `sharding`: This attribute is type of `ShardingType`, which is the core data
///   structure to represent distribution of a tensor on a shard. it is typically defined
///   by an `shard.sharding` operation.
///
///   3. `annotate_for_users`: A unit attribute addressing the scenario when a
///   tensor's sharding annotation differs based on its context of use (either as
///   a result or an operand). If specified, the sharding pertains to specific
///   users of the tensor value, indicating how it should be considered when used
///   as an operand in subsequent operations. If not, the sharding applies to the
///   operation that defines the tensor value.
///
///   Example:
/// ```text
/// func.func @only_result_annotated(%arg0 : tensor<4x8xf32>) -> () {
///     %sharding = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding : tensor<4x8xf32>
///     ...
///   }
///
///   func.func @only_operand_annotated(%arg0 : tensor<4x8xf32>) -> () {
///     %sharding = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding annotate_for_users : tensor<4x8xf32>
///     ...
///   }
///
///   func.func @two_operands_annotated(%arg0 : tensor<4x8xf32>, %arg1 : tensor<16x8xf32>) -> () {
///     %sharding = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding annotate_for_users : tensor<4x8xf32>
///     %1 = shard.shard %arg1 to %sharding annotate_for_users : tensor<16x8xf32>
///     ...
///   }
///
///   // The first shard.shard op applies to %arg0, the second shard.shard op
///   // applies for the operand of op0, the third shard.shard op applies for the
///   // operand of op2
///   func.func @both_result_and_multi_operands_annotated(
///       %arg0 : tensor<4x8xf32>) -> () {
///     %sharding = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding : tensor<4x8xf32>
///     %sharding1 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
///     %1 = shard.shard %0 to %sharding1 annotate_for_users : tensor<4x8xf32>
///     %sharding2 = shard.sharding @grid0 split_axes = [[2]] : !shard.sharding
///     %2 = shard.shard %0 to %sharding2 annotate_for_users : tensor<4x8xf32>
///     "op0"(%1) : ...
///     "op1"(%2) : ...
///     ...
///   }
/// ```
///
///   The following usages are undefined:
/// ```text
///   func.func @annotate_on_same_result_with_different_sharding(
///       %arg0 : tensor<4x8xf32>) -> () {
///     %sharding1 = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %sharding2 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
///     %0 = shard.shard %arg0 to $sharding1 : tensor<4x8xf32>
///     %1 = shard.shard %0 to sharding2 : tensor<4x8xf32>
///     ...
///   }
///
///   func.func @annotate_on_same_result_same_value_with_different_sharding(
///       %arg0 : tensor<4x8xf32>) -> () {
///     %sharding1 = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %sharding2 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding1 : tensor<4x8xf32>
///     %1 = shard.shard %arg0 to %sharding2 : tensor<4x8xf32>
///     ...
///   }
///
///   func.func @annotate_on_same_operand_with_different_sharding(
///       %arg0 : tensor<4x8xf32>) -> () {
///     %sharding1 = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %sharding2 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding1 annotate_for_users : tensor<4x8xf32>
///     %1 = shard.shard %0 to %sharding2 annotate_for_users : tensor<4x8xf32>
///     ...
///   }
///
///   func.func @result_annotated_after_operand(
///       %arg0 : tensor<4x8xf32>) -> () {
///     %sharding1 = shard.sharding @grid0 split_axes = [[0]] : !shard.sharding
///     %sharding2 = shard.sharding @grid0 split_axes = [[1]] : !shard.sharding
///     %0 = shard.shard %arg0 to %sharding1 annotate_for_users : tensor<4x8xf32>
///     %1 = shard.shard %0 to %sharding2 : tensor<4x8xf32>
///     ...
///   }
/// ```
#[mlir::op("shard.shard", asm_name = "sharding_annotated", format = "$src `to` $sharding (`annotate_for_users` $annotate_for_users^)? attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("annotate_for_users" = C::Unit), kinds(operands = [K::Tensor, K::Any], results = [K::Tensor]))]
pub struct ShardOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    #[slot(sharding_ty)]
    pub sharding: ValueId,
    pub annotate_for_users: bool,
    #[dtype(is = "!shard.sharding")]
    pub sharding_ty: Type<'a>,
    pub result: Type<'a>,
}
