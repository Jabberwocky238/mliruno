#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.send`: Send over a device grid.
///
/// Send input tensor to device `destination`, which is defined by its in-group
/// multi-index. The groups are defined by `grid_axes`.
#[mlir::op(
    "shard.send",
    asm_name = "send",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `destination` `=` custom<DynamicIndexList>($destination_dynamic, $destination) attr-dict `:` functional-type($input $destination_dynamic, $result)",
    results(result),
    ods(
        "grid" = C::FlatSymbolRef,
        "grid_axes" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: None
        },
        "destination" = C::DenseArray {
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
        "destination_dynamic" = Tp::Index,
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
pub struct SendOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(destination_dynamic_ty)]
    pub destination_dynamic: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(dense = "i64")]
    pub destination: Attribute<'a>,
    pub input_ty: Type<'a>,
    #[dtype(is = index)]
    pub destination_dynamic_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept send_upstream {
            input: r#"shard.grid @grid0(shape = 2x4)
func.func @send_empty_grid_axes(
    %arg0 : tensor<4xf32>) -> tensor<4xf32> {
  %0 = shard.send %arg0 on @grid0
    grid_axes = []
    destination = []
    : (tensor<4xf32>) -> tensor<4xf32>
  return %0 : tensor<4xf32>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x4)
  func.func @send_empty_grid_axes(%arg0: tensor<4xf32>) -> tensor<4xf32> {
    %send = shard.send %arg0 on @grid0 destination = [] : (tensor<4xf32>) -> tensor<4xf32>
    return %send : tensor<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<4xf32>) -> tensor<4xf32>, sym_name = "send_empty_grid_axes"}> ({
  ^bb0(%arg0: tensor<4xf32>):
    %0 = "shard.send"(%arg0) <{destination = array<i64>, grid = @grid0, grid_axes = array<i16>}> : (tensor<4xf32>) -> tensor<4xf32>
    "func.return"(%0) : (tensor<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept send_cover_0 {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @send_dynamic_destination(
    %arg0 : tensor<2xi8>,
    %arg1 : index
    ) -> tensor<2xi8> {
  %0 = shard.send %arg0 on @grid0 grid_axes = [0, 2]
    destination = [1, %arg1]
    : (tensor<2xi8>, index) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @send_dynamic_destination(%arg0: tensor<2xi8>, %arg1: index) -> tensor<2xi8> {
    %send = shard.send %arg0 on @grid0 grid_axes = [0, 2] destination = [1, %arg1] : (tensor<2xi8>, index) -> tensor<2xi8>
    return %send : tensor<2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>, index) -> tensor<2xi8>, sym_name = "send_dynamic_destination"}> ({
  ^bb0(%arg0: tensor<2xi8>, %arg1: index):
    %0 = "shard.send"(%arg0, %arg1) <{destination = array<i64: 1, -9223372036854775808>, grid = @grid0, grid_axes = array<i16: 0, 2>}> : (tensor<2xi8>, index) -> tensor<2xi8>
    "func.return"(%0) : (tensor<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
