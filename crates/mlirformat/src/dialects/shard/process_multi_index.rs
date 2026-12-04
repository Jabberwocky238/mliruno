#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.process_multi_index`: Get the multi index of current device along specified grid axes.
///
/// It is used in the SPMD format of IR.
/// The `axes` mush be non-negative and less than the total number of grid axes.
/// If the axes are empty then get the index along all axes.
#[mlir::op(
    "shard.process_multi_index",
    asm_name = "proc_linear_idx",
    format = "`on` $grid (`axes` `=` $axes^)? attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "grid" = C::FlatSymbolRef,
        "axes" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: None
        }
    ),
    types("result" = Tp::Index)
)]
pub struct ProcessMultiIndexOp<'a> {
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub axes: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept process_multi_index_accept_0 {
            input: r#"shard.grid @grid2d(shape = ?x?)

func.func @multi_index_2d_grid() -> (index, index) {
  %0:2 = shard.process_multi_index on @grid2d : index, index
  return %0#0, %0#1 : index, index
}

func.func @multi_index_2d_grid_single_inner_axis() -> index {
  %0 = shard.process_multi_index on @grid2d axes = [0] : index
  return %0 : index
}
"#,
            custom: r#"module {
  shard.grid @grid2d(shape = ?x?)
  func.func @multi_index_2d_grid() -> (index, index) {
    %proc_linear_idx:2 = shard.process_multi_index on @grid2d : index, index
    return %proc_linear_idx#0, %proc_linear_idx#1 : index, index
  }
  func.func @multi_index_2d_grid_single_inner_axis() -> index {
    %proc_linear_idx = shard.process_multi_index on @grid2d axes = [0] : index
    return %proc_linear_idx : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: -9223372036854775808, -9223372036854775808>, sym_name = "grid2d"}> : () -> ()
  "func.func"() <{function_type = () -> (index, index), sym_name = "multi_index_2d_grid"}> ({
    %1:2 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid2d}> : () -> (index, index)
    "func.return"(%1#0, %1#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "multi_index_2d_grid_single_inner_axis"}> ({
    %0 = "shard.process_multi_index"() <{axes = array<i16: 0>, grid = @grid2d}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept process_multi_index_accept_1 {
            input: r#"module attributes { mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24> } {
  shard.grid @grid0(shape = 3x4x5)
  func.func @process_multi_index() -> (index, index, index) {
    %0:3 = shard.process_multi_index on @grid0 axes = [] : index, index, index
    return %0#0, %0#1, %0#2 : index, index, index
  }

  func.func @process_linear_index() -> index {
    %0 = shard.process_linear_index on @grid0 : index
    return %0 : index
  }
}
"#,
            custom: r#"module attributes {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24 : i64>} {
  shard.grid @grid0(shape = 3x4x5)
  func.func @process_multi_index() -> (index, index, index) {
    %proc_linear_idx:3 = shard.process_multi_index on @grid0 : index, index, index
    return %proc_linear_idx#0, %proc_linear_idx#1, %proc_linear_idx#2 : index, index, index
  }
  func.func @process_linear_index() -> index {
    %proc_linear_idx = shard.process_linear_index on @grid0 : index
    return %proc_linear_idx : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 3, 4, 5>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "process_multi_index"}> ({
    %1:3 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    "func.return"(%1#0, %1#1, %1#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "process_linear_index"}> ({
    %0 = "shard.process_linear_index"() <{grid = @grid0}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24 : i64>} : () -> ()

"#,
        }
        accept process_multi_index_accept_2 {
            input: r#"shard.grid @grid0(shape = 3x4x5)
func.func @process_multi_index() -> (index, index, index) {
  %0:3 = shard.process_multi_index on @grid0 axes = [] : index, index, index
  return %0#0, %0#1, %0#2 : index, index, index
}

func.func @process_multi_index_reorder() -> (index, index) {
  %0:2 = shard.process_multi_index on @grid0 axes = [2, 0] : index, index
  return %0#0, %0#1 : index, index
}

func.func @process_linear_index() -> index {
  %0 = shard.process_linear_index on @grid0 : index
  return %0 : index
}

func.func @neighbors_dim0(%arg0 : tensor<120x120x120xi8>) -> (index, index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  %idx:2 = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [0] : index, index
  return %idx#0, %idx#1 : index, index
}

func.func @neighbors_dim1(%arg0 : tensor<120x120x120xi8>) -> (index, index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  %idx:2 = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [1] : index, index
  return %idx#0, %idx#1 : index, index
}

func.func @neighbors_dim2(%arg0 : tensor<120x120x120xi8>) -> (index, index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  %idx:2 = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [2] : index, index
  return %idx#0, %idx#1 : index, index
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 3x4x5)
  func.func @process_multi_index() -> (index, index, index) {
    %proc_linear_idx:3 = shard.process_multi_index on @grid0 : index, index, index
    return %proc_linear_idx#0, %proc_linear_idx#1, %proc_linear_idx#2 : index, index, index
  }
  func.func @process_multi_index_reorder() -> (index, index) {
    %proc_linear_idx:2 = shard.process_multi_index on @grid0 axes = [2, 0] : index, index
    return %proc_linear_idx#0, %proc_linear_idx#1 : index, index
  }
  func.func @process_linear_index() -> index {
    %proc_linear_idx = shard.process_linear_index on @grid0 : index
    return %proc_linear_idx : index
  }
  func.func @neighbors_dim0(%arg0: tensor<120x120x120xi8>) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %down_linear_idx, %up_linear_idx = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [0] : index, index
    return %down_linear_idx, %up_linear_idx : index, index
  }
  func.func @neighbors_dim1(%arg0: tensor<120x120x120xi8>) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %down_linear_idx, %up_linear_idx = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [1] : index, index
    return %down_linear_idx, %up_linear_idx : index, index
  }
  func.func @neighbors_dim2(%arg0: tensor<120x120x120xi8>) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %down_linear_idx, %up_linear_idx = shard.neighbors_linear_indices on @grid0[%c1, %c0, %c4] split_axes = [2] : index, index
    return %down_linear_idx, %up_linear_idx : index, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 3, 4, 5>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = () -> (index, index, index), sym_name = "process_multi_index"}> ({
    %14:3 = "shard.process_multi_index"() <{axes = array<i16>, grid = @grid0}> : () -> (index, index, index)
    "func.return"(%14#0, %14#1, %14#2) : (index, index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index), sym_name = "process_multi_index_reorder"}> ({
    %13:2 = "shard.process_multi_index"() <{axes = array<i16: 2, 0>, grid = @grid0}> : () -> (index, index)
    "func.return"(%13#0, %13#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> index, sym_name = "process_linear_index"}> ({
    %12 = "shard.process_linear_index"() <{grid = @grid0}> : () -> index
    "func.return"(%12) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<120x120x120xi8>) -> (index, index), sym_name = "neighbors_dim0"}> ({
  ^bb0(%arg2: tensor<120x120x120xi8>):
    %8 = "arith.constant"() <{value = 0 : index}> : () -> index
    %9 = "arith.constant"() <{value = 1 : index}> : () -> index
    %10 = "arith.constant"() <{value = 4 : index}> : () -> index
    %11:2 = "shard.neighbors_linear_indices"(%9, %8, %10) <{grid = @grid0, split_axes = array<i16: 0>}> : (index, index, index) -> (index, index)
    "func.return"(%11#0, %11#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<120x120x120xi8>) -> (index, index), sym_name = "neighbors_dim1"}> ({
  ^bb0(%arg1: tensor<120x120x120xi8>):
    %4 = "arith.constant"() <{value = 0 : index}> : () -> index
    %5 = "arith.constant"() <{value = 1 : index}> : () -> index
    %6 = "arith.constant"() <{value = 4 : index}> : () -> index
    %7:2 = "shard.neighbors_linear_indices"(%5, %4, %6) <{grid = @grid0, split_axes = array<i16: 1>}> : (index, index, index) -> (index, index)
    "func.return"(%7#0, %7#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<120x120x120xi8>) -> (index, index), sym_name = "neighbors_dim2"}> ({
  ^bb0(%arg0: tensor<120x120x120xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 4 : index}> : () -> index
    %3:2 = "shard.neighbors_linear_indices"(%1, %0, %2) <{grid = @grid0, split_axes = array<i16: 2>}> : (index, index, index) -> (index, index)
    "func.return"(%3#0, %3#1) : (index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
