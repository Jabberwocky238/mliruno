#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.reduce_scatter`: Reduce-scatter over a device grid.
///
/// Reduces the input tensor across all devices within the groups defined by
/// `grid_axes` using the specified reduction method. The reduction is performed
/// element-wise across the tensor pieces from all devices in the group.
/// After reduction, the reduction result is scattered (split and distributed)
/// across the device group along `scatter_dim`.
/// Example:
/// ```text
/// shard.grid @grid0(shape = 2x2)
/// ...
/// %1 = shard.reduce_scatter %0 on @grid0 grid_axes = [1]
///   reduction = <max> scatter_dim = 0
///   : tensor<2x2xf32> -> tensor<1x2xf64>
/// ```
/// Input:
/// ```text
///                           device
///                           (0, 1)
///                              ↓
///                  +-------+-------+  | scatter tensor
/// device (0, 0) -> |  1  2 |  5  6 |  | axis 0
///                  |  3  4 |  7  8 |  ↓
///                  +-------+-------+
/// device (1, 0) -> |  9 10 | 13 14 |
///                  | 11 12 | 15 16 |
///                  +-------+-------+
///                             ↑
///                           device
///                           (1, 1)
/// ```
/// Result:
/// ```text
/// +-------+
/// |  5  6 | <- devices (0, 0)
/// +-------+
/// |  7  8 | <- devices (0, 1)
/// +-------+
/// | 13 14 | <- devices (1, 0)
/// +-------+
/// | 15 16 | <- devices (1, 1)
/// +-------+
/// ```
#[mlir::op(
    "shard.reduce_scatter",
    asm_name = "reduce_scatter",
    format = "$input `on` $grid (`grid_axes` `=` $grid_axes^)? (`reduction` `=` $reduction^)? `scatter_dim` `=` $scatter_dim attr-dict `:` type($input) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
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
        "scatter_dim" = C::Index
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
pub struct ReduceScatterOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub grid_axes: Option<Attribute<'a>>,
    #[attr(dialect = "shard<partial", default = "sum")]
    pub reduction: Option<Attribute<'a>>,
    #[attr(int = "index")]
    pub scatter_dim: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduce_scatter_upstream {
            input: r#"module attributes { mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 7> } {
  shard.grid @grid0(shape = 3x4x5)
  func.func @allreduce_tensor(
    %arg0 : tensor<3x4xf32>) -> tensor<3x4xf32> {
    %0 = shard.all_reduce %arg0 on @grid0 grid_axes = [0, 1] reduction = max : tensor<3x4xf32> -> tensor<3x4xf32>
    return %0 : tensor<3x4xf32>
  }

  func.func @allreduce_memref(
    %arg0 : memref<3x4xf32>) -> memref<3x4xf32> {
    %0 = shard.all_reduce %arg0 on @grid0 grid_axes = [0, 1] reduction = max : memref<3x4xf32> -> memref<3x4xf32>
    return %0 : memref<3x4xf32>
  }

  func.func @allreduce_new_type(
    %arg0 : memref<3x4xf32>) -> memref<3x4xf64> {
    %0 = shard.all_reduce %arg0 on @grid0 grid_axes = [0, 1] reduction = max : memref<3x4xf32> -> memref<3x4xf64>
    return %0 : memref<3x4xf64>
  }

  func.func @reduce_scatter_memref(
    %arg0 : memref<3x4xf32>) -> memref<1x4xf32> {
    %0 = shard.reduce_scatter %arg0 on @grid0 grid_axes = [0] scatter_dim = 0 : memref<3x4xf32> -> memref<1x4xf32>
    return %0 : memref<1x4xf32>
  }

  func.func @reduce_scatter_tensor_dim1(
    %arg0 : tensor<2x12xf32>) -> tensor<2x4xf32> {
    %0 = shard.reduce_scatter %arg0 on @grid0 grid_axes = [0] scatter_dim = 1 : tensor<2x12xf32> -> tensor<2x4xf32>
    return %0 : tensor<2x4xf32>
  }

  func.func @allgather_tensor_0(%arg0 : tensor<3x4xf32>) -> tensor<12x4xf32> {
    %0 = shard.all_gather %arg0 on @grid0 grid_axes = [1] gather_axis = 0 : tensor<3x4xf32> -> tensor<12x4xf32>
    return %0 : tensor<12x4xf32>
  }

  func.func @allgather_tensor(
      %arg0 : tensor<3x4xf32>) -> tensor<3x20xf32> {
    %0 = shard.all_gather %arg0 on @grid0 grid_axes = [2] gather_axis = 1 : tensor<3x4xf32> -> tensor<3x20xf32>
    return %0 : tensor<3x20xf32>
  }

  func.func @allgather_memref(
      %arg0 : memref<3x4xf32>) -> memref<3x20xf32> {
    %0 = shard.all_gather %arg0 on @grid0 grid_axes = [2] gather_axis = 1 : memref<3x4xf32> -> memref<3x20xf32>
    return %0 : memref<3x20xf32>
  }
}
"#,
            custom: r#"module attributes {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 7 : i64>} {
  shard.grid @grid0(shape = 3x4x5)
  func.func @allreduce_tensor(%arg0: tensor<3x4xf32>) -> tensor<3x4xf32> {
    %all_reduce = shard.all_reduce %arg0 on @grid0 grid_axes = [0, 1] reduction = max : tensor<3x4xf32> -> tensor<3x4xf32>
    return %all_reduce : tensor<3x4xf32>
  }
  func.func @allreduce_memref(%arg0: memref<3x4xf32>) -> memref<3x4xf32> {
    %all_reduce = shard.all_reduce %arg0 on @grid0 grid_axes = [0, 1] reduction = max : memref<3x4xf32> -> memref<3x4xf32>
    return %all_reduce : memref<3x4xf32>
  }
  func.func @allreduce_new_type(%arg0: memref<3x4xf32>) -> memref<3x4xf64> {
    %all_reduce = shard.all_reduce %arg0 on @grid0 grid_axes = [0, 1] reduction = max : memref<3x4xf32> -> memref<3x4xf64>
    return %all_reduce : memref<3x4xf64>
  }
  func.func @reduce_scatter_memref(%arg0: memref<3x4xf32>) -> memref<1x4xf32> {
    %reduce_scatter = shard.reduce_scatter %arg0 on @grid0 grid_axes = [0] scatter_dim = 0 : memref<3x4xf32> -> memref<1x4xf32>
    return %reduce_scatter : memref<1x4xf32>
  }
  func.func @reduce_scatter_tensor_dim1(%arg0: tensor<2x12xf32>) -> tensor<2x4xf32> {
    %reduce_scatter = shard.reduce_scatter %arg0 on @grid0 grid_axes = [0] scatter_dim = 1 : tensor<2x12xf32> -> tensor<2x4xf32>
    return %reduce_scatter : tensor<2x4xf32>
  }
  func.func @allgather_tensor_0(%arg0: tensor<3x4xf32>) -> tensor<12x4xf32> {
    %all_gather = shard.all_gather %arg0 on @grid0 grid_axes = [1] gather_axis = 0 : tensor<3x4xf32> -> tensor<12x4xf32>
    return %all_gather : tensor<12x4xf32>
  }
  func.func @allgather_tensor(%arg0: tensor<3x4xf32>) -> tensor<3x20xf32> {
    %all_gather = shard.all_gather %arg0 on @grid0 grid_axes = [2] gather_axis = 1 : tensor<3x4xf32> -> tensor<3x20xf32>
    return %all_gather : tensor<3x20xf32>
  }
  func.func @allgather_memref(%arg0: memref<3x4xf32>) -> memref<3x20xf32> {
    %all_gather = shard.all_gather %arg0 on @grid0 grid_axes = [2] gather_axis = 1 : memref<3x4xf32> -> memref<3x20xf32>
    return %all_gather : memref<3x20xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 3, 4, 5>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<3x4xf32>, sym_name = "allreduce_tensor"}> ({
  ^bb0(%arg7: tensor<3x4xf32>):
    %7 = "shard.all_reduce"(%arg7) <{grid = @grid0, grid_axes = array<i16: 0, 1>, reduction = #shard<partial max>}> : (tensor<3x4xf32>) -> tensor<3x4xf32>
    "func.return"(%7) : (tensor<3x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<3x4xf32>) -> memref<3x4xf32>, sym_name = "allreduce_memref"}> ({
  ^bb0(%arg6: memref<3x4xf32>):
    %6 = "shard.all_reduce"(%arg6) <{grid = @grid0, grid_axes = array<i16: 0, 1>, reduction = #shard<partial max>}> : (memref<3x4xf32>) -> memref<3x4xf32>
    "func.return"(%6) : (memref<3x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<3x4xf32>) -> memref<3x4xf64>, sym_name = "allreduce_new_type"}> ({
  ^bb0(%arg5: memref<3x4xf32>):
    %5 = "shard.all_reduce"(%arg5) <{grid = @grid0, grid_axes = array<i16: 0, 1>, reduction = #shard<partial max>}> : (memref<3x4xf32>) -> memref<3x4xf64>
    "func.return"(%5) : (memref<3x4xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<3x4xf32>) -> memref<1x4xf32>, sym_name = "reduce_scatter_memref"}> ({
  ^bb0(%arg4: memref<3x4xf32>):
    %4 = "shard.reduce_scatter"(%arg4) <{grid = @grid0, grid_axes = array<i16: 0>, reduction = #shard<partial sum>, scatter_dim = 0 : index}> : (memref<3x4xf32>) -> memref<1x4xf32>
    "func.return"(%4) : (memref<1x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x12xf32>) -> tensor<2x4xf32>, sym_name = "reduce_scatter_tensor_dim1"}> ({
  ^bb0(%arg3: tensor<2x12xf32>):
    %3 = "shard.reduce_scatter"(%arg3) <{grid = @grid0, grid_axes = array<i16: 0>, reduction = #shard<partial sum>, scatter_dim = 1 : index}> : (tensor<2x12xf32>) -> tensor<2x4xf32>
    "func.return"(%3) : (tensor<2x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<12x4xf32>, sym_name = "allgather_tensor_0"}> ({
  ^bb0(%arg2: tensor<3x4xf32>):
    %2 = "shard.all_gather"(%arg2) <{gather_axis = 0 : index, grid = @grid0, grid_axes = array<i16: 1>}> : (tensor<3x4xf32>) -> tensor<12x4xf32>
    "func.return"(%2) : (tensor<12x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<3x20xf32>, sym_name = "allgather_tensor"}> ({
  ^bb0(%arg1: tensor<3x4xf32>):
    %1 = "shard.all_gather"(%arg1) <{gather_axis = 1 : index, grid = @grid0, grid_axes = array<i16: 2>}> : (tensor<3x4xf32>) -> tensor<3x20xf32>
    "func.return"(%1) : (tensor<3x20xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<3x4xf32>) -> memref<3x20xf32>, sym_name = "allgather_memref"}> ({
  ^bb0(%arg0: memref<3x4xf32>):
    %0 = "shard.all_gather"(%arg0) <{gather_axis = 1 : index, grid = @grid0, grid_axes = array<i16: 2>}> : (memref<3x4xf32>) -> memref<3x20xf32>
    "func.return"(%0) : (memref<3x20xf32>) -> ()
  }) : () -> ()
}) {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 7 : i64>} : () -> ()

"#,
        }
    }
}
