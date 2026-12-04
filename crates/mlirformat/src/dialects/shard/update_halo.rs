#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.update_halo`: Update halo data.
///
/// This operation updates halo regions of shards, e.g. if their sharding
/// specified halos and the actual tensor/memref data might have changed
/// on the remote devices. Changes might be caused by mutating operations
/// and/or if the new halo regions are larger than the existing ones.
///
/// Destination is supposed to be initialized with the local data (not halos).
///
/// Assumes all devices hold tensors with same-sized halo data as specified
/// by `source_halo_sizes/static_source_halo_sizes` and
/// `destination_halo_sizes/static_destination_halo_sizes` in source shard
/// and destination/result shard.
///
/// `split_axes` specifies for each tensor axis along which grid axes its halo
/// data is updated.
#[mlir::op(
    "shard.update_halo",
    format = "$destination `on` $grid `split_axes` `=` $split_axes (`halo_sizes` `=` custom<DynamicIndexList>($halo_sizes, $static_halo_sizes)^)? attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "grid" = C::FlatSymbolRef,
        "static_halo_sizes" = C::DenseArray {
            elem: Elem::Int(64),
            order: None,
            min: None
        }
    ),
    types(
        "destination" = Tp::Or(&[
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Not(&Tp::Token)),
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ]),
            Tp::And(&[
                Tp::Tensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Not(&Tp::Token))
            ])
        ]),
        "halo_sizes" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "result" = Tp::Or(&[
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Not(&Tp::Token)),
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ]),
            Tp::And(&[
                Tp::Tensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Not(&Tp::Token))
            ])
        ])
    ),
    matches("result has same type as destination" = With(
        "result",
        "destination",
        Xf::Same
    ))
)]
pub struct UpdateHaloOp<'a> {
    #[slot(result)]
    pub destination: ValueId,
    #[slot(halo_sizes_ty)]
    pub halo_sizes: Vec<ValueId>,
    pub grid: Attribute<'a>,
    #[attr(dialect = "shard.axisarray")]
    pub split_axes: Attribute<'a>,
    #[attr(dense = "i64", default = "{}")]
    pub static_halo_sizes: Option<Attribute<'a>>,
    #[dtype(is = i64)]
    pub halo_sizes_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept update_halo_accept_0 {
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
        accept update_halo_accept_1 {
            input: r#"module attributes { mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 1> } {
  shard.grid @grid0(shape = 4)
  func.func @update_halo_1d_with_zero (
    %arg0 : memref<120x120x120xi8>) -> memref<120x120x120xi8> {
    %res = shard.update_halo %arg0 on @grid0 split_axes = [[0]] halo_sizes = [2, 0] : memref<120x120x120xi8>
    return %res : memref<120x120x120xi8>
  }
}
"#,
            custom: r#"module attributes {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 1 : i64>} {
  shard.grid @grid0(shape = 4)
  func.func @update_halo_1d_with_zero(%arg0: memref<120x120x120xi8>) -> memref<120x120x120xi8> {
    %0 = shard.update_halo %arg0 on @grid0 split_axes = [[0]] halo_sizes = [2, 0] : memref<120x120x120xi8>
    return %0 : memref<120x120x120xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (memref<120x120x120xi8>) -> memref<120x120x120xi8>, sym_name = "update_halo_1d_with_zero"}> ({
  ^bb0(%arg0: memref<120x120x120xi8>):
    %0 = "shard.update_halo"(%arg0) <{grid = @grid0, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64: 2, 0>}> : (memref<120x120x120xi8>) -> memref<120x120x120xi8>
    "func.return"(%0) : (memref<120x120x120xi8>) -> ()
  }) : () -> ()
}) {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 1 : i64>} : () -> ()

