#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Tile a PartialReductionOpInterface op to a tiled `scf.forall` doing
/// partial reduction.
///
/// This transformation tiles the `target` along the reduction dimensions. It
/// creates a tensor initialized with the identity value. Then it creates a
/// `scf.forall` loops with the number threads given by `num_threads`.
/// The op is tiled op with a size equal to `floordiv(size, num_threads)`.
/// All the partial reduction value is are parallel inserted to create a new
/// tensor. After the loop a merge operation is created to do a final reduction
/// with the partial reductions tensor.
/// If an extra `tile_sizes` parameter is passed the tiles are cyclically
/// distributed on the threads of the `scf.foralls` loop.
///
/// #### Return modes
///
/// Returns 4 handles associated with (in order):
///   - the fill op used to initialize the neutral element,
///   - the parallel tiled op and
///   - the result-combining op,
///   - the parent `forall` op.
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
///   %2 = scf.forall (%arg2) in (%c5) shared_outs(%arg3 = %1) -> (tensor<?x5xf32>) {
///     %4 = affine.min #map(%arg2)[%dim_0]
///     %5 = affine.max #map1(%4)
///     %extracted_slice = tensor.extract_slice %arg3[0, %arg2] [%dim, 1] [1, 1] : tensor<?x5xf32> to tensor<?xf32>
///     %6 = affine.apply #map2(%arg2)[%dim_0]
///     %extracted_slice_2 = tensor.extract_slice %arg0[0, %6] [%dim, %5] [1, 1] : tensor<?x?xf32> to tensor<?x?xf32>
///     %extracted_slice_3 = tensor.extract_slice %extracted_slice[0] [%dim] [1] : tensor<?xf32> to tensor<?xf32>
///     %7 = linalg.generic {indexing_maps = [#map3, #map4], iterator_types = ["parallel", "reduction"]} ins(%extracted_slice_2 : tensor<?x?xf32>) outs(%extracted_slice_3 : tensor<?xf32>) {
///     ^bb0(%in: f32, %out: f32):
///       %9 = arith.addf %in, %out : f32
///       linalg.yield %9 : f32
///     } -> tensor<?xf32>
///     scf.forall.in_parallel {
///       tensor.parallel_insert_slice %7 into %arg3[0, %arg2] [%dim, 1] [1, 1] : tensor<?xf32> into tensor<?x5xf32>
///     }
///   } {mapping = []}
///   %3 = linalg.generic {indexing_maps = [#map3, #map4], iterator_types = ["parallel", "reduction"]} ins(%2 : tensor<?x5xf32>) outs(%arg1 : tensor<?xf32>) {
///   ^bb0(%in: f32, %out: f32):
///     %4 = arith.addf %in, %out : f32
///     linalg.yield %4 : f32
///   } -> tensor<?xf32>
/// ```
#[mlir::op(
    "transform.structured.tile_reduction_using_forall",
    format = "$target (`reduction_dims` `=` $reduction_dims^)? `by` (`num_threads` `=` $num_threads^)? (`tile_sizes` `=` $tile_sizes^)? (`mapping` `=` $mapping^)? attr-dict `:` functional-type($target, $fill_op $split_op $combining_op $forall_op)",
    results(
        fill_op,
        split_op,
        combining_op,
        forall_op
    )
)]
pub struct TileReductionUsingForallOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(default = "[]")]
    pub reduction_dims: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}")]
    pub num_threads: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}")]
    pub tile_sizes: Option<Attribute<'a>>,
    pub mapping: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub fill_op: Vec<Type<'a>>,
    pub split_op: Type<'a>,
    pub combining_op: Type<'a>,
    pub forall_op: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_tile_reduction_using_forall_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1, %2, %3, %loop = transform.structured.tile_reduction_using_forall %0
      by tile_sizes = [0, 5] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
      transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %fill_op, %split_op, %combining_op, %forall_op = transform.structured.tile_reduction_using_forall %0 by tile_sizes = [0, 5] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1:4 = "transform.structured.tile_reduction_using_forall"(%0) <{num_threads = array<i64>, reduction_dims = [], tile_sizes = array<i64: 0, 5>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept structured_tile_reduction_using_forall_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1:4 = "transform.structured.tile_reduction_using_forall"(%0) <{num_threads = array<i64>, reduction_dims = [], tile_sizes = array<i64: 0, 5>, mapping = []}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %fill_op, %split_op, %combining_op, %forall_op = transform.structured.tile_reduction_using_forall %0 by tile_sizes = [0, 5] mapping = [] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1:4 = "transform.structured.tile_reduction_using_forall"(%0) <{mapping = [], num_threads = array<i64>, reduction_dims = [], tile_sizes = array<i64: 0, 5>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept structured_tile_reduction_using_forall_cover_1 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1:3 = "transform.structured.tile_reduction_using_forall"(%0) <{num_threads = array<i64>, reduction_dims = [], tile_sizes = array<i64: 0, 5>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %split_op, %combining_op, %forall_op = transform.structured.tile_reduction_using_forall %0 by tile_sizes = [0, 5] : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
    %1:3 = "transform.structured.tile_reduction_using_forall"(%0) <{num_threads = array<i64>, reduction_dims = [], tile_sizes = array<i64: 0, 5>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
