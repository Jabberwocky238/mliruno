#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Pack a LinalgOp by applying a data tiling transformation on the op and
/// packing the operands according to the `packed_sizes` specification.
///
/// Iterator dimensions are tiled in their canonical order in the op spec.
/// Operands are packed according to the same canonical order of the op iterator
/// dimensions.
///
/// Specifying a packed size of 0 for an iterator removes it from consideration
/// for packing.
///
/// `linalg.pack` (resp. `linalg.unpack`) operations are inserted for the operands
/// (resp. results) that need to be packed (resp. unpacked) according to the
/// `packed_sizes` specification.
///
/// #### Example
///
/// Consider a `linalg.matmul` with indexing maps:
/// ```text
///   //              M   N   K       M   K
///   // affine_map<(d0, d1, d2) -> (d0, d2)>
///   //                              K   N
///   // affine_map<(d0, d1, d2) -> (d2, d1)>
///   //                              M   N
///   // affine_map<(d0, d1, d2) -> (d0, d1)>
///   %0 = linalg.matmul  ins(%A, %B: tensor<?x?xf32>, tensor<?x?xf32>)
///                      outs(    %C: tensor<?x?xf32>)
/// ```
///
/// Specifying packed_sizes [2, 3, 4] results in tiling the iterator dimensions
/// M, N and K, in this order, in both the op and its operands.
/// ```text
///   //              M   N   K   m   n   k       M   K   m   k
///   // affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d2, d3, d5)>
///   //                                          K   N   n   k
///   // affine_map<(d0, d1, d2, d3, d4, d5) -> (d2, d1, d4, d5)>
///   //                                          M   N   m   n
///   // affine_map<(d0, d1, d2, d3, d4, d5) -> (d0, d1, d3, d4)>
///   %0 = linalg.generic_representing_some_higher_d_matmul
///         ins(%A, %B: tensor<?x?x2x4xf32>, tensor<?x?x4x3xf32>)
///        outs(    %C: tensor<?x?x2x3xf32>)
/// ```
/// In particular, note that the second operand `B` has shape `KxNxnxk` (and not
/// `KxNxkxn` as one could expect by looking **only** at the operand).
///
/// Other layouts can be obtained unsurprisingly from this canonical
/// transformation by composing the resulting operation with a
/// `transform.structured.pack_transpose` op.
/// This composition allows separating concerns and composes better compared
/// to adding additional permutation attributes to this transform op.
///
/// #### Return modes
///
/// This operation applies to a single Linalg op, otherwise it fails.
/// This operation may produce a definite failure if the packing fails for any
/// reason.
///
/// The returned handle point to the packed LinalgOp.
#[mlir::op(
    "transform.structured.pack",
    format = "$target `packed_sizes` `=` custom<DynamicIndexList>($packed_sizes, $static_packed_sizes) attr-dict `:` functional-type($target $packed_sizes, $packed_op)",
    results(packed_op)
)]
pub struct PackOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(packed_sizes_ty)]
    pub packed_sizes: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}")]
    pub static_packed_sizes: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub packed_sizes_ty: Vec<Type<'a>>,
    pub packed_op: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_pack_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match interface{LinalgOp} in %arg1 : (!transform.any_op) -> !transform.any_op
    //                                            N  F  H  W  C KH KW
    %1 = transform.structured.pack %0 packed_sizes = [0, 4, 0, 0, 8, 0, 0]
        : (!transform.any_op) -> (!transform.op<"linalg.generic">)
        transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match interface{LinalgOp} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.pack %0 packed_sizes = [0, 4, 0, 0, 8, 0, 0] : (!transform.any_op) -> !transform.op<"linalg.generic">
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{interface = 0 : i32}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.pack"(%0) <{static_packed_sizes = array<i64: 0, 4, 0, 0, 8, 0, 0>}> : (!transform.any_op) -> !transform.op<"linalg.generic">
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept structured_pack_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
      %sz = transform.structured.match ops{["some_tile_size"]} in %arg1 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.pack %0 packed_sizes = [0, %sz, %sz]
        : (!transform.any_op, !transform.any_op, !transform.any_op) -> (!transform.op<"linalg.generic">)
        transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.match ops{["some_tile_size"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %2 = transform.structured.pack %0 packed_sizes = [0, %1, %1] : (!transform.any_op, !transform.any_op, !transform.any_op) -> !transform.op<"linalg.generic">
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
    %1 = "transform.structured.match"(%arg0) <{ops = ["some_tile_size"]}> : (!transform.any_op) -> !transform.any_op
    %2 = "transform.structured.pack"(%0, %1, %1) <{static_packed_sizes = array<i64: 0, -9223372036854775808, -9223372036854775808>}> : (!transform.any_op, !transform.any_op, !transform.any_op) -> !transform.op<"linalg.generic">
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