"#,
        }
        accept update_halo_accept_2 {
            input: r#"module attributes { mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24> } {
  shard.grid @grid0(shape = 3x4x5)
  func.func @update_halo_3d(
    %arg0 : memref<120x120x120xi8>) -> memref<120x120x120xi8> {
    %res = shard.update_halo %arg0 on @grid0 split_axes = [[2], [1], [0]] halo_sizes = [1, 2, 3, 4, 5, 6] : memref<120x120x120xi8>
    return %res : memref<120x120x120xi8>
  }

  func.func @update_halo_3d_tensor(
    %arg0 : tensor<120x120x120xi8>) -> tensor<120x120x120xi8> {
    %res = shard.update_halo %arg0 on @grid0 split_axes = [[2], [1], [0]] halo_sizes = [1, 2, 3, 4, 5, 6] : tensor<120x120x120xi8>
    return %res : tensor<120x120x120xi8>
  }
}
"#,
            custom: r#"module attributes {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24 : i64>} {
  shard.grid @grid0(shape = 3x4x5)
  func.func @update_halo_3d(%arg0: memref<120x120x120xi8>) -> memref<120x120x120xi8> {
    %0 = shard.update_halo %arg0 on @grid0 split_axes = [[2], [1], [0]] halo_sizes = [1, 2, 3, 4, 5, 6] : memref<120x120x120xi8>
    return %0 : memref<120x120x120xi8>
  }
  func.func @update_halo_3d_tensor(%arg0: tensor<120x120x120xi8>) -> tensor<120x120x120xi8> {
    %0 = shard.update_halo %arg0 on @grid0 split_axes = [[2], [1], [0]] halo_sizes = [1, 2, 3, 4, 5, 6] : tensor<120x120x120xi8>
    return %0 : tensor<120x120x120xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 3, 4, 5>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (memref<120x120x120xi8>) -> memref<120x120x120xi8>, sym_name = "update_halo_3d"}> ({
  ^bb0(%arg1: memref<120x120x120xi8>):
    %1 = "shard.update_halo"(%arg1) <{grid = @grid0, split_axes = #shard<axisarray[[2], [1], [0]]>, static_halo_sizes = array<i64: 1, 2, 3, 4, 5, 6>}> : (memref<120x120x120xi8>) -> memref<120x120x120xi8>
    "func.return"(%1) : (memref<120x120x120xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<120x120x120xi8>) -> tensor<120x120x120xi8>, sym_name = "update_halo_3d_tensor"}> ({
  ^bb0(%arg0: tensor<120x120x120xi8>):
    %0 = "shard.update_halo"(%arg0) <{grid = @grid0, split_axes = #shard<axisarray[[2], [1], [0]]>, static_halo_sizes = array<i64: 1, 2, 3, 4, 5, 6>}> : (tensor<120x120x120xi8>) -> tensor<120x120x120xi8>
    "func.return"(%0) : (tensor<120x120x120xi8>) -> ()
  }) : () -> ()
}) {mpi.dlti = #dlti.map<"MPI:comm_world_rank" = 24 : i64>} : () -> ()

"#,
        }
        accept update_halo_cover_0 {
            input: r#"shard.grid @grid0(shape = 2x2x4)
func.func @update_halo(
    %arg0 : memref<12x12xi8>) {
  %c2 = arith.constant 2 : i64
  %uh1 = shard.update_halo %arg0 on @grid0 split_axes = [[0]]
    halo_sizes = [2, %c2] : memref<12x12xi8>
  %uh2 = shard.update_halo %uh1 on @grid0 split_axes = [[0], [1]]
    halo_sizes = [2, 2, %c2, 2] : memref<12x12xi8>
  return
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 2x2x4)
  func.func @update_halo(%arg0: memref<12x12xi8>) {
    %c2_i64 = arith.constant 2 : i64
    %0 = shard.update_halo %arg0 on @grid0 split_axes = [[0]] halo_sizes = [2, %c2_i64] : memref<12x12xi8>
    %1 = shard.update_halo %0 on @grid0 split_axes = [[0], [1]] halo_sizes = [2, 2, %c2_i64, 2] : memref<12x12xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 2, 2, 4>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = (memref<12x12xi8>) -> (), sym_name = "update_halo"}> ({
  ^bb0(%arg0: memref<12x12xi8>):
    %0 = "arith.constant"() <{value = 2 : i64}> : () -> i64
    %1 = "shard.update_halo"(%arg0, %0) <{grid = @grid0, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64: 2, -9223372036854775808>}> : (memref<12x12xi8>, i64) -> memref<12x12xi8>
    %2 = "shard.update_halo"(%1, %0) <{grid = @grid0, split_axes = #shard<axisarray[[0], [1]]>, static_halo_sizes = array<i64: 2, 2, -9223372036854775808, 2>}> : (memref<12x12xi8>, i64) -> memref<12x12xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
