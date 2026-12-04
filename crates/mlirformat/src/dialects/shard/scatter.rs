#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.scatter`: Scatter over a device grid.
///
/// For each device group defined by `grid_axes`, the input tensor on the `root`
/// device is split along axis `scatter_dim` and distributed across the group.
/// The content of the input on all other (non-root) devices is ignored.
/// The `root` device is defined by its in-group multi-index.
///
/// Example:
/// ```text
/// shard.grid @grid0(shape = 2x2)
/// %1 = shard.scatter %0 on @grid0 grid_axes = [0]
///   scatter_dim = 0
///   root = [1]
///   : (tensor<2x2xi8>) -> tensor<1x2xi8>
/// ```
///
/// Input:
/// ```text
///                           device
///                           (0, 1)
///                              ↓
///                  +-------+-------+  | scatter tensor
/// device (0, 0) -> |  *  * |  *  * |  | axis 0
///                  |  *  * |  *  * |  ↓
///                  +-------+-------+
/// device (1, 0) -> |  1  2 |  5  6 |
///                  |  3  4 |  7  8 |
///                  +-------+-------+
///                             ↑
///                           device
///                           (1, 1)
/// ```
///
/// Result:
/// ```text
///                           device
///                           (0, 1)
///                              ↓
///                  +-------+-------+
/// device (0, 0) -> |  1  2 |  5  6 |
///                  +-------+-------+
/// device (1, 0) -> |  3  4 |  7  8 |
///                  +-------+-------+
///                             ↑
///                           device
///                           (1, 1)
/// ```
#[mlir::op(
    "shard.scatter",
    asm_name = "scatter",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `scatter_dim` `=` $scatter_dim `root` `=` custom<DynamicIndexList>($root_dynamic, $root) attr-dict `:` functional-type($input $root_dynamic, $result)",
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
        "scatter_dim" = C::Index,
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
            Tp::RankedTensor,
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
pub struct ScatterOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(root_dynamic_ty)]
    pub root_dynamic: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub scatter_dim: Attribute<'a>,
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
        accept scatter_upstream {
            input: r#"shard.grid @grid0(shape = 2x4)
func.func @scatter_empty_grid_axes(
    %arg0 : tensor<4xf32>) -> tensor<4xf32> {
  %0 = shard.scatter %arg0 on @grid0
    grid_axes = []
    scatter_dim = 0
    root = []
    : (tensor<4xf32>) -> tensor<4xf32>
  return %0 : tensor<4xf32>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x4)
  func.func @scatter_empty_grid_axes(%arg0: tensor<4xf32>) -> tensor<4xf32> {
    %scatter = shard.scatter %arg0 on @grid0 scatter_dim = 0 root = [] : (tensor<4xf32>) -> tensor<4xf32>
    return %scatter : tensor<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<4xf32>) -> tensor<4xf32>, sym_name = "scatter_empty_grid_axes"}> ({
  ^bb0(%arg0: tensor<4xf32>):
    %0 = "shard.scatter"(%arg0) <{grid = @grid0, grid_axes = array<i16>, root = array<i64>, scatter_dim = 0 : index}> : (tensor<4xf32>) -> tensor<4xf32>
    "func.return"(%0) : (tensor<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scatter_cover_0 {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @scatter_dynamic_root(
    %arg0 : tensor<8xi8>,
    %arg1 : index
    ) -> tensor<1xi8> {
  %0 = shard.scatter %arg0 on @grid0 grid_axes = [0, 2]
    scatter_dim = 0
    root = [1, %arg1]
    : (tensor<8xi8>, index) -> tensor<1xi8>
  return %0 : tensor<1xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @scatter_dynamic_root(%arg0: tensor<8xi8>, %arg1: index) -> tensor<1xi8> {
    %scatter = shard.scatter %arg0 on @grid0 grid_axes = [0, 2] scatter_dim = 0 root = [1, %arg1] : (tensor<8xi8>, index) -> tensor<1xi8>
    return %scatter : tensor<1xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<8xi8>, index) -> tensor<1xi8>, sym_name = "scatter_dynamic_root"}> ({
  ^bb0(%arg0: tensor<8xi8>, %arg1: index):
    %0 = "shard.scatter"(%arg0, %arg1) <{grid = @grid0, grid_axes = array<i16: 0, 2>, root = array<i64: 1, -9223372036854775808>, scatter_dim = 0 : index}> : (tensor<8xi8>, index) -> tensor<1xi8>
    "func.return"(%0) : (tensor<1xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
