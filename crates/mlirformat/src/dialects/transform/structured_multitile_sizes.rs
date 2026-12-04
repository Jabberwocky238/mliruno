#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Emits the IR computing the tile sizes `s1` and `s2` such that:
///
///   - there exists a combination of `n` tiles of size `s1` and `m` tiles of
///     size `s2` that covers the entirety of the iteration space `dimension` of
///     the target structured op;
///   - `s1`, `s2` is less than or equal to `target_size`;
///   - `s1` and `s2` are divisible by `divisor.
///
/// For example, for a dimension of size 54 with target size 12 and divisor 2,
/// this can emit the IR computing the tile size 10, used for 3 tiles, and 12,
/// used for 2 tiles, totally 10*3 + 12*2 = 54. Note that when the divisor does
/// not divide the original dimension size, it is impossible to compute such
/// tile sizes. An assertion is emitted to guard against this in the dynamic
/// case.
///
/// Expects the target size and the divisor to be strictly positive. Folds the
/// IR as much as possible, normally obtaining constant sizes and numbers of
/// tiles for a statically known dimension.
///
/// This does *not* consume the target handle and produces three handles each
/// pointing to single-result index-typed operations (which may be arithmetic
/// constant operations) defining the two respective tile sizes and the product
/// of the first tile size with the number of tiles of that size (useful for
/// splitting the iteration space).
///
/// This operation composes with the regular tiling when applied per-dimension:
///
/// ```mlir
/// %sz1, %sz2, %split = structured.multitile_sizes %target
///                      { target_size = 10, dimension = 1 }
///                    : !transform.any_op, !transform.param<i64>,
///                      !transform.param<i64>, !transform.param<i64>
/// %handles = structured.split %target after %split { dimension = 1 }
///             : !transform.any_op, !transform.param<i64>
/// %low, %high = transform.split_handle %handles : (!transform.any_op)
///                   -> (!transform.any_op, !transform.any_op)
/// %tiled_low, %loop1 = structured.tile_using_for %low [0, %sz1]
///                    : (!transform.any_op, !transform.param<i64>)
///                   -> (!transform.any_op, !transform.any_op)
/// %tiled_high, %loop2 = structured.tile_using_for %high [0, %sz2]
///                     : (!transform.any_op, !transform.param<i64>)
///                    -> (!transform.any_op, !transform.any_op)
/// %common = merge_handles %tiled_low, %tiled_high : !transform.any_op
///
/// %sz3, %sz4, %split = structured.multitile_size %target
///                      { target_size = 42, dimension = 0 }
///                    : !transform.any_op, !transform.any_op,
///                      !transform.any_op, !transform.any_op
/// %sz3r, %sz4r, %splitr = replicate num(%common) %sz3, %sz4, %splitr
///          : !transform.any_op, !transform.any_op, !transform.any_op
/// structured.split %common after %splitr { dimension = 0 }
///          : !transform.any_op, !transform.any_op
/// // ...
/// ```
#[mlir::op(
    "transform.structured.multitile_sizes",
    format = "$target attr-dict `:` custom<MultitileSizesTypes>(type($target), type($low_size), type($high_size), type($split_point))",
    results(
        low_size,
        high_size,
        split_point
    )
)]
pub struct MultiTileSizesOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attribute<'a>,
    #[attr(int = "i64")]
    pub target_size: Attribute<'a>,
    #[attr(int = "i64", default = "1")]
    pub divisor: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub low_size: Type<'a>,
    pub high_size: Type<'a>,
    pub split_point: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_multitile_sizes_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1 : (!transform.any_op) -> !transform.any_op
      transform.structured.multitile_sizes %0 { target_size = 3, dimension = 0 } : (!transform.any_op) -> !transform.any_op
      transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %low_size, %high_size, %split_point = transform.structured.multitile_sizes %0 {dimension = 0 : i64, target_size = 3 : i64} : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
    %1:3 = "transform.structured.multitile_sizes"(%0) <{dimension = 0 : i64, divisor = 1 : i64, target_size = 3 : i64}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
