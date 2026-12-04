#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Apply a transposition to a single `linalg.pack` (resp. `linalg.unpack`) and
/// update the `linalg.generic` op that consumes (resp. produces) the operation.
///
/// This transform allows composing a simple `structured.pack` with additional
/// transpositions to e.g. match the data format required by a specific library
/// call or ISA instruction.
///
/// The transpose spec must specify at least one of `outer_perm` or `inner_perm`
/// attributes, which will act upon the `outer_dims_perm` or `inner_dims_pos` of
/// the specified `linalg.pack` or `linalg.unpack` op.
///
/// If the `target` of this op is a `linalg.pack` then a new `tensor.empty` will
/// be created along with transposed versions of the `linalg.pack` and the
/// consuming `linalg.generic`, which is expected to be the sole consumer.
///
/// If the `target` of this op is a `linalg.unpack` then the whole pack / compute
/// / unpack chain will be transposed and transposed clones of `linalg.pack`,
/// the consuming `linalg.generic` and the tail `linalg.pack` will be created.
///
/// #### Return modes
///
/// This operation targets a single `linalg.pack` / `linalg.unpack` op and a
/// single matching `linalg.generic` that consumes / produces the op. Otherwise,
/// it produces a silenceableFailure.
///
/// This operation may produce a silenceableFailure if the transpose spec is
/// ill-formed (i.e. `outer_perm` or `inner_perm` are not permutations of the
/// proper rank) or if the transposition of all involved operations fails for any
/// reason.
///
/// This operation returns 3 handles, one to the transformed LinalgOp, one to
/// the transformed `linalg.pack` and one to the transformed `linalg.unpack`.
/// The last handle for `linalg.unpack` is empty if `target_pack_or_unpack_op`
/// was not itself a `linalg.unpack`.
#[mlir::op(
    "transform.structured.pack_transpose",
    format = "$target_pack_or_un_pack_op `with_compute_op` `(` $target_linalg_op `)` (`outer_perm` `=` $outer_perm^)? (`inner_perm` `=` $inner_perm^)? attr-dict `:` functional-type($target_pack_or_un_pack_op $target_linalg_op, $packed_op $pack_op $un_pack_op)",
    results(
        packed_op,
        pack_op,
        un_pack_op
    )
)]
pub struct PackTransposeOp<'a> {
    #[slot(target_pack_or_un_pack_op_ty)]
    pub target_pack_or_un_pack_op: ValueId,
    #[slot(target_linalg_op_ty)]
    pub target_linalg_op: ValueId,
    #[attr(dense = "i64", default = "{}", optional)]
    pub outer_perm: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub inner_perm: Option<Attribute<'a>>,
    pub target_pack_or_un_pack_op_ty: Type<'a>,
    pub target_linalg_op_ty: Type<'a>,
    pub packed_op: Type<'a>,
    pub pack_op: Type<'a>,
    pub un_pack_op: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_pack_transpose_accept_0 {
            input: r#"func.func @no_padding_on_packs(%A: tensor<32x32xf32>, %B: tensor<32x32xf32>, %C: tensor<32x32xf32>)
    -> tensor<32x32xf32> {
  %0 = linalg.matmul  ins(%A, %B: tensor<32x32xf32>, tensor<32x32xf32>)
                     outs(%C: tensor<32x32xf32>)
    -> tensor<32x32xf32>
  return %0 : tensor<32x32xf32>
}


module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1
        : (!transform.any_op) -> !transform.op<"linalg.matmul">
      %1 = transform.structured.pack_greedily %0
          matmul_packed_sizes = [8, 16, 4] matmul_inner_dims_order = [0, 1, 2]
        : (!transform.op<"linalg.matmul">) -> !transform.op<"linalg.generic">
      %pack = transform.get_producer_of_operand %1[1]
      : (!transform.op<"linalg.generic">) -> (!transform.op<"linalg.pack">)
      %2, %pack_2, %empty_unpack_2 =
      transform.structured.pack_transpose %pack with_compute_op(%1)
      outer_perm = [1, 0] inner_perm = [1, 0]
       : (!transform.op<"linalg.pack">, !transform.op<"linalg.generic">)
      -> (!transform.op<"linalg.generic">, !transform.op<"linalg.pack">, !transform.any_op)
      transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @no_padding_on_packs(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>, %arg2: tensor<32x32xf32>) -> tensor<32x32xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<32x32xf32>, tensor<32x32xf32>) outs(%arg2 : tensor<32x32xf32>) -> tensor<32x32xf32>
    return %0 : tensor<32x32xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.op<"linalg.matmul">
      %1 = transform.structured.pack_greedily %0 matmul_packed_sizes = [8, 16, 4] matmul_inner_dims_order = [0, 1, 2] : (!transform.op<"linalg.matmul">) -> !transform.op<"linalg.generic">
      %2 = transform.get_producer_of_operand %1[1] : (!transform.op<"linalg.generic">) -> !transform.op<"linalg.pack">
      %packed_op, %pack_op, %un_pack_op = transform.structured.pack_transpose %2 with_compute_op(%1) outer_perm = [1, 0] inner_perm = [1, 0] : (!transform.op<"linalg.pack">, !transform.op<"linalg.generic">) -> (!transform.op<"linalg.generic">, !transform.op<"linalg.pack">, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<32x32xf32>, tensor<32x32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>, sym_name = "no_padding_on_packs"}> ({
  ^bb0(%arg1: tensor<32x32xf32>, %arg2: tensor<32x32xf32>, %arg3: tensor<32x32xf32>):
    %4 = "linalg.matmul"(%arg1, %arg2, %arg3) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %5 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %6 = "arith.addf"(%arg6, %5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%6) : (f32) -> ()
    }) : (tensor<32x32xf32>, tensor<32x32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>
    "func.return"(%4) : (tensor<32x32xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.op<"linalg.matmul">
      %1 = "transform.structured.pack_greedily"(%0) <{matmul_inner_dims_order = array<i64: 0, 1, 2>, matmul_padded_sizes_next_multiple_of = array<i64>, static_matmul_packed_sizes = array<i64: 8, 16, 4>}> : (!transform.op<"linalg.matmul">) -> !transform.op<"linalg.generic">
      %2 = "transform.get_producer_of_operand"(%1) <{operand_number = 1 : i64}> : (!transform.op<"linalg.generic">) -> !transform.op<"linalg.pack">
      %3:3 = "transform.structured.pack_transpose"(%2, %1) <{inner_perm = array<i64: 1, 0>, outer_perm = array<i64: 1, 0>}> : (!transform.op<"linalg.pack">, !transform.op<"linalg.generic">) -> (!transform.op<"linalg.generic">, !transform.op<"linalg.pack">, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
