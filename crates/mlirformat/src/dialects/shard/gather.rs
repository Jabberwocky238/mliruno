#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.gather`: Gather over a device grid.
///
/// Concatenates all tensor slices from a device group defined by `grid_axes` along
/// the tensor dimension `gather_axis` and returns the resulting tensor on each
/// `root` device. The result on all other (non-root) devices is undefined.
/// The `root` device is defined by its in-group multi-index.
///
/// Example:
/// ```mlir
/// shard.grid @grid0(shape = 2x2)
/// ...
/// %1 = shard.gather %0 on @grid0 grid_axes = [1]
///   gather_axis = 1 root = [1]
///   : (tensor<2x2xi8>) -> tensor<2x4xi8>
/// ```
/// Input:
/// ```text
///                   gather tensor
///                   axis 1
///                   ------------>
///                  +-------+-------+
/// device (0, 0) -> |  1  2 |  5  6 | <- device (0, 1)
///                  |  3  4 |  7  8 |
///                  +-------+-------+
/// device (1, 0) -> |  9 10 | 13 14 | <- device (1, 1)
///                  | 11 12 | 15 16 |
///                  +-------+-------+
/// ```
/// Result:
/// ```text
/// +-------------+
/// |  1  2  5  6 | <- devices (0, 1)
/// |  3  4  7  8 |
/// +-------------+
/// |  9 10 13 14 | <- devices (1, 1)
/// | 11 12 15 16 |
/// +-------------+
/// ```
/// Devices `(0, 0)` and `(1, 0)` have undefined result.
#[mlir::op(
    "shard.gather",
    asm_name = "gather",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `gather_axis` `=` $gather_axis `root` `=` custom<DynamicIndexList>($root_dynamic, $root) attr-dict `:` functional-type($input $root_dynamic, $result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "grid" = C::FlatSymbolRef,
        "grid_axes" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: None
        },
        "gather_axis" = C::Index,
        "root" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    kinds(results = [K::Tensor]),
    types(
        "input" = Tp::And(&[
            Tp::Tensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "root_dynamic" = Tp::Index,
        "result" = Tp::And(&[
            Tp::Tensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches(
        "all of {input, result} have same rank" = Same(
            What::Rank,
            &[
                "input",
                "result"
            ]
        ),
        "all of {input, result} have same element type" = Same(
            What::Elem,
            &[
                "input",
                "result"
            ]
        )
    )
)]
pub struct GatherOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(root_dynamic_ty)]
    pub root_dynamic: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub gather_axis: Attribute<'a>,
    #[attr(dense = "i64")]
    pub root: Attribute<'a>,
    pub input_ty: Type<'a>,
    #[dtype(is = index)]
    pub root_dynamic_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gather_upstream {
            input: r#"shard.grid @grid0(shape = 2x4)
func.func @gather_empty_grid_axes(
    %arg0 : tensor<4xf32>) -> tensor<4xf32> {
  %0 = shard.gather %arg0 on @grid0
    grid_axes = []
    gather_axis = 0
    root = []
    : (tensor<4xf32>) -> tensor<4xf32>
  return %0 : tensor<4xf32>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x4)
  func.func @gather_empty_grid_axes(%arg0: tensor<4xf32>) -> tensor<4xf32> {
    %gather = shard.gather %arg0 on @grid0 gather_axis = 0 root = [] : (tensor<4xf32>) -> tensor<4xf32>
    return %gather : tensor<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<4xf32>) -> tensor<4xf32>, sym_name = "gather_empty_grid_axes"}> ({
  ^bb0(%arg0: tensor<4xf32>):
    %0 = "shard.gather"(%arg0) <{gather_axis = 0 : index, grid = @grid0, grid_axes = array<i16>, root = array<i64>}> : (tensor<4xf32>) -> tensor<4xf32>
    "func.return"(%0) : (tensor<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gather_cover_0 {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @gather_dynamic_root(
    %arg0 : tensor<3x6xi8>,
    %arg1 : index
    ) -> tensor<24x6xi8> {
  %0 = shard.gather %arg0 on @grid0 grid_axes = [0, 2]
    gather_axis = 0
    root = [1, %arg1]
    : (tensor<3x6xi8>, index) -> tensor<24x6xi8>
  return %0 : tensor<24x6xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @gather_dynamic_root(%arg0: tensor<3x6xi8>, %arg1: index) -> tensor<24x6xi8> {
    %gather = shard.gather %arg0 on @grid0 grid_axes = [0, 2] gather_axis = 0 root = [1, %arg1] : (tensor<3x6xi8>, index) -> tensor<24x6xi8>
    return %gather : tensor<24x6xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<3x6xi8>, index) -> tensor<24x6xi8>, sym_name = "gather_dynamic_root"}> ({
  ^bb0(%arg0: tensor<3x6xi8>, %arg1: index):
    %0 = "shard.gather"(%arg0, %arg1) <{gather_axis = 0 : index, grid = @grid0, grid_axes = array<i16: 0, 2>, root = array<i64: 1, -9223372036854775808>}> : (tensor<3x6xi8>, index) -> tensor<24x6xi8>
    "func.return"(%0) : (tensor<24x6xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
