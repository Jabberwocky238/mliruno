#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.shift`: Shift over a device grid.
///
/// Within each device group defined by `grid_axes`, shifts input tensors along the
/// device grid's axis `shift_axis` by the specified offset. The `shift_axis` must
/// be one of the `grid_axes`. If the `rotate` attribute is set, the shift is circular.
/// That is, the offset wraps around according to the group size along `shift_axis`.
/// Otherwise, the results on devices without a corresponding source are undefined.
///
/// Example:
/// ```text
/// shard.grid @grid0(shape = 2x4)
/// %1 = shard.shift on @grid0 grid_axes = [1]
///   shift_axis = 1 offset = 2 rotate
///   : tensor<2xi8> -> tensor<2xi8>
/// ```
///
/// Input:
/// ```text
/// grid axis 1
/// ----------->
///
/// +----+----+----+----+
/// |  1 |  2 |  3 |  4 |
/// +----+----+----+----+
/// |  5 |  6 |  7 |  8 |
/// +----+----+----+----+
/// ```
///
/// Result:
/// ```text
/// +----+----+----+----+
/// |  3 |  4 |  1 |  2 |
/// +----+----+----+----+
/// |  7 |  8 |  5 |  6 |
/// +----+----+----+----+
/// ```
#[mlir::op(
    "shard.shift",
    asm_name = "shift",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `shift_axis` `=` $shift_axis `offset` `=` $offset (`rotate` $rotate^)? attr-dict `:` type($input) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultElementType,
        SameOperandsAndResultShape
    ),
    effects(),
    ods(
        "grid" = C::FlatSymbolRef,
        "grid_axes" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: None
        },
        "shift_axis" = C::Index,
        "offset" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "rotate" = C::Unit
    ),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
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
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ShiftOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub shift_axis: Attribute<'a>,
    #[attr(int = "i64")]
    pub offset: Attribute<'a>,
    pub rotate: bool,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shift_upstream {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @shift(
    %arg0 : tensor<2xi8>) -> tensor<2xi8> {
  %0 = shard.shift %arg0 on @grid0 grid_axes = [0, 2]
    shift_axis = 2 offset = -2 rotate
    : tensor<2xi8> -> tensor<2xi8>
  return %0 : tensor<2xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @shift(%arg0: tensor<2xi8>) -> tensor<2xi8> {
    %shift = shard.shift %arg0 on @grid0 grid_axes = [0, 2] shift_axis = 2 offset = -2 rotate : tensor<2xi8> -> tensor<2xi8>
    return %shift : tensor<2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi8>, sym_name = "shift"}> ({
  ^bb0(%arg0: tensor<2xi8>):
    %0 = "shard.shift"(%arg0) <{grid = @grid0, grid_axes = array<i16: 0, 2>, offset = -2 : i64, rotate, shift_axis = 2 : index}> : (tensor<2xi8>) -> tensor<2xi8>
    "func.return"(%0) : (tensor<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shift_cover_0 {
            input: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi8>, sym_name = "shift"}> ({
  ^bb0(%arg0: tensor<2xi8>):
    %0 = "shard.shift"(%arg0) <{grid = @grid0, grid_axes = array<i16: 0, 2>, offset = -2 : i64, shift_axis = 2 : index}> : (tensor<2xi8>) -> tensor<2xi8>
    "func.return"(%0) : (tensor<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @shift(%arg0: tensor<2xi8>) -> tensor<2xi8> {
    %shift = shard.shift %arg0 on @grid0 grid_axes = [0, 2] shift_axis = 2 offset = -2 : tensor<2xi8> -> tensor<2xi8>
    return %shift : tensor<2xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<2xi8>) -> tensor<2xi8>, sym_name = "shift"}> ({
  ^bb0(%arg0: tensor<2xi8>):
    %0 = "shard.shift"(%arg0) <{grid = @grid0, grid_axes = array<i16: 0, 2>, offset = -2 : i64, shift_axis = 2 : index}> : (tensor<2xi8>) -> tensor<2xi8>
    "func.return"(%0) : (tensor<2xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
