#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.reduce`: Reduce over a device grid.
///
/// Reduces the input tensor across all devices within the groups defined by
/// `grid_axes`, using the specified reduction method. The operation performs an
/// element-wise reduction over the tensor slices from all devices in each group.
/// The reduction result will be returned on the `root` device of each group.
/// It is undefined on all other (non-root) devices.
/// The `root` device is defined by its in-group multi-index.
/// The accumulation element type is determined by the result type and does not
/// need to match the input element type. Before performing the reduction, each
/// input element is converted to the result element type.
///
/// Attributes:
/// `reduction`: Indicates the reduction method.
///
/// Example:
/// ```text
/// %1 = shard.reduce %0 on @grid0 grid_axes = [1, 0]
///   reduction = <max> root = [2, 3]
///   : (tensor<3x4xf32>) -> tensor<3x4xf64>
/// ```
#[mlir::op(
    "shard.reduce",
    asm_name = "reduce",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`reduction` `=` $reduction^)? `root` `=` custom<DynamicIndexList>($root_dynamic, $root) attr-dict `:` functional-type($input $root_dynamic, $result)",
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
        "reduction" = C::DialectCases(
            "shard.partial",
            Pick::OneOf(&[
                "sum",
                "max",
                "min",
                "product",
                "average",
                "bitwise_and",
                "bitwise_or",
                "bitwise_xor",
                "generic"
            ])
        ),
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
    matches("all of {input, result} have same shape" = Same(
        What::Shape,
        &[
            "input",
            "result"
        ]
    ))
)]
pub struct ReduceOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(root_dynamic_ty)]
    pub root_dynamic: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(dialect = "shard<partial", default = "sum")]
    pub reduction: Option<Attribute<'a>>,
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
        accept reduce_upstream {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @reduce_static_root(
    %arg0 : tensor<2xi8>) -> tensor<2xi8> {
  %0 = shard.reduce %arg0 on @grid0 grid_axes = [0, 2]
    root = [0, 1]
    : (tensor<2xi8>) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @reduce_static_root(%arg0: tensor<2xi8>) -> tensor<2xi8> {
    %reduce = shard.reduce %arg0 on @grid0 grid_axes = [0, 2] root = [0, 1] : (tensor<2xi8>) -> tensor<2xi8>
    return %reduce : tensor<2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi8>, sym_name = "reduce_static_root"}> ({
  ^bb0(%arg0: tensor<2xi8>):
    %0 = "shard.reduce"(%arg0) <{grid = @grid0, grid_axes = array<i16: 0, 2>, reduction = #shard<partial sum>, root = array<i64: 0, 1>}> : (tensor<2xi8>) -> tensor<2xi8>
    "func.return"(%0) : (tensor<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reduce_cover_0 {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @reduce_dynamic_root(
    %arg0 : tensor<2xi8>,
    %arg1 : index
    ) -> tensor<2xi8> {
  %0 = shard.reduce %arg0 on @grid0 grid_axes = [0, 2]
    root = [1, %arg1]
    : (tensor<2xi8>, index) -> tensor<2xi8>
  return %0 : tensor<2xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @reduce_dynamic_root(%arg0: tensor<2xi8>, %arg1: index) -> tensor<2xi8> {
    %reduce = shard.reduce %arg0 on @grid0 grid_axes = [0, 2] root = [1, %arg1] : (tensor<2xi8>, index) -> tensor<2xi8>
    return %reduce : tensor<2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>, index) -> tensor<2xi8>, sym_name = "reduce_dynamic_root"}> ({
  ^bb0(%arg0: tensor<2xi8>, %arg1: index):
    %0 = "shard.reduce"(%arg0, %arg1) <{grid = @grid0, grid_axes = array<i16: 0, 2>, reduction = #shard<partial sum>, root = array<i64: 1, -9223372036854775808>}> : (tensor<2xi8>, index) -> tensor<2xi8>
    "func.return"(%0) : (tensor<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
