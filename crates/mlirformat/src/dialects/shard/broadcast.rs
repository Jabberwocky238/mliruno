#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.broadcast`: Broadcast over a device grid.
///
/// Copies the input tensor on `root` to all devices in each group defined by
/// `grid_axes`. The `root` device is defined by its in-group multi-index.
/// The contents of input tensors on non-root devices are ignored.
///
/// Example:
/// ```text
/// shard.grid @grid0(shape = 2x2)
///
/// %1 = shard.broadcast %0 on @grid0
///   grid_axes = [0]
///   root = [0]
///   : (tensor<2xi8>) -> tensor<2xi8>
/// ```
///
/// Input:
/// ```text
///                  +-------+-------+                   | broadcast
/// device (0, 0) -> |  1  2 |  3  4 | <- device (0, 1)  | along axis 0
///                  +-------+-------+                   ↓
/// device (1, 0) -> |  *  * |  *  * | <- device (1, 1)
///                  +-------+-------+
/// ```
///
/// Output:
/// ```text
///                  +-------+-------+
/// device (0, 0) -> |  1  2 |  3  4 | <- device (0, 1)
///                  +-------+-------+
/// device (1, 0) -> |  1  2 |  3  4 | <- device (1, 1)
///                  +-------+-------+
/// ```
#[mlir::op(
    "shard.broadcast",
    asm_name = "broadcast",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `root` `=` custom<DynamicIndexList>($root_dynamic, $root) attr-dict `:` functional-type($input $root_dynamic, $result)",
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
        "root" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    kinds(results = [K::Tensor]),
    types(
        "input" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "root_dynamic" = Tp::Index,
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    ),
    matches(
        "all of {input, result} have same shape" = Same(
            What::Shape,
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
pub struct BroadcastOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(root_dynamic_ty)]
    pub root_dynamic: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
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
        accept broadcast_upstream {
            input: r#"shard.grid @grid0(shape = 2x4)
func.func @broadcast_empty_grid_axes(
    %arg0 : tensor<4xf32>) -> tensor<4xf32> {
  %0 = shard.broadcast %arg0 on @grid0
    grid_axes = []
    root = []
    : (tensor<4xf32>) -> tensor<4xf32>
  return %0 : tensor<4xf32>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x4)
  func.func @broadcast_empty_grid_axes(%arg0: tensor<4xf32>) -> tensor<4xf32> {
    %broadcast = shard.broadcast %arg0 on @grid0 root = [] : (tensor<4xf32>) -> tensor<4xf32>
    return %broadcast : tensor<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<4xf32>) -> tensor<4xf32>, sym_name = "broadcast_empty_grid_axes"}> ({
  ^bb0(%arg0: tensor<4xf32>):
    %0 = "shard.broadcast"(%arg0) <{grid = @grid0, grid_axes = array<i16>, root = array<i64>}> : (tensor<4xf32>) -> tensor<4xf32>
    "func.return"(%0) : (tensor<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept broadcast_cover_0 {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @broadcast_dynamic_root(
    %arg0 : tensor<3x6xi8>,
    %arg1 : index
    ) -> tensor<3x6xi8> {
  %0 = shard.broadcast %arg0 on @grid0 grid_axes = [0, 2]
    root = [1, %arg1]
    : (tensor<3x6xi8>, index) -> tensor<3x6xi8>
  return %0 : tensor<3x6xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @broadcast_dynamic_root(%arg0: tensor<3x6xi8>, %arg1: index) -> tensor<3x6xi8> {
    %broadcast = shard.broadcast %arg0 on @grid0 grid_axes = [0, 2] root = [1, %arg1] : (tensor<3x6xi8>, index) -> tensor<3x6xi8>
    return %broadcast : tensor<3x6xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<3x6xi8>, index) -> tensor<3x6xi8>, sym_name = "broadcast_dynamic_root"}> ({
  ^bb0(%arg0: tensor<3x6xi8>, %arg1: index):
    %0 = "shard.broadcast"(%arg0, %arg1) <{grid = @grid0, grid_axes = array<i16: 0, 2>, root = array<i64: 1, -9223372036854775808>}> : (tensor<3x6xi8>, index) -> tensor<3x6xi8>
    "func.return"(%0) : (tensor<3x6xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
