#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.all_slice`: All-slice over a device grid.
///
/// Within each device group defined by `grid_axes`, slices the input tensor along
/// the `slice_axis` dimension. It can be viewed as the inverse of an all-gather if
/// the input data is replicated along the `slice_axis`.
/// Each process simply crops its local data to the slice corresponding to its
/// in-group device index.
/// Notice: `AllSliceOp` does not involve any communication between devices and
///         devices within a group may not have replicated input data.
///
/// Example:
/// ```mlir
/// shard.grid @grid0(shape = 2x2)
/// ...
/// %1 = shard.all_slice %0 on @grid0 grid_axes = [1] slice_axis = 1
///   : tensor<2x4xi8> -> tensor<2x2xi8>
/// ```
/// Input:
/// ```text
/// +-------------+
/// |  1  2  5  6 | <- devices (0, 0) and (0, 1)
/// |  3  4  7  8 |
/// +-------------+
/// |  9 10 13 14 | <- devices (1, 0) and (1, 1)
/// | 11 12 15 16 |
/// +-------------+
/// ```
/// Result:
/// ```text
/// slice tensor
/// axis 1
/// ------------>
///                  +-------+-------+
/// device (0, 0) -> |  1  2 |  5  6 | <- device (0, 1)
///                  |  3  4 |  7  8 |
///                  +-------+-------+
/// device (1, 0) -> |  9 10 | 13 14 | <- device (1, 1)
///                  | 11 12 | 15 16 |
///                  +-------+-------+
/// ```
#[mlir::op(
    "shard.all_slice",
    asm_name = "all_slice",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `slice_axis` `=` $slice_axis attr-dict `:` type($input) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultElementType,
        SameOperandsAndResultRank
    ),
    effects(),
    ods(
        "grid" = C::FlatSymbolRef,
        "grid_axes" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: None
        },
        "slice_axis" = C::Index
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
            Tp::Tensor,
            Tp::HasRank,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct AllSliceOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub slice_axis: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept all_slice_accept_0 {
            input: r#"module {
  shard.grid @grid0(shape = 3x4x5)
  func.func @all_slice(%arg0 : tensor<3x5xf32>) -> tensor<3x1xf32> {
    %1 = shard.all_slice %arg0 on @grid0 grid_axes = [2] slice_axis = 1 : tensor<3x5xf32> -> tensor<3x1xf32>
    return %1 : tensor<3x1xf32>
  }
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 3x4x5)
  func.func @all_slice(%arg0: tensor<3x5xf32>) -> tensor<3x1xf32> {
    %all_slice = shard.all_slice %arg0 on @grid0 grid_axes = [2] slice_axis = 1 : tensor<3x5xf32> -> tensor<3x1xf32>
    return %all_slice : tensor<3x1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 3, 4, 5>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<3x5xf32>) -> tensor<3x1xf32>, sym_name = "all_slice"}> ({
  ^bb0(%arg0: tensor<3x5xf32>):
    %0 = "shard.all_slice"(%arg0) <{grid = @grid0, grid_axes = array<i16: 2>, slice_axis = 1 : index}> : (tensor<3x5xf32>) -> tensor<3x1xf32>
    "func.return"(%0) : (tensor<3x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept all_slice_accept_1 {
            input: r#"shard.grid @grid_1d(shape = 2)

func.func @all_slice_op_lowering_of_static_1d_tensor_on_static_1d_grid(
  %arg0: tensor<2xf16>
) -> tensor<1xf16> {
  %0 = shard.all_slice %arg0 on @grid_1d grid_axes = [0] slice_axis = 0 : tensor<2xf16> -> tensor<1xf16>
  return %0 : tensor<1xf16>
}
"#,
            custom: r#"module {
  shard.grid @grid_1d(shape = 2)
  func.func @all_slice_op_lowering_of_static_1d_tensor_on_static_1d_grid(%arg0: tensor<2xf16>) -> tensor<1xf16> {
    %all_slice = shard.all_slice %arg0 on @grid_1d grid_axes = [0] slice_axis = 0 : tensor<2xf16> -> tensor<1xf16>
    return %all_slice : tensor<1xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2>, sym_name = "grid_1d"}> : () -> ()
  "func.func"() <{function_type = (tensor<2xf16>) -> tensor<1xf16>, sym_name = "all_slice_op_lowering_of_static_1d_tensor_on_static_1d_grid"}> ({
  ^bb0(%arg0: tensor<2xf16>):
    %0 = "shard.all_slice"(%arg0) <{grid = @grid_1d, grid_axes = array<i16: 0>, slice_axis = 0 : index}> : (tensor<2xf16>) -> tensor<1xf16>
    "func.return"(%0) : (tensor<1xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept all_slice_accept_2 {
            input: r#"shard.grid @grid_1d(shape = ?)

func.func @all_slice_op_lowering_of_dynamic_1d_tensor_on_dynamic_1d_grid(
  %arg0: tensor<?xf16>
) -> tensor<?xf16> {
  %0 = shard.all_slice %arg0 on @grid_1d grid_axes = [0] slice_axis = 0 : tensor<?xf16> -> tensor<?xf16>
  return %0 : tensor<?xf16>
}
"#,
            custom: r#"module {
  shard.grid @grid_1d(shape = ?)
  func.func @all_slice_op_lowering_of_dynamic_1d_tensor_on_dynamic_1d_grid(%arg0: tensor<?xf16>) -> tensor<?xf16> {
    %all_slice = shard.all_slice %arg0 on @grid_1d grid_axes = [0] slice_axis = 0 : tensor<?xf16> -> tensor<?xf16>
    return %all_slice : tensor<?xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: -9223372036854775808>, sym_name = "grid_1d"}> : () -> ()
  "func.func"() <{function_type = (tensor<?xf16>) -> tensor<?xf16>, sym_name = "all_slice_op_lowering_of_dynamic_1d_tensor_on_dynamic_1d_grid"}> ({
  ^bb0(%arg0: tensor<?xf16>):
    %0 = "shard.all_slice"(%arg0) <{grid = @grid_1d, grid_axes = array<i16: 0>, slice_axis = 0 : index}> : (tensor<?xf16>) -> tensor<?xf16>
    "func.return"(%0) : (tensor<?xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
