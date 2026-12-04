#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.recv`: Send over a device grid.
///
/// Receive tensor from device `source`, which is defined by its in-group
/// multi-index. The groups are defined by `grid_axes`.
/// The content of input tensor is ignored.
#[mlir::op(
    "shard.recv",
    asm_name = "recv",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`source` `=` custom<DynamicIndexList>($source_dynamic, $source)^)? attr-dict `:` functional-type($input $source_dynamic, $result)",
    results(result),
    ods(
        "grid" = C::FlatSymbolRef,
        "grid_axes" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: None
        },
        "source" = C::DenseArray {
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
        "source_dynamic" = Tp::Index,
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
pub struct RecvOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(source_dynamic_ty)]
    pub source_dynamic: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(dense = "i64")]
    pub source: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    #[dtype(is = index)]
    pub source_dynamic_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept recv_upstream {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @receive_no_source(
    %arg0 : tensor<2xi8>) -> tensor<2xi8> {
  %0 = shard.recv %arg0 on @grid0 grid_axes = [0, 2]
    : (tensor<2xi8>) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @receive_no_source(%arg0: tensor<2xi8>) -> tensor<2xi8> {
    %recv = shard.recv %arg0 on @grid0 grid_axes = [0, 2] : (tensor<2xi8>) -> tensor<2xi8>
    return %recv : tensor<2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi8>, sym_name = "receive_no_source"}> ({
  ^bb0(%arg0: tensor<2xi8>):
    %0 = "shard.recv"(%arg0) <{grid = @grid0, grid_axes = array<i16: 0, 2>}> : (tensor<2xi8>) -> tensor<2xi8>
    "func.return"(%0) : (tensor<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept recv_cover_0 {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @receive_static_source(
    %arg0 : tensor<2xi8>) -> tensor<2xi8> {
  %0 = shard.recv %arg0 on @grid0 grid_axes = [0, 2]
    source = [0, 1]
    : (tensor<2xi8>) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @receive_static_source(%arg0: tensor<2xi8>) -> tensor<2xi8> {
    %recv = shard.recv %arg0 on @grid0 grid_axes = [0, 2] source = [0, 1] : (tensor<2xi8>) -> tensor<2xi8>
    return %recv : tensor<2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi8>, sym_name = "receive_static_source"}> ({
  ^bb0(%arg0: tensor<2xi8>):
    %0 = "shard.recv"(%arg0) <{grid = @grid0, grid_axes = array<i16: 0, 2>, source = array<i64: 0, 1>}> : (tensor<2xi8>) -> tensor<2xi8>
    "func.return"(%0) : (tensor<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept recv_cover_1 {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @receive_dynamic_source(
    %arg0 : tensor<2xi8>,
    %arg1 : index
    ) -> tensor<2xi8> {
  %0 = shard.recv %arg0 on @grid0 grid_axes = [0, 2]
    source = [1, %arg1]
    : (tensor<2xi8>, index) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @receive_dynamic_source(%arg0: tensor<2xi8>, %arg1: index) -> tensor<2xi8> {
    %recv = shard.recv %arg0 on @grid0 grid_axes = [0, 2] source = [1, %arg1] : (tensor<2xi8>, index) -> tensor<2xi8>
    return %recv : tensor<2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>, index) -> tensor<2xi8>, sym_name = "receive_dynamic_source"}> ({
  ^bb0(%arg0: tensor<2xi8>, %arg1: index):
    %0 = "shard.recv"(%arg0, %arg1) <{grid = @grid0, grid_axes = array<i16: 0, 2>, source = array<i64: 1, -9223372036854775808>}> : (tensor<2xi8>, index) -> tensor<2xi8>
    "func.return"(%0) : (tensor<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
