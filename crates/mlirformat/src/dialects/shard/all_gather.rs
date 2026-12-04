#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from shard.gen.rs ----

/// `shard.all_gather`: All-gather over a device grid.
///
/// Concatenates all tensor slices from a device group defined by `grid_axes` along
/// the tensor dimension `gather_axis` and replicates the result across all devices
/// in the group.
///
/// Example:
/// ```mlir
/// shard.grid @grid0(shape = 2x2)
/// ...
/// %1 = shard.all_gather %0 on @grid0 grid_axes = [1] gather_axis = 1
///   : tensor<2x2xi8> -> tensor<2x4xi8>
/// ```
/// Input:
/// ```text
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
/// gather tensor
/// axis 1
/// ------------>
/// +-------------+
/// |  1  2  5  6 | <- devices (0, 0) and (0, 1)
/// |  3  4  7  8 |
/// +-------------+
/// |  9 10 13 14 | <- devices (1, 0) and (1, 1)
/// | 11 12 15 16 |
/// +-------------+
/// ```
#[mlir::op(
    "shard.all_gather",
    asm_name = "all_gather",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? `gather_axis` `=` $gather_axis attr-dict `:` type($input) `->` type($result)",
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
        "gather_axis" = C::Index
    ),
    types(
        "input" = Tp::Or(&[
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ])
        ]),
        "result" = Tp::Or(&[
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ])
        ])
    )
)]
pub struct AllGatherOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub gather_axis: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept all_gather_upstream {
            input: r#"shard.grid @grid_1d_4(shape = 4)
func.func @mlp_1dgrid(%arg0: tensor<512x512xf32>, %arg1: tensor<2048x256xf32>, %arg2: tensor<256x2048xf32>) -> tensor<512x2048xf32> attributes {llvm.emit_c_interface} {
  %cst = arith.constant 0.000000e+00 : f32
  %c0 = arith.constant 0 : index
  %all_gather = shard.all_gather %arg0 on @grid_1d_4 grid_axes = [0] gather_axis = 1 : tensor<512x512xf32> -> tensor<512x2048xf32>
  %0 = tensor.empty() : tensor<512x256xf32>
  %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<512x256xf32>) -> tensor<512x256xf32>
  %2 = linalg.matmul ins(%all_gather, %arg1 : tensor<512x2048xf32>, tensor<2048x256xf32>) outs(%1 : tensor<512x256xf32>) -> tensor<512x256xf32>
  %3 = tosa.sigmoid %2 : (tensor<512x256xf32>) -> tensor<512x256xf32>
  %4 = tensor.empty() : tensor<512x2048xf32>
  %5 = linalg.fill ins(%cst : f32) outs(%4 : tensor<512x2048xf32>) -> tensor<512x2048xf32>
  %proc_linear_idx = shard.process_multi_index on @grid_1d_4 axes = [0] : index
  %grid_shape = shard.grid_shape @grid_1d_4 axes = [0] : index
  %6 = arith.cmpi eq, %proc_linear_idx, %c0 : index
  %7 = scf.if %6 -> (tensor<512x2048xf32>) {
    scf.yield %5 : tensor<512x2048xf32>
  } else {
    %9 = tensor.empty() : tensor<512x2048xf32>
    %10 = linalg.fill ins(%cst : f32) outs(%9 : tensor<512x2048xf32>) -> tensor<512x2048xf32>
    scf.yield %10 : tensor<512x2048xf32>
  }
  %8 = linalg.matmul ins(%3, %arg2 : tensor<512x256xf32>, tensor<256x2048xf32>) outs(%7 : tensor<512x2048xf32>) -> tensor<512x2048xf32>
  %all_reduce = shard.all_reduce %8 on @grid_1d_4 grid_axes = [0] : tensor<512x2048xf32> -> tensor<512x2048xf32>
  return %all_reduce : tensor<512x2048xf32>
}
"#,
            custom: r#"module {
  shard.grid @grid_1d_4(shape = 4)
  func.func @mlp_1dgrid(%arg0: tensor<512x512xf32>, %arg1: tensor<2048x256xf32>, %arg2: tensor<256x2048xf32>) -> tensor<512x2048xf32> attributes {llvm.emit_c_interface} {
    %cst = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %all_gather = shard.all_gather %arg0 on @grid_1d_4 grid_axes = [0] gather_axis = 1 : tensor<512x512xf32> -> tensor<512x2048xf32>
    %0 = tensor.empty() : tensor<512x256xf32>
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<512x256xf32>) -> tensor<512x256xf32>
    %2 = linalg.matmul ins(%all_gather, %arg1 : tensor<512x2048xf32>, tensor<2048x256xf32>) outs(%1 : tensor<512x256xf32>) -> tensor<512x256xf32>
    %3 = tosa.sigmoid %2 : (tensor<512x256xf32>) -> tensor<512x256xf32>
    %4 = tensor.empty() : tensor<512x2048xf32>
    %5 = linalg.fill ins(%cst : f32) outs(%4 : tensor<512x2048xf32>) -> tensor<512x2048xf32>
    %proc_linear_idx = shard.process_multi_index on @grid_1d_4 axes = [0] : index
    %grid_shape = shard.grid_shape @grid_1d_4 axes = [0] : index
    %6 = arith.cmpi eq, %proc_linear_idx, %c0 : index
    %7 = scf.if %6 -> (tensor<512x2048xf32>) {
      scf.yield %5 : tensor<512x2048xf32>
    } else {
      %9 = tensor.empty() : tensor<512x2048xf32>
      %10 = linalg.fill ins(%cst : f32) outs(%9 : tensor<512x2048xf32>) -> tensor<512x2048xf32>
      scf.yield %10 : tensor<512x2048xf32>
    }
    %8 = linalg.matmul ins(%3, %arg2 : tensor<512x256xf32>, tensor<256x2048xf32>) outs(%7 : tensor<512x2048xf32>) -> tensor<512x2048xf32>
    %all_reduce = shard.all_reduce %8 on @grid_1d_4 grid_axes = [0] : tensor<512x2048xf32> -> tensor<512x2048xf32>
    return %all_reduce : tensor<512x2048xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 4>, sym_name = "grid_1d_4"}> : () -> ()
  "func.func"() <{function_type = (tensor<512x512xf32>, tensor<2048x256xf32>, tensor<256x2048xf32>) -> tensor<512x2048xf32>, sym_name = "mlp_1dgrid"}> ({
  ^bb0(%arg0: tensor<512x512xf32>, %arg1: tensor<2048x256xf32>, %arg2: tensor<256x2048xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "shard.all_gather"(%arg0) <{gather_axis = 1 : index, grid = @grid_1d_4, grid_axes = array<i16: 0>}> : (tensor<512x512xf32>) -> tensor<512x2048xf32>
    %3 = "tensor.empty"() : () -> tensor<512x256xf32>
    %4 = "linalg.fill"(%0, %3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg13: f32, %arg14: f32):
      "linalg.yield"(%arg13) : (f32) -> ()
    }) : (f32, tensor<512x256xf32>) -> tensor<512x256xf32>
    %5 = "linalg.matmul"(%2, %arg1, %4) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg10: f32, %arg11: f32, %arg12: f32):
      %19 = "arith.mulf"(%arg10, %arg11) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %20 = "arith.addf"(%arg12, %19) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%20) : (f32) -> ()
    }) : (tensor<512x2048xf32>, tensor<2048x256xf32>, tensor<512x256xf32>) -> tensor<512x256xf32>
    %6 = "tosa.sigmoid"(%5) : (tensor<512x256xf32>) -> tensor<512x256xf32>
    %7 = "tensor.empty"() : () -> tensor<512x2048xf32>
    %8 = "linalg.fill"(%0, %7) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg8: f32, %arg9: f32):
      "linalg.yield"(%arg8) : (f32) -> ()
    }) : (f32, tensor<512x2048xf32>) -> tensor<512x2048xf32>
    %9 = "shard.process_multi_index"() <{axes = array<i16: 0>, grid = @grid_1d_4}> : () -> index
    %10 = "shard.grid_shape"() <{axes = array<i16: 0>, grid = @grid_1d_4}> : () -> index
    %11 = "arith.cmpi"(%9, %1) <{predicate = 0 : i64}> : (index, index) -> i1
    %12 = "scf.if"(%11) ({
      "scf.yield"(%8) : (tensor<512x2048xf32>) -> ()
    }, {
      %17 = "tensor.empty"() : () -> tensor<512x2048xf32>
      %18 = "linalg.fill"(%0, %17) <{operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg6: f32, %arg7: f32):
        "linalg.yield"(%arg6) : (f32) -> ()
      }) : (f32, tensor<512x2048xf32>) -> tensor<512x2048xf32>
      "scf.yield"(%18) : (tensor<512x2048xf32>) -> ()
    }) : (i1) -> tensor<512x2048xf32>
    %13 = "linalg.matmul"(%6, %arg2, %12) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %15 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %16 = "arith.addf"(%arg5, %15) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%16) : (f32) -> ()
    }) : (tensor<512x256xf32>, tensor<256x2048xf32>, tensor<512x2048xf32>) -> tensor<512x2048xf32>
    %14 = "shard.all_reduce"(%13) <{grid = @grid_1d_4, grid_axes = array<i16: 0>, reduction = #shard<partial sum>}> : (tensor<512x2048xf32>) -> tensor<512x2048xf32>
    "func.return"(%14) : (tensor<512x2048xf32>) -> ()
  }) {llvm.emit_c_interface} : () -> ()
}) : () -> ()

"#,
        }
    }
}
