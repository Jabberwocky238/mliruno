#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.grid`: Description of a device/process grid.
///
/// The shard.grid operation is a symbol operation that identifies a specific
/// grid. The operation has three attributes:
///
/// 1. `sym_name`: This attribute uniquely identifies the name of the grid.
/// This name serves as a symbolic reference to the grid throughout
/// the MLIR module, allowing for consistent referencing and easier debugging.
///
/// 2. `shape`: This attribute represents the shape of the device grid.
/// It uses the same notation as a tensor shape. Also allowing for dynamic
/// dimensions.
/// This flexibility allows for dynamic device assignment or configurations
/// where the exact number of devices might not be determined during compile
/// time.
/// For example `2x?x4`.
///
/// Example:
/// ```text
/// // A device grid with 3 axes, the total device number is 4 * 8 * 12
/// // The dimension sizes are 4, 8, 12
/// shard.grid @grid0(shape = 4x8x12)
///
/// // A device grid with 2 axes, the total device number is unknown
/// // The first dimension size is 4 and the second is unknown
/// shard.grid @grid1(shape = 4x?)
///
/// // A device grid with 2 axes, the total device number is unknown
/// // The first dimension size is unknown and the second is 4
/// shard.grid @grid2(shape = ?x4)
///
/// // A device grid with 2 axes, the number of devices along both axes
/// // is unknown
/// shard.grid @grid3(shape = ?x?)
/// ```
#[mlir::op(
    "shard.grid",
    format = "$sym_name `(` `shape` `=` custom<DimensionList>($shape) `)` attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "sym_name" = C::Str,
        "shape" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    )
)]
pub struct GridOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(dense = "i64")]
    pub shape: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept grid_accept_0 {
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
        accept grid_accept_1 {
            input: r#"shard.grid @grid0(shape = 3x4x5)
func.func @update_halo_1d_first(
  %arg0 : memref<120x120x120xi8>) -> memref<120x120x120xi8> {
  %res = shard.update_halo %arg0 on @grid0 split_axes = [[0]] halo_sizes = [2, 3] : memref<120x120x120xi8>
  return %res : memref<120x120x120xi8>
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 3x4x5)
  func.func @update_halo_1d_first(%arg0: memref<120x120x120xi8>) -> memref<120x120x120xi8> {
    %0 = shard.update_halo %arg0 on @grid0 split_axes = [[0]] halo_sizes = [2, 3] : memref<120x120x120xi8>
    return %0 : memref<120x120x120xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 3, 4, 5>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (memref<120x120x120xi8>) -> memref<120x120x120xi8>, sym_name = "update_halo_1d_first"}> ({
  ^bb0(%arg0: memref<120x120x120xi8>):
    %0 = "shard.update_halo"(%arg0) <{grid = @grid0, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64: 2, 3>}> : (memref<120x120x120xi8>) -> memref<120x120x120xi8>
    "func.return"(%0) : (memref<120x120x120xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept grid_accept_2 {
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
    }
}

impl<'a> crate::SymbolOpInterface<'a> for GridOp<'a> {}
