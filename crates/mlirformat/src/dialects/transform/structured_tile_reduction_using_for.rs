#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that the given `target` op should be transformed with the
/// `tileReduction` transformation with the tile size provided as attribute.
///
/// This transformation tiles the `target` along the reduction dimensions. It
/// creates a tensor initialized with the identity value. Then it creates nested
/// loops with a parallel version of `target` op inside. The parallel op
/// dimensions are less or equal to the tile size passed by user.
/// After the loop a merge operation is created to do a final reduction with the
/// partial reductions.
/// The initial tensor always uses the tile size dimension. This may overallocate
/// if the tile size is greater than the reduction dimension.
///
/// #### Return modes
///
/// Returns 4 handles associated with (in order):
///   - the fill op used to initialize the neutral element,
///   - the parallel tiled op and
///   - the result-combining op,
///   - the parent `for` op.
///
/// The `reduction_dims` can be used to specify the subset of reduction dimensions
/// of the operation to tile. If left unspecified, all reduction dimensions are
/// tiled.
///
/// #### Example:
///
/// ```text
///   %red = linalg.generic {indexing_maps = [affine_map<(d0, d1) -> (d0, d1)>,
///                                           affine_map<(d0, d1) -> (d0)>],
///   iterator_types = ["parallel", "reduction"]}
///   ins(%arg0 : tensor<?x?xf32>)
///   outs(%out : tensor<?xf32>) {
///     ^bb0(%arg7: f32, %arg9: f32):
///     %1 = arith.addf %arg7, %arg9 : f32
///     linalg.yield %1 : f32
///   } -> tensor<?xf32>
///   return %red : tensor<?xf32>
/// ```
///
/// is transformed into:
///
/// ```text
///   %0 = tensor.empty(%dim_1) : tensor<?x5xf32>
///   %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<?x5xf32>) -> tensor<?x5xf32>
///   %2 = scf.for %arg2 = %c0 to %dim_0 step %c5 iter_args(%arg3 = %1) -> (tensor<?x5xf32>) {
///     %extracted_slice = tensor.extract_slice %1[0, 0] [%dim, 5] [1, 1] : tensor<?x5xf32> to tensor<?x5xf32>
///     %extracted_slice_2 = tensor.extract_slice %arg0[0, %arg2] [%dim, 5] [1, 1] : tensor<?x?xf32> to tensor<?x5xf32>
///     %4 = linalg.generic {indexing_maps = [affine_map<(d0, d1) -> (d0, d1)>,
///                                           affine_map<(d0, d1) -> (d0, d1)>],
///     iterator_types = ["parallel", "parallel"]}
///     ins(%extracted_slice_2 : tensor<?x5xf32>)
///     outs(%extracted_slice : tensor<?x5xf32>) {
///     ^bb0(%in: f32, %out: f32):
///       %5 = arith.addf %in, %out : f32
///       linalg.yield %5 : f32
///     } -> tensor<?x5xf32>
///     %dim_3 = tensor.dim %1, %c0 : tensor<?x5xf32>
///     %inserted_slice = tensor.insert_slice %4 into %arg3[0, 0] [%dim_3, 5] [1, 1] : tensor<?x5xf32> into tensor<?x5xf32>
///     scf.yield %inserted_slice : tensor<?x5xf32>
///   }
///   %3 = linalg.generic {indexing_maps = [affine_map<(d0, d1) -> (d0, d1)>,
///                                         affine_map<(d0, d1) -> (d0)>],
///   iterator_types = ["parallel", "reduction"]}
///   ins(%2 : tensor<?x5xf32>)
///   outs(%arg1 : tensor<?xf32>) {
///   ^bb0(%in: f32, %out: f32):
///     %4 = arith.addf %in, %out : f32
///     linalg.yield %4 : f32
///   } -> tensor<?xf32>
/// ```
#[mlir::op(
    "transform.structured.tile_reduction_using_for",
    format = "$target (`reduction_dims` `=` $reduction_dims^)? `by` `tile_sizes` `=` $tile_sizes attr-dict `:` functional-type($target, $fill_op $split_op $combining_op $for_op)",
    results(
        fill_op,
        split_op,
        combining_op,
        for_op
    )
)]
pub struct TileReductionUsingForOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(default = "[]")]
    pub reduction_dims: Option<Attribute<'a>>,
    #[attr(default = "[]")]
    pub tile_sizes: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub fill_op: Vec<Type<'a>>,
    pub split_op: Type<'a>,
    pub combining_op: Type<'a>,
    pub for_op: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_tile_reduction_using_for_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1, %2, %3, %loop = transform.structured.tile_reduction_using_for %0
      by tile_sizes = [0, 32] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %fill_op, %split_op, %combining_op, %for_op = transform.structured.tile_reduction_using_for %0 by tile_sizes = [0, 32] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1:4 = "transform.structured.tile_reduction_using_for"(%0) <{reduction_dims = [], tile_sizes = [0, 32]}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept structured_tile_reduction_using_for_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1:3 = "transform.structured.tile_reduction_using_for"(%0) <{reduction_dims = [], tile_sizes = [0, 32]}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %split_op, %combining_op, %for_op = transform.structured.tile_reduction_using_for %0 by tile_sizes = [0, 32] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1:3 = "transform.structured.tile_reduction_using_for"(%0) <{reduction_dims = [], tile_sizes = [0, 32]}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
