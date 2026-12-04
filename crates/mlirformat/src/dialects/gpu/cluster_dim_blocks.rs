#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::AsmNamed;
use super::*;

///
/// Returns the number of thread blocks in the cluster along
/// the x, y, or z `dimension`.
///
/// Example:
///
/// ```mlir
/// %cDimBlocksX = gpu.cluster_dim_blocks x
/// ```
///
/// If `upper_bound` is set, then executing (a lowering of) this operation in an
/// environment where the thread blocks per cluster  is greater than `upper_bound`
/// causes undefined behavior.
///
/// There is an implicit upper bound of `kMaxClusterDim` (currently 8).
#[mlir::op(
    "gpu.cluster_dim_blocks",
    asm_names = names,
    format = "$dimension (`upper_bound` $upper_bound^)? attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "dimension" = C::DialectCases(
            "gpu.dim",
            Pick::OneOf(&[
                "x",
                "y",
                "z"
            ])
        ),
        "upper_bound" = C::Index
    ),
    kinds(results = [K::Index])
)]
pub struct ClusterDimBlocksOp<'a> {
    #[attr(dialect = "gpu<dim")]
    pub dimension: Attribute<'a>,
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

fn names<'a, O: crate::Registry<'a>>(op: &ClusterDimBlocksOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    index_names(ssa.name(id), crate::Op::prop(op, "dimension").as_ref())
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cluster_dim_blocks_accept_0 {
            input: r#"gpu.module @test_module_cluster_block_ops {
  gpu.func @kernel_with_cluster_size(%arg0: !llvm.ptr) kernel attributes {known_cluster_size = array<i32: 8, 4, 2>} {
    %0 = gpu.cluster_block_id x
    %1 = gpu.cluster_block_id y
    %2 = gpu.cluster_block_id z
    %3 = gpu.cluster_dim_blocks x
    %4 = gpu.cluster_dim_blocks y
    %5 = gpu.cluster_dim_blocks z

    %6 = arith.addi %0, %1 : index
    %7 = arith.addi %6, %2 : index
    %8 = arith.addi %7, %3 : index
    %9 = arith.addi %8, %4 : index
    %10 = arith.addi %9, %5 : index
    %11 = arith.index_cast %10 : index to i64
    llvm.store %11, %arg0 : i64, !llvm.ptr
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module_cluster_block_ops {
    gpu.func @kernel_with_cluster_size(%arg0: !llvm.ptr) kernel attributes {known_cluster_size = array<i32: 8, 4, 2>} {
      %cluster_block_id_x = gpu.cluster_block_id x
      %cluster_block_id_y = gpu.cluster_block_id y
      %cluster_block_id_z = gpu.cluster_block_id z
      %cluster_dim_blocks_x = gpu.cluster_dim_blocks x
      %cluster_dim_blocks_y = gpu.cluster_dim_blocks y
      %cluster_dim_blocks_z = gpu.cluster_dim_blocks z
      %0 = arith.addi %cluster_block_id_x, %cluster_block_id_y : index
      %1 = arith.addi %0, %cluster_block_id_z : index
      %2 = arith.addi %1, %cluster_dim_blocks_x : index
      %3 = arith.addi %2, %cluster_dim_blocks_y : index
      %4 = arith.addi %3, %cluster_dim_blocks_z : index
      %5 = arith.index_cast %4 : index to i64
      llvm.store %5, %arg0 : i64, !llvm.ptr
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module_cluster_block_ops"}> ({
    "gpu.func"() <{function_type = (!llvm.ptr) -> (), kernel, known_cluster_size = array<i32: 8, 4, 2>}> ({
    ^bb0(%arg0: !llvm.ptr):
      %0 = "gpu.cluster_block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.cluster_block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.cluster_block_id"() <{dimension = #gpu<dim z>}> : () -> index
      %3 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim x>}> : () -> index
      %4 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim y>}> : () -> index
      %5 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim z>}> : () -> index
      %6 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %7 = "arith.addi"(%6, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %8 = "arith.addi"(%7, %3) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %9 = "arith.addi"(%8, %4) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %10 = "arith.addi"(%9, %5) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %11 = "arith.index_cast"(%10) : (index) -> i64
      "llvm.store"(%11, %arg0) <{ordering = 0 : i64}> : (i64, !llvm.ptr) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_with_cluster_size"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cluster_dim_blocks_cover_0 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module_cluster_block_ops"}> ({
    "gpu.func"() <{function_type = (!llvm.ptr) -> (), kernel, known_cluster_size = array<i32: 8, 4, 2>}> ({
    ^bb0(%arg0: !llvm.ptr):
      %0 = "gpu.cluster_block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.cluster_block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.cluster_block_id"() <{dimension = #gpu<dim z>}> : () -> index
      %3 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim x>, upper_bound = 0 : index}> : () -> index
      %4 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim y>}> : () -> index
      %5 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim z>}> : () -> index
      %6 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %7 = "arith.addi"(%6, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %8 = "arith.addi"(%7, %3) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %9 = "arith.addi"(%8, %4) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %10 = "arith.addi"(%9, %5) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %11 = "arith.index_cast"(%10) : (index) -> i64
      "llvm.store"(%11, %arg0) <{ordering = 0 : i64}> : (i64, !llvm.ptr) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_with_cluster_size"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @test_module_cluster_block_ops {
    gpu.func @kernel_with_cluster_size(%arg0: !llvm.ptr) kernel attributes {known_cluster_size = array<i32: 8, 4, 2>} {
      %cluster_block_id_x = gpu.cluster_block_id x
      %cluster_block_id_y = gpu.cluster_block_id y
      %cluster_block_id_z = gpu.cluster_block_id z
      %cluster_dim_blocks_x = gpu.cluster_dim_blocks x upper_bound 0
      %cluster_dim_blocks_y = gpu.cluster_dim_blocks y
      %cluster_dim_blocks_z = gpu.cluster_dim_blocks z
      %0 = arith.addi %cluster_block_id_x, %cluster_block_id_y : index
      %1 = arith.addi %0, %cluster_block_id_z : index
      %2 = arith.addi %1, %cluster_dim_blocks_x : index
      %3 = arith.addi %2, %cluster_dim_blocks_y : index
      %4 = arith.addi %3, %cluster_dim_blocks_z : index
      %5 = arith.index_cast %4 : index to i64
      llvm.store %5, %arg0 : i64, !llvm.ptr
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module_cluster_block_ops"}> ({
    "gpu.func"() <{function_type = (!llvm.ptr) -> (), kernel, known_cluster_size = array<i32: 8, 4, 2>}> ({
    ^bb0(%arg0: !llvm.ptr):
      %0 = "gpu.cluster_block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.cluster_block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.cluster_block_id"() <{dimension = #gpu<dim z>}> : () -> index
      %3 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim x>, upper_bound = 0 : index}> : () -> index
      %4 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim y>}> : () -> index
      %5 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim z>}> : () -> index
      %6 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %7 = "arith.addi"(%6, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %8 = "arith.addi"(%7, %3) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %9 = "arith.addi"(%8, %4) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %10 = "arith.addi"(%9, %5) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %11 = "arith.index_cast"(%10) : (index) -> i64
      "llvm.store"(%11, %arg0) <{ordering = 0 : i64}> : (i64, !llvm.ptr) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_with_cluster_size"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
