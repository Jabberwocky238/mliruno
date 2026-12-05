//! The `acc` dialect, as upstream's `OpenACCOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::Attribute;
use crate::NamedAttr;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::Type;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::Sep;
use crate::RegionId;
use crate::ValueId;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::BlockId;
use mlirformat::Str;

mod _types;
mod atomic_capture;
pub use atomic_capture::*;
mod atomic_read;
pub use atomic_read::*;
mod atomic_update;
pub use atomic_update::*;
mod atomic_write;
pub use atomic_write::*;
mod attach;
pub use attach::*;
mod bounds;
pub use bounds::*;
mod cache;
pub use cache::*;
mod compute_region;
pub use compute_region::*;
mod copyin;
pub use copyin::*;
mod copyout;
pub use copyout::*;
mod create;
pub use create::*;
mod data;
pub use data::*;
mod declare;
pub use declare::*;
mod declare_device_resident;
pub use declare_device_resident::*;
mod declare_enter;
pub use declare_enter::*;
mod declare_exit;
pub use declare_exit::*;
mod declare_link;
pub use declare_link::*;
mod delete;
pub use delete::*;
mod detach;
pub use detach::*;
mod deviceptr;
pub use deviceptr::*;
mod enter_data;
pub use enter_data::*;
mod exit_data;
pub use exit_data::*;
mod firstprivate;
pub use firstprivate::*;
mod firstprivate_map;
pub use firstprivate_map::*;
mod firstprivate_recipe;
pub use firstprivate_recipe::*;
mod get_extent;
pub use get_extent::*;
mod get_lowerbound;
pub use get_lowerbound::*;
mod get_stride;
pub use get_stride::*;
mod get_upperbound;
pub use get_upperbound::*;
mod getdeviceptr;
pub use getdeviceptr::*;
mod global_ctor;
pub use global_ctor::*;
mod global_dtor;
pub use global_dtor::*;
mod gpu_shared_memory;
pub use gpu_shared_memory::*;
mod host_data;
pub use host_data::*;
mod init;
pub use init::*;
mod kernel_environment;
pub use kernel_environment::*;
mod kernels;
pub use kernels::*;
mod r#loop;
pub use r#loop::*;
mod nocreate;
pub use nocreate::*;
mod on_device;
pub use on_device::*;
mod par_width;
pub use par_width::*;
mod parallel;
pub use parallel::*;
mod predicate_region;
pub use predicate_region::*;
mod present;
pub use present::*;
mod private;
pub use private::*;
mod private_local;
pub use private_local::*;
mod private_recipe;
pub use private_recipe::*;
mod privatize;
pub use privatize::*;
mod reduction;
pub use reduction::*;
mod reduction_accumulate;
pub use reduction_accumulate::*;
mod reduction_accumulate_array;
pub use reduction_accumulate_array::*;
mod reduction_combine;
pub use reduction_combine::*;
mod reduction_combine_region;
pub use reduction_combine_region::*;
mod reduction_init;
pub use reduction_init::*;
mod reduction_recipe;
pub use reduction_recipe::*;
mod routine;
pub use routine::*;
mod serial;
pub use serial::*;
mod set;
pub use set::*;
mod shutdown;
pub use shutdown::*;
mod terminator;
pub use terminator::*;
mod unwrap_private;
pub use unwrap_private::*;
mod update;
pub use update::*;
mod update_device;
pub use update_device::*;
mod update_host;
pub use update_host::*;
mod use_device;
pub use use_device::*;
mod wait;
pub use wait::*;
mod r#yield;
pub use r#yield::*;

/// The `acc` dialect.
#[mlir::dialect(
    "acc",
    ops = [
        AtomicCaptureOp<'a>,
        AtomicReadOp<'a>,
        AtomicUpdateOp<'a>,
        AtomicWriteOp<'a>,
        AttachOp<'a>,
        CacheOp<'a>,
        crate::dialects::acc::ComputeRegionOp<'a>,
        CopyinOp<'a>,
        CopyoutOp<'a>,
        CreateOp<'a>,
        DataBoundsOp<'a>,
        DataOp<'a>,
        DeclareDeviceResidentOp<'a>,
        DeclareEnterOp<'a>,
        DeclareExitOp<'a>,
        DeclareLinkOp<'a>,
        DeclareOp<'a>,
        DeleteOp<'a>,
        DetachOp<'a>,
        DevicePtrOp<'a>,
        EnterDataOp<'a>,
        ExitDataOp<'a>,
        FirstprivateMapInitialOp<'a>,
        FirstprivateOp<'a>,
        FirstprivateRecipeOp<'a>,
        GPUSharedMemoryOp<'a>,
        GetDevicePtrOp<'a>,
        GetExtentOp<'a>,
        GetLowerboundOp<'a>,
        GetStrideOp<'a>,
        GetUpperboundOp<'a>,
        GlobalConstructorOp<'a>,
        GlobalDestructorOp<'a>,
        HostDataOp<'a>,
        InitOp<'a>,
        KernelEnvironmentOp<'a>,
        KernelsOp<'a>,
        LoopOp<'a>,
        NoCreateOp<'a>,
        OnDeviceOp<'a>,
        ParWidthOp<'a>,
        ParallelOp<'a>,
        PredicateRegionOp<'a>,
        PresentOp<'a>,
        PrivateLocalOp<'a>,
        PrivateOp<'a>,
        PrivateRecipeOp<'a>,
        PrivatizeOp<'a>,
        ReductionAccumulateArrayOp<'a>,
        ReductionAccumulateOp<'a>,
        ReductionCombineOp<'a>,
        ReductionCombineRegionOp<'a>,
        ReductionInitOp<'a>,
        ReductionOp<'a>,
        ReductionRecipeOp<'a>,
        RoutineOp<'a>,
        SerialOp<'a>,
        SetOp<'a>,
        ShutdownOp<'a>,
        TerminatorOp<'a>,
        UnwrapPrivateOp<'a>,
        UpdateDeviceOp<'a>,
        UpdateHostOp<'a>,
        UpdateOp<'a>,
        UseDeviceOp<'a>,
        WaitOp<'a>,
        YieldOp<'a>
    ],
    interfaces = [
        SymbolOpInterface(
            FirstprivateRecipeOp,
            GlobalConstructorOp,
            GlobalDestructorOp,
            PrivateRecipeOp,
            ReductionRecipeOp,
            RoutineOp
        )
    ],
    verifier
)]
pub enum AccDialect<'a> {}

// the dialect's verification rules (registered with the dialect by MlirOpt::upstream)

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept acc_combined_0 {
            input: r#"llvm.mlir.global external @globalvar() { acc.declare = #acc.declare<dataClause = acc_create> } : i32 {
  %0 = llvm.mlir.constant(0 : i32) : i32
  llvm.return %0 : i32
}

acc.global_ctor @acc_constructor {
  %0 = llvm.mlir.addressof @globalvar { acc.declare = #acc.declare<dataClause = acc_create> } : !llvm.ptr
  %1 = acc.create varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr
  acc.declare_enter dataOperands(%1 : !llvm.ptr)
  acc.terminator
}

acc.global_dtor @acc_destructor {
  %0 = llvm.mlir.addressof @globalvar { acc.declare = #acc.declare<dataClause = acc_create> } : !llvm.ptr
  %1 = acc.getdeviceptr varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr {dataClause = #acc<data_clause acc_create>}
  acc.declare_exit dataOperands(%1 : !llvm.ptr)
  acc.delete accPtr(%1 : !llvm.ptr)
  acc.terminator
}
"#,
            custom: r#"module {
  llvm.mlir.global external @globalvar() {acc.declare = #acc.declare<dataClause = acc_create>, addr_space = 0 : i32} : i32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    llvm.return %0 : i32
  }
  acc.global_ctor @acc_constructor {
    %0 = llvm.mlir.addressof @globalvar {acc.declare = #acc.declare<dataClause = acc_create>} : !llvm.ptr
    %1 = acc.create varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr
    %2 = acc.declare_enter dataOperands(%1 : !llvm.ptr)
    acc.terminator
  }
  acc.global_dtor @acc_destructor {
    %0 = llvm.mlir.addressof @globalvar {acc.declare = #acc.declare<dataClause = acc_create>} : !llvm.ptr
    %1 = acc.getdeviceptr varPtr(%0 : !llvm.ptr) varType(i32) -> !llvm.ptr {dataClause = #acc<data_clause acc_create>}
    acc.declare_exit dataOperands(%1 : !llvm.ptr)
    acc.delete accPtr(%1 : !llvm.ptr)
    acc.terminator
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "globalvar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %5 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "llvm.return"(%5) : (i32) -> ()
  }) {acc.declare = #acc.declare<dataClause = acc_create>} : () -> ()
  "acc.global_ctor"() <{sym_name = "acc_constructor"}> ({
    %2 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %3 = "acc.create"(%2) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    %4 = "acc.declare_enter"(%3) : (!llvm.ptr) -> !acc.declare_token
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.global_dtor"() <{sym_name = "acc_destructor"}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %1 = "acc.getdeviceptr"(%0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    "acc.declare_exit"(%1) <{operandSegmentSizes = array<i32: 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_combined_1 {
            input: r#"func.func @privatize_inside_compute_region(%data : memref<64xf32>) {
  %copy = acc.copyin varPtr(%data : memref<64xf32>) -> memref<64xf32>
  acc.kernel_environment dataOperands(%copy : memref<64xf32>) {
    %c64_kw = arith.constant 64 : index
    %w = acc.par_width %c64_kw {par_dim = #acc.par_dim<thread_x>}
    acc.compute_region launch(%lw = %w) ins(%d = %copy) : (memref<64xf32>) {
      %priv = acc.privatize [#acc<par_dims[thread_x]>] : () -> !acc.private_type<memref<f32>>
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %ub = arith.constant 64 : index
      scf.parallel (%iv) = (%c0) to (%ub) step (%c1) {
        %acc = acc.private_local %priv : (!acc.private_type<memref<f32>>) -> memref<f32>
        %v = memref.load %d[%iv] : memref<64xf32>
        memref.store %v, %acc[] : memref<f32>
        scf.reduce
      } {acc.par_dims = #acc<par_dims[thread_x]>}
      acc.yield
    } {origin = "acc.parallel"}
  }
  acc.delete accPtr(%copy : memref<64xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @privatize_inside_compute_region(%arg0: memref<64xf32>) {
    %0 = acc.copyin varPtr(%arg0 : memref<64xf32>) -> memref<64xf32>
    acc.kernel_environment dataOperands(%0 : memref<64xf32>) {
      %c64 = arith.constant 64 : index
      %1 = acc.par_width %c64 {par_dim = #acc.par_dim<thread_x>}
      acc.compute_region launch(%arg1 = %1) ins(%arg2 = %0) : (memref<64xf32>) {
        %2 = acc.privatize [#acc<par_dims[thread_x]>] : () -> !acc.private_type<memref<f32>>
        %c0 = arith.constant 0 : index
        %c1 = arith.constant 1 : index
        %c64_0 = arith.constant 64 : index
        scf.parallel (%arg3) = (%c0) to (%c64_0) step (%c1) {
          %3 = acc.private_local %2 : (!acc.private_type<memref<f32>>) -> memref<f32>
          %4 = memref.load %arg2[%arg3] : memref<64xf32>
          memref.store %4, %3[] : memref<f32>
          scf.reduce 
        } {acc.par_dims = #acc<par_dims[thread_x]>}
        acc.yield
      } {origin = "acc.parallel"}
    }
    acc.delete accPtr(%0 : memref<64xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64xf32>) -> (), sym_name = "privatize_inside_compute_region"}> ({
  ^bb0(%arg0: memref<64xf32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<64xf32>) -> memref<64xf32>
    "acc.kernel_environment"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>}> ({
      %1 = "arith.constant"() <{value = 64 : index}> : () -> index
      %2 = "acc.par_width"(%1) <{par_dim = #acc.par_dim<thread_x>}> : (index) -> index
      "acc.compute_region"(%2, %0) <{operandSegmentSizes = array<i32: 1, 1, 0>, origin = "acc.parallel"}> ({
      ^bb0(%arg1: index, %arg2: memref<64xf32>):
        %3 = "acc.privatize"() <{par_dims = #acc<par_dims[thread_x]>}> : () -> !acc.private_type<memref<f32>>
        %4 = "arith.constant"() <{value = 0 : index}> : () -> index
        %5 = "arith.constant"() <{value = 1 : index}> : () -> index
        %6 = "arith.constant"() <{value = 64 : index}> : () -> index
        "scf.parallel"(%4, %6, %5) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        ^bb0(%arg3: index):
          %7 = "acc.private_local"(%3) : (!acc.private_type<memref<f32>>) -> memref<f32>
          %8 = "memref.load"(%arg2, %arg3) : (memref<64xf32>, index) -> f32
          "memref.store"(%8, %7) : (f32, memref<f32>) -> ()
          "scf.reduce"() : () -> ()
        }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index) -> ()
        "acc.yield"() : () -> ()
      }) : (index, memref<64xf32>) -> ()
    }) : (memref<64xf32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_combined_2 {
            input: r#"acc.private.recipe @privatization_memref_i32 : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %0 = memref.alloca() : memref<i32>
  acc.yield %0 : memref<i32>
}

func.func @kpriv_(%arg0: memref<i32>, %arg1: memref<32xi32>) {
  %c1 = arith.constant 1 : index
  %c32 = arith.constant 32 : index
  %iv_alloc = memref.alloca() : memref<i32>
  %start = memref.load %arg0[] : memref<i32>
  memref.store %start, %iv_alloc[] : memref<i32>
  %copy = acc.copyin varPtr(%arg1 : memref<32xi32>) -> memref<32xi32> {dataClause = #acc<data_clause acc_copy>, implicit = true, name = "a"}
  %priv = acc.private varPtr(%iv_alloc : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32> {implicit = true, name = "s"}
  acc.kernels dataOperands(%copy : memref<32xi32>) private(%priv : memref<i32>) {
    acc.loop control(%arg2 : index) = (%c1 : index) to (%c32 : index) step (%c1 : index) {
      %iv = arith.index_cast %arg2 : index to i32
      memref.store %iv, %iv_alloc[] : memref<i32>
      %s_val = memref.load %priv[] : memref<i32>
      memref.store %s_val, %copy[%arg2] : memref<32xi32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
    acc.terminator
  }
  acc.copyout accPtr(%copy : memref<32xi32>) to varPtr(%arg1 : memref<32xi32>) {dataClause = #acc<data_clause acc_copy>, implicit = true, name = "a"}
  return
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  }
  func.func @kpriv_(%arg0: memref<i32>, %arg1: memref<32xi32>) {
    %c1 = arith.constant 1 : index
    %c32 = arith.constant 32 : index
    %alloca = memref.alloca() : memref<i32>
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %alloca[] : memref<i32>
    %1 = acc.copyin varPtr(%arg1 : memref<32xi32>) -> memref<32xi32> {dataClause = #acc<data_clause acc_copy>, implicit = true, name = "a"}
    %2 = acc.private varPtr(%alloca : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32> {implicit = true, name = "s"}
    acc.kernels dataOperands(%1 : memref<32xi32>) private(%2 : memref<i32>) {
      acc.loop control(%arg2 : index) = (%c1 : index) to (%c32 : index)  step (%c1 : index) {
        %3 = arith.index_cast %arg2 : index to i32
        memref.store %3, %alloca[] : memref<i32>
        %4 = memref.load %2[] : memref<i32>
        memref.store %4, %1[%arg2] : memref<32xi32>
        acc.yield
      } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
      acc.terminator
    }
    acc.copyout accPtr(%1 : memref<32xi32>) to varPtr(%arg1 : memref<32xi32>) {dataClause = #acc<data_clause acc_copy>, implicit = true, name = "a"}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg3: memref<i32>):
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<32xi32>) -> (), sym_name = "kpriv_"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<32xi32>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 32 : index}> : () -> index
    %2 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    %3 = "memref.load"(%arg0) : (memref<i32>) -> i32
    "memref.store"(%3, %2) : (i32, memref<i32>) -> ()
    %4 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copy>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "a", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<32xi32>) -> memref<32xi32>
    %5 = "acc.private"(%2) <{dataClause = #acc<data_clause acc_private>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "s", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.kernels"(%5, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1>}> ({
      "acc.loop"(%0, %1, %0) <{inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg2: index):
        %6 = "arith.index_cast"(%arg2) : (index) -> i32
        "memref.store"(%6, %2) : (i32, memref<i32>) -> ()
        %7 = "memref.load"(%5) : (memref<i32>) -> i32
        "memref.store"(%7, %4, %arg2) : (i32, memref<32xi32>, index) -> ()
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<i32>, memref<32xi32>) -> ()
    "acc.copyout"(%4, %arg1) <{dataClause = #acc<data_clause acc_copy>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "a", operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<32xi32>, memref<32xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_0 {
            input: r#"//===----------------------------------------------------------------------===//
// Data entry ops - replaced with var (host fallback)
//===----------------------------------------------------------------------===//

acc.routine @acc_routine_create func(@create) seq
func.func @create(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_create]>} {
  %c0 = arith.constant 0 : i32
  %0 = acc.create varPtr(%arg0 : memref<i32>) -> memref<i32>
  memref.store %c0, %0[] : memref<i32>
  return
}

acc.routine @acc_routine_copyin func(@copyin) seq
func.func @copyin(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_copyin]>} {
  %c0 = arith.constant 0 : i32
  %0 = acc.copyin varPtr(%arg0 : memref<i32>) -> memref<i32>
  memref.store %c0, %0[] : memref<i32>
  return
}

acc.routine @acc_routine_present func(@present) seq
func.func @present(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_present]>} {
  %c0 = arith.constant 0 : i32
  %0 = acc.present varPtr(%arg0 : memref<i32>) -> memref<i32>
  memref.store %c0, %0[] : memref<i32>
  return
}

//===----------------------------------------------------------------------===//
// Data exit ops - erased (host fallback)
//===----------------------------------------------------------------------===//

acc.routine @acc_routine_copyout func(@copyout) seq
func.func @copyout(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_copyout]>} {
  %0 = acc.copyin varPtr(%arg0 : memref<i32>) -> memref<i32>
  acc.copyout accPtr(%0 : memref<i32>) to varPtr(%arg0 : memref<i32>)
  return
}

acc.routine @acc_routine_delete func(@delete) seq
func.func @delete(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_delete]>} {
  %0 = acc.create varPtr(%arg0 : memref<i32>) -> memref<i32>
  acc.delete accPtr(%0 : memref<i32>)
  return
}

//===----------------------------------------------------------------------===//
// Runtime operations - erased (host fallback)
//===----------------------------------------------------------------------===//

acc.routine @acc_routine_init func(@init_op) seq
func.func @init_op() attributes {acc.routine_info = #acc.routine_info<[@acc_routine_init]>} {
  acc.init
  return
}

acc.routine @acc_routine_shutdown func(@shutdown_op) seq
func.func @shutdown_op() attributes {acc.routine_info = #acc.routine_info<[@acc_routine_shutdown]>} {
  acc.shutdown
  return
}

acc.routine @acc_routine_wait func(@wait_op) seq
func.func @wait_op() attributes {acc.routine_info = #acc.routine_info<[@acc_routine_wait]>} {
  acc.wait
  return
}

//===----------------------------------------------------------------------===//
// Structured data and compute constructs - unwrap regions (host fallback)
//===----------------------------------------------------------------------===//

acc.routine @acc_routine_data func(@data_construct) seq
func.func @data_construct(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_data]>} {
  %0 = acc.create varPtr(%arg0 : memref<i32>) -> memref<i32>
  acc.data dataOperands(%0 : memref<i32>) {
    %c42 = arith.constant 42 : i32
    memref.store %c42, %arg0[] : memref<i32>
    acc.terminator
  }
  return
}

acc.routine @acc_routine_parallel func(@parallel_construct) seq
func.func @parallel_construct(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_parallel]>} {
  acc.parallel {
    %c44 = arith.constant 44 : i32
    memref.store %c44, %arg0[] : memref<i32>
    acc.yield
  }
  return
}

acc.routine @acc_routine_serial func(@serial_construct) seq
func.func @serial_construct(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_serial]>} {
  acc.serial {
    %c45 = arith.constant 45 : i32
    memref.store %c45, %arg0[] : memref<i32>
    acc.yield
  }
  return
}

acc.routine @acc_routine_kernels func(@kernels_construct) seq
func.func @kernels_construct(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_kernels]>} {
  acc.kernels {
    %c46 = arith.constant 46 : i32
    memref.store %c46, %arg0[] : memref<i32>
    acc.terminator
  }
  return
}

//===----------------------------------------------------------------------===//
// Declare enter/exit - erased (host fallback)
//===----------------------------------------------------------------------===//

acc.routine @acc_routine_declare func(@declare_enter_exit) seq
func.func @declare_enter_exit(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_declare]>} {
  %0 = acc.create varPtr(%arg0 : memref<i32>) -> memref<i32>
  %token = acc.declare_enter dataOperands(%0 : memref<i32>)
  acc.declare_exit token(%token) dataOperands(%0 : memref<i32>)
  return
}

//===----------------------------------------------------------------------===//
// Atomic operations (host fallback)
//===----------------------------------------------------------------------===//

acc.routine @acc_routine_atomic_read func(@atomic_read) seq
func.func @atomic_read(%src : memref<f64>, %dst : memref<f64>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_read]>} {
  acc.atomic.read %dst = %src : memref<f64>, memref<f64>, f64
  return
}

acc.routine @acc_routine_atomic_write func(@atomic_write) seq
func.func @atomic_write(%addr : memref<f64>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_write]>} {
  %val = arith.constant 5.0e-01 : f64
  acc.atomic.write %addr = %val : memref<f64>, f64
  return
}

acc.routine @acc_routine_atomic_update func(@atomic_update) seq
func.func @atomic_update(%x : memref<f64>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_update]>} {
  %a = arith.constant 5.0e-01 : f64
  acc.parallel {
    acc.atomic.update %x : memref<f64> {
    ^bb0(%arg0: f64):
      %c = arith.cmpf ogt, %a, %arg0 fastmath<contract> : f64
      %r = arith.select %c, %a, %arg0 : f64
      acc.yield %r : f64
    }
    acc.terminator
  }
  return
}

acc.routine @acc_routine_atomic_capture func(@atomic_capture) seq
func.func @atomic_capture(%x : memref<f64>, %dst : memref<f64>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_capture]>} {
  %a = arith.constant 5.0e-01 : f64
  acc.parallel {
    acc.atomic.capture {
      acc.atomic.update %x : memref<f64> {
      ^bb0(%arg0: f64):
        %c = arith.cmpf ogt, %a, %arg0 fastmath<contract> : f64
        %r = arith.select %c, %a, %arg0 : f64
        acc.yield %r : f64
      }
      acc.atomic.read %dst = %x : memref<f64>, memref<f64>, f64
      acc.terminator
    }
    acc.terminator
  }
  return
}
"#,
            custom: r#"module {
  acc.routine @acc_routine_create func(@create) seq 
  func.func @create(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_create]>} {
    %c0_i32 = arith.constant 0 : i32
    %0 = acc.create varPtr(%arg0 : memref<i32>) -> memref<i32>
    memref.store %c0_i32, %0[] : memref<i32>
    return
  }
  acc.routine @acc_routine_copyin func(@copyin) seq 
  func.func @copyin(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_copyin]>} {
    %c0_i32 = arith.constant 0 : i32
    %0 = acc.copyin varPtr(%arg0 : memref<i32>) -> memref<i32>
    memref.store %c0_i32, %0[] : memref<i32>
    return
  }
  acc.routine @acc_routine_present func(@present) seq 
  func.func @present(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_present]>} {
    %c0_i32 = arith.constant 0 : i32
    %0 = acc.present varPtr(%arg0 : memref<i32>) -> memref<i32>
    memref.store %c0_i32, %0[] : memref<i32>
    return
  }
  acc.routine @acc_routine_copyout func(@copyout) seq 
  func.func @copyout(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_copyout]>} {
    %0 = acc.copyin varPtr(%arg0 : memref<i32>) -> memref<i32>
    acc.copyout accPtr(%0 : memref<i32>) to varPtr(%arg0 : memref<i32>)
    return
  }
  acc.routine @acc_routine_delete func(@delete) seq 
  func.func @delete(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_delete]>} {
    %0 = acc.create varPtr(%arg0 : memref<i32>) -> memref<i32>
    acc.delete accPtr(%0 : memref<i32>)
    return
  }
  acc.routine @acc_routine_init func(@init_op) seq 
  func.func @init_op() attributes {acc.routine_info = #acc.routine_info<[@acc_routine_init]>} {
    acc.init
    return
  }
  acc.routine @acc_routine_shutdown func(@shutdown_op) seq 
  func.func @shutdown_op() attributes {acc.routine_info = #acc.routine_info<[@acc_routine_shutdown]>} {
    acc.shutdown
    return
  }
  acc.routine @acc_routine_wait func(@wait_op) seq 
  func.func @wait_op() attributes {acc.routine_info = #acc.routine_info<[@acc_routine_wait]>} {
    acc.wait
    return
  }
  acc.routine @acc_routine_data func(@data_construct) seq 
  func.func @data_construct(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_data]>} {
    %0 = acc.create varPtr(%arg0 : memref<i32>) -> memref<i32>
    acc.data dataOperands(%0 : memref<i32>) {
      %c42_i32 = arith.constant 42 : i32
      memref.store %c42_i32, %arg0[] : memref<i32>
      acc.terminator
    }
    return
  }
  acc.routine @acc_routine_parallel func(@parallel_construct) seq 
  func.func @parallel_construct(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_parallel]>} {
    acc.parallel {
      %c44_i32 = arith.constant 44 : i32
      memref.store %c44_i32, %arg0[] : memref<i32>
      acc.yield
    }
    return
  }
  acc.routine @acc_routine_serial func(@serial_construct) seq 
  func.func @serial_construct(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_serial]>} {
    acc.serial {
      %c45_i32 = arith.constant 45 : i32
      memref.store %c45_i32, %arg0[] : memref<i32>
      acc.yield
    }
    return
  }
  acc.routine @acc_routine_kernels func(@kernels_construct) seq 
  func.func @kernels_construct(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_kernels]>} {
    acc.kernels {
      %c46_i32 = arith.constant 46 : i32
      memref.store %c46_i32, %arg0[] : memref<i32>
      acc.terminator
    }
    return
  }
  acc.routine @acc_routine_declare func(@declare_enter_exit) seq 
  func.func @declare_enter_exit(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_declare]>} {
    %0 = acc.create varPtr(%arg0 : memref<i32>) -> memref<i32>
    %1 = acc.declare_enter dataOperands(%0 : memref<i32>)
    acc.declare_exit token(%1) dataOperands(%0 : memref<i32>)
    return
  }
  acc.routine @acc_routine_atomic_read func(@atomic_read) seq 
  func.func @atomic_read(%arg0: memref<f64>, %arg1: memref<f64>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_read]>} {
    acc.atomic.read %arg1 = %arg0 : memref<f64>, memref<f64>, f64
    return
  }
  acc.routine @acc_routine_atomic_write func(@atomic_write) seq 
  func.func @atomic_write(%arg0: memref<f64>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_write]>} {
    %cst = arith.constant 5.000000e-01 : f64
    acc.atomic.write %arg0 = %cst : memref<f64>, f64
    return
  }
  acc.routine @acc_routine_atomic_update func(@atomic_update) seq 
  func.func @atomic_update(%arg0: memref<f64>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_update]>} {
    %cst = arith.constant 5.000000e-01 : f64
    acc.parallel {
      acc.atomic.update %arg0 : memref<f64> {
      ^bb0(%arg1: f64):
        %0 = arith.cmpf ogt, %cst, %arg1 fastmath<contract> : f64
        %1 = arith.select %0, %cst, %arg1 : f64
        acc.yield %1 : f64
      }
      acc.terminator
    }
    return
  }
  acc.routine @acc_routine_atomic_capture func(@atomic_capture) seq 
  func.func @atomic_capture(%arg0: memref<f64>, %arg1: memref<f64>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_capture]>} {
    %cst = arith.constant 5.000000e-01 : f64
    acc.parallel {
      acc.atomic.capture {
        acc.atomic.update %arg0 : memref<f64> {
        ^bb0(%arg2: f64):
          %0 = arith.cmpf ogt, %cst, %arg2 fastmath<contract> : f64
          %1 = arith.select %0, %cst, %arg2 : f64
          acc.yield %1 : f64
        }
        acc.atomic.read %arg1 = %arg0 : memref<f64>, memref<f64>, f64
      }
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.routine"() <{func_name = @create, seq = [#acc.device_type<none>], sym_name = "acc_routine_create"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "create"}> ({
  ^bb0(%arg17: memref<i32>):
    %20 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %21 = "acc.create"(%arg17) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "memref.store"(%20, %21) : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_create]>} : () -> ()
  "acc.routine"() <{func_name = @copyin, seq = [#acc.device_type<none>], sym_name = "acc_routine_copyin"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "copyin"}> ({
  ^bb0(%arg16: memref<i32>):
    %18 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %19 = "acc.copyin"(%arg16) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "memref.store"(%18, %19) : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_copyin]>} : () -> ()
  "acc.routine"() <{func_name = @present, seq = [#acc.device_type<none>], sym_name = "acc_routine_present"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "present"}> ({
  ^bb0(%arg15: memref<i32>):
    %16 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %17 = "acc.present"(%arg15) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "memref.store"(%16, %17) : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_present]>} : () -> ()
  "acc.routine"() <{func_name = @copyout, seq = [#acc.device_type<none>], sym_name = "acc_routine_copyout"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "copyout"}> ({
  ^bb0(%arg14: memref<i32>):
    %15 = "acc.copyin"(%arg14) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.copyout"(%15, %arg14) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_copyout]>} : () -> ()
  "acc.routine"() <{func_name = @delete, seq = [#acc.device_type<none>], sym_name = "acc_routine_delete"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "delete"}> ({
  ^bb0(%arg13: memref<i32>):
    %14 = "acc.create"(%arg13) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.delete"(%14) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_delete]>} : () -> ()
  "acc.routine"() <{func_name = @init_op, seq = [#acc.device_type<none>], sym_name = "acc_routine_init"}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "init_op"}> ({
    "acc.init"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_init]>} : () -> ()
  "acc.routine"() <{func_name = @shutdown_op, seq = [#acc.device_type<none>], sym_name = "acc_routine_shutdown"}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "shutdown_op"}> ({
    "acc.shutdown"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_shutdown]>} : () -> ()
  "acc.routine"() <{func_name = @wait_op, seq = [#acc.device_type<none>], sym_name = "acc_routine_wait"}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "wait_op"}> ({
    "acc.wait"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> : () -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_wait]>} : () -> ()
  "acc.routine"() <{func_name = @data_construct, seq = [#acc.device_type<none>], sym_name = "acc_routine_data"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "data_construct"}> ({
  ^bb0(%arg12: memref<i32>):
    %12 = "acc.create"(%arg12) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.data"(%12) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
      %13 = "arith.constant"() <{value = 42 : i32}> : () -> i32
      "memref.store"(%13, %arg12) : (i32, memref<i32>) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_data]>} : () -> ()
  "acc.routine"() <{func_name = @parallel_construct, seq = [#acc.device_type<none>], sym_name = "acc_routine_parallel"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "parallel_construct"}> ({
  ^bb0(%arg11: memref<i32>):
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %11 = "arith.constant"() <{value = 44 : i32}> : () -> i32
      "memref.store"(%11, %arg11) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_parallel]>} : () -> ()
  "acc.routine"() <{func_name = @serial_construct, seq = [#acc.device_type<none>], sym_name = "acc_routine_serial"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "serial_construct"}> ({
  ^bb0(%arg10: memref<i32>):
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %10 = "arith.constant"() <{value = 45 : i32}> : () -> i32
      "memref.store"(%10, %arg10) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_serial]>} : () -> ()
  "acc.routine"() <{func_name = @kernels_construct, seq = [#acc.device_type<none>], sym_name = "acc_routine_kernels"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "kernels_construct"}> ({
  ^bb0(%arg9: memref<i32>):
    "acc.kernels"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %9 = "arith.constant"() <{value = 46 : i32}> : () -> i32
      "memref.store"(%9, %arg9) : (i32, memref<i32>) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_kernels]>} : () -> ()
  "acc.routine"() <{func_name = @declare_enter_exit, seq = [#acc.device_type<none>], sym_name = "acc_routine_declare"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "declare_enter_exit"}> ({
  ^bb0(%arg8: memref<i32>):
    %7 = "acc.create"(%arg8) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    %8 = "acc.declare_enter"(%7) : (memref<i32>) -> !acc.declare_token
    "acc.declare_exit"(%8, %7) <{operandSegmentSizes = array<i32: 1, 1>}> : (!acc.declare_token, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_declare]>} : () -> ()
  "acc.routine"() <{func_name = @atomic_read, seq = [#acc.device_type<none>], sym_name = "acc_routine_atomic_read"}> : () -> ()
  "func.func"() <{function_type = (memref<f64>, memref<f64>) -> (), sym_name = "atomic_read"}> ({
  ^bb0(%arg6: memref<f64>, %arg7: memref<f64>):
    "acc.atomic.read"(%arg6, %arg7) <{element_type = f64}> : (memref<f64>, memref<f64>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_read]>} : () -> ()
  "acc.routine"() <{func_name = @atomic_write, seq = [#acc.device_type<none>], sym_name = "acc_routine_atomic_write"}> : () -> ()
  "func.func"() <{function_type = (memref<f64>) -> (), sym_name = "atomic_write"}> ({
  ^bb0(%arg5: memref<f64>):
    %6 = "arith.constant"() <{value = 5.000000e-01 : f64}> : () -> f64
    "acc.atomic.write"(%arg5, %6) : (memref<f64>, f64) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_write]>} : () -> ()
  "acc.routine"() <{func_name = @atomic_update, seq = [#acc.device_type<none>], sym_name = "acc_routine_atomic_update"}> : () -> ()
  "func.func"() <{function_type = (memref<f64>) -> (), sym_name = "atomic_update"}> ({
  ^bb0(%arg3: memref<f64>):
    %3 = "arith.constant"() <{value = 5.000000e-01 : f64}> : () -> f64
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.atomic.update"(%arg3) ({
      ^bb0(%arg4: f64):
        %4 = "arith.cmpf"(%3, %arg4) <{fastmath = #arith.fastmath<contract>, predicate = 2 : i64}> : (f64, f64) -> i1
        %5 = "arith.select"(%4, %3, %arg4) : (i1, f64, f64) -> f64
        "acc.yield"(%5) : (f64) -> ()
      }) : (memref<f64>) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_update]>} : () -> ()
  "acc.routine"() <{func_name = @atomic_capture, seq = [#acc.device_type<none>], sym_name = "acc_routine_atomic_capture"}> : () -> ()
  "func.func"() <{function_type = (memref<f64>, memref<f64>) -> (), sym_name = "atomic_capture"}> ({
  ^bb0(%arg0: memref<f64>, %arg1: memref<f64>):
    %0 = "arith.constant"() <{value = 5.000000e-01 : f64}> : () -> f64
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.atomic.capture"() ({
        "acc.atomic.update"(%arg0) ({
        ^bb0(%arg2: f64):
          %1 = "arith.cmpf"(%0, %arg2) <{fastmath = #arith.fastmath<contract>, predicate = 2 : i64}> : (f64, f64) -> i1
          %2 = "arith.select"(%1, %0, %arg2) : (i1, f64, f64) -> f64
          "acc.yield"(%2) : (f64) -> ()
        }) : (memref<f64>) -> ()
        "acc.atomic.read"(%arg0, %arg1) <{element_type = f64}> : (memref<f64>, memref<f64>) -> ()
        "acc.terminator"() : () -> ()
      }) : () -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_capture]>} : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_1 {
            input: r#"// Recipe definitions
acc.private.recipe @privatization_memref_i32 : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %0 = memref.alloca() : memref<i32>
  acc.yield %0 : memref<i32>
}

acc.firstprivate.recipe @firstprivatization_memref_i32 : memref<i32> init {
^bb0(%arg0: memref<i32>):
  %0 = memref.alloca() : memref<i32>
  acc.yield %0 : memref<i32>
} copy {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  %0 = memref.load %arg0[] : memref<i32>
  memref.store %0, %arg1[] : memref<i32>
  acc.terminator
}

acc.reduction.recipe @reduction_add_memref_i32 : memref<i32> reduction_operator <add> init {
^bb0(%arg0: memref<i32>):
  %c0_i32 = arith.constant 0 : i32
  %0 = memref.alloca() : memref<i32>
  memref.store %c0_i32, %0[] : memref<i32>
  acc.yield %0 : memref<i32>
} combiner {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  %0 = memref.load %arg0[] : memref<i32>
  %1 = memref.load %arg1[] : memref<i32>
  %2 = arith.addi %0, %1 : i32
  memref.store %2, %arg0[] : memref<i32>
  acc.yield %arg0 : memref<i32>
}

//===----------------------------------------------------------------------===//
// Orphan data entry ops - replaced with var
//===----------------------------------------------------------------------===//

acc.routine @acc_routine_private func(@private) seq
func.func @private(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_private]>} {
  %c0 = arith.constant 0 : i32
  %0 = acc.private varPtr(%arg0 : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
  memref.store %c0, %0[] : memref<i32>
  return
}

acc.routine @acc_routine_cache func(@cache) seq
func.func @cache(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_cache]>} {
  %c0 = arith.constant 0 : i32
  %0 = acc.cache varPtr(%arg0 : memref<i32>) -> memref<i32>
  memref.store %c0, %0[] : memref<i32>
  return
}

//===----------------------------------------------------------------------===//
// Orphan atomic operations - converted to load/store
//===----------------------------------------------------------------------===//

acc.routine @acc_routine_atomic func(@orphan_atomic_update) seq
func.func @orphan_atomic_update(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic]>} {
  acc.atomic.update %arg0 : memref<i32> {
  ^bb0(%arg1: i32):
    %c1 = arith.constant 1 : i32
    %1 = arith.addi %arg1, %c1 : i32
    acc.yield %1 : i32
  }
  return
}

acc.routine @acc_routine_atomic_read func(@orphan_atomic_read) seq
func.func @orphan_atomic_read(%arg0 : memref<i32>, %arg1 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_read]>} {
  acc.atomic.read %arg1 = %arg0 : memref<i32>, memref<i32>, i32
  return
}

acc.routine @acc_routine_atomic_write func(@orphan_atomic_write) seq
func.func @orphan_atomic_write(%arg0 : memref<i32>, %arg1 : i32) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_write]>} {
  acc.atomic.write %arg0 = %arg1 : memref<i32>, i32
  return
}

acc.routine @acc_routine_atomic_capture func(@orphan_atomic_capture) seq
func.func @orphan_atomic_capture(%arg0 : memref<i32>, %arg1 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_capture]>} {
  %c1_i32 = arith.constant 1 : i32
  acc.atomic.capture {
    acc.atomic.read %arg1 = %arg0 : memref<i32>, memref<i32>, i32
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%v: i32):
      %r = arith.addi %v, %c1_i32 : i32
      acc.yield %r : i32
    }
    acc.terminator
  }
  return
}

//===----------------------------------------------------------------------===//
// Negative tests - ops that should NOT be converted
//===----------------------------------------------------------------------===//

// acc.private attached to acc.parallel should NOT be removed
acc.routine @acc_routine_private_parallel func(@private_attached_to_parallel) seq
func.func @private_attached_to_parallel(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_private_parallel]>} {
  %0 = acc.private varPtr(%arg0 : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
  acc.parallel private(%0 : memref<i32>) {
    %c1 = arith.constant 1 : i32
    memref.store %c1, %0[] : memref<i32>
    acc.yield
  }
  return
}

// acc.atomic.update inside acc.parallel should NOT be converted
acc.routine @acc_routine_atomic_parallel func(@atomic_inside_parallel) seq
func.func @atomic_inside_parallel(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_parallel]>} {
  acc.parallel {
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg1: i32):
      %c1 = arith.constant 1 : i32
      %1 = arith.addi %arg1, %c1 : i32
      acc.yield %1 : i32
    }
    acc.yield
  }
  return
}

// acc.loop inside acc.parallel should NOT be converted
acc.routine @acc_routine_loop_parallel func(@loop_inside_parallel) seq
func.func @loop_inside_parallel(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_loop_parallel]>} {
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %c1 = arith.constant 1 : index
  acc.parallel {
    acc.loop control(%iv : index) = (%c0 : index) to (%c10 : index) step (%c1 : index) {
      %c5 = arith.constant 5 : i32
      memref.store %c5, %arg0[] : memref<i32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, seq = [#acc.device_type<none>]}
    acc.yield
  }
  return
}

//===----------------------------------------------------------------------===//
// Positive tests - orphan ops attached to orphan loop (both should convert)
//===----------------------------------------------------------------------===//

// acc.private attached to orphan acc.loop - BOTH should be removed
acc.routine @acc_routine_private_loop func(@private_attached_to_loop) seq
func.func @private_attached_to_loop(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_private_loop]>} {
  %c0 = arith.constant 0 : i32
  %c10 = arith.constant 10 : i32
  %c1 = arith.constant 1 : i32
  %0 = acc.private varPtr(%arg0 : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
  acc.loop private(%0 : memref<i32>) control(%iv : i32) = (%c0 : i32) to (%c10 : i32) step (%c1 : i32) {
    %c1_i32 = arith.constant 1 : i32
    memref.store %c1_i32, %0[] : memref<i32>
    acc.yield
  } attributes {inclusiveUpperbound = array<i1: true>, seq = [#acc.device_type<none>]}
  return
}

//===----------------------------------------------------------------------===//
// Orphan loop conversion tests
//===----------------------------------------------------------------------===//

// Orphan acc.loop should be converted to scf.for
acc.routine @acc_routine_loop func(@orphan_loop) seq
func.func @orphan_loop(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_loop]>} {
  %c0 = arith.constant 0 : i32
  %c10 = arith.constant 10 : i32
  %c1 = arith.constant 1 : i32
  acc.loop control(%iv : i32) = (%c0 : i32) to (%c10 : i32) step (%c1 : i32) {
    memref.store %iv, %arg0[] : memref<i32>
    acc.yield
  } attributes {inclusiveUpperbound = array<i1: true>, seq = [#acc.device_type<none>]}
  return
}

// Nested orphan acc.loop should be converted to nested scf.for
acc.routine @acc_routine_nested_loop func(@nested_orphan_loop) seq
func.func @nested_orphan_loop(%arg0 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_nested_loop]>} {
  %c0 = arith.constant 0 : i32
  %c10 = arith.constant 10 : i32
  %c1 = arith.constant 1 : i32
  acc.loop control(%iv0 : i32, %iv1 : i32) = (%c0, %c0 : i32, i32) to (%c10, %c10 : i32, i32) step (%c1, %c1 : i32, i32) {
    %sum = arith.addi %iv0, %iv1 : i32
    memref.store %sum, %arg0[] : memref<i32>
    acc.yield
  } attributes {inclusiveUpperbound = array<i1: true, true>, seq = [#acc.device_type<none>]}
  return
}

//===----------------------------------------------------------------------===//
// Unstructured orphan loop - converted to scf.execute_region
//===----------------------------------------------------------------------===//

acc.routine @acc_routine_unstructured func(@orphan_unstructured_loop) seq
func.func @orphan_unstructured_loop(%arg0 : memref<32xi32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_unstructured]>} {
  %c32_i32 = arith.constant 32 : i32
  %c2_i32 = arith.constant 2 : i32
  %c0_i32 = arith.constant 0 : i32
  %c1_i32 = arith.constant 1 : i32
  %iter_var = memref.alloca() : memref<i32>
  %priv = acc.private varPtr(%iter_var : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
  acc.loop private(%priv : memref<i32>) {
    %limit = memref.alloca() : memref<i32>
    memref.store %c32_i32, %limit[] : memref<i32>
    memref.store %c1_i32, %priv[] : memref<i32>
    cf.br ^bb1
  ^bb1:
    %count = memref.load %limit[] : memref<i32>
    %cond = arith.cmpi sgt, %count, %c0_i32 : i32
    cf.cond_br %cond, ^bb2, ^bb3
  ^bb2:
    %idx = memref.load %priv[] : memref<i32>
    %idx_idx = arith.index_cast %idx : i32 to index
    %val = memref.load %arg0[%idx_idx] : memref<32xi32>
    %new_val = arith.divsi %val, %c2_i32 : i32
    memref.store %new_val, %arg0[%idx_idx] : memref<32xi32>
    %new_count = arith.subi %count, %c1_i32 : i32
    memref.store %new_count, %limit[] : memref<i32>
    %new_idx = arith.addi %idx, %c1_i32 : i32
    memref.store %new_idx, %priv[] : memref<i32>
    cf.br ^bb1
  ^bb3:
    acc.yield
  } attributes {independent = [#acc.device_type<none>], unstructured}
  return
}

//===----------------------------------------------------------------------===//
// Orphan loop with reduction - both converted
//===----------------------------------------------------------------------===//

acc.routine @acc_routine_loop_reduction func(@orphan_loop_with_reduction) seq
func.func @orphan_loop_with_reduction(%arg0 : memref<i32>, %arg1 : memref<100xi32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_loop_reduction]>} {
  %c100_i32 = arith.constant 100 : i32
  %c1_i32 = arith.constant 1 : i32
  %iter_var = memref.alloca() : memref<i32>
  %red = acc.reduction varPtr(%arg0 : memref<i32>) recipe(@reduction_add_memref_i32) -> memref<i32>
  %priv = acc.private varPtr(%iter_var : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
  acc.loop vector private(%priv : memref<i32>) reduction(%red : memref<i32>) control(%arg2 : i32) = (%c1_i32 : i32) to (%c100_i32 : i32) step (%c1_i32 : i32) {
    memref.store %arg2, %priv[] : memref<i32>
    %idx = memref.load %priv[] : memref<i32>
    %idx_cast = arith.index_cast %idx : i32 to index
    %elem = memref.load %arg1[%idx_cast] : memref<100xi32>
    %r_val = memref.load %arg0[] : memref<i32>
    %new_r = arith.addi %r_val, %elem : i32
    memref.store %new_r, %arg0[] : memref<i32>
    acc.yield
  } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
  return
}

//===----------------------------------------------------------------------===//
// Orphan loop with variable bounds
//===----------------------------------------------------------------------===//

acc.routine @acc_routine_var_bounds func(@orphan_loop_variable_bounds) seq
func.func @orphan_loop_variable_bounds(%arg0 : memref<i32>, %arg1 : memref<i32>, %arg2 : memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_var_bounds]>} {
  %c1 = arith.constant 1 : i32
  %lb = memref.load %arg0[] : memref<i32>
  %ub = memref.load %arg1[] : memref<i32>
  acc.loop vector control(%iv : i32) = (%lb : i32) to (%ub : i32) step (%c1 : i32) {
    memref.store %iv, %arg2[] : memref<i32>
    acc.yield
  } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
  return
}

//===----------------------------------------------------------------------===//
// Orphan loop between compute regions - only orphan converted
//===----------------------------------------------------------------------===//

acc.reduction.recipe @reduction_mul_memref_i32 : memref<i32> reduction_operator <mul> init {
^bb0(%arg0: memref<i32>):
  %c1_i32 = arith.constant 1 : i32
  %0 = memref.alloca() : memref<i32>
  memref.store %c1_i32, %0[] : memref<i32>
  acc.yield %0 : memref<i32>
} combiner {
^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
  %0 = memref.load %arg0[] : memref<i32>
  %1 = memref.load %arg1[] : memref<i32>
  %2 = arith.muli %0, %1 : i32
  memref.store %2, %arg0[] : memref<i32>
  acc.yield %arg0 : memref<i32>
}

// Orphan loop sandwiched between compute regions - only orphan should convert
func.func @orphan_between_compute_regions(%arg0 : memref<i32>, %arg1 : memref<8xi32>, %arg2 : memref<i32>) {
  %c2_i32 = arith.constant 2 : i32
  %c8_i32 = arith.constant 8 : i32
  %c1_i32 = arith.constant 1 : i32
  %iter_var = memref.alloca() : memref<i32>

  // First compute region - should NOT be converted
  acc.parallel combined(loop) {
    %priv1 = acc.private varPtr(%iter_var : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
    acc.loop combined(parallel) private(%priv1 : memref<i32>) control(%iv : i32) = (%c1_i32 : i32) to (%c8_i32 : i32) step (%c1_i32 : i32) {
      memref.store %iv, %priv1[] : memref<i32>
      %idx = arith.index_cast %iv : i32 to index
      memref.store %c1_i32, %arg1[%idx] : memref<8xi32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
    acc.yield
  }

  // Orphan loop - SHOULD be converted
  %priv_orphan = acc.private varPtr(%arg2 : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
  %red_orphan = acc.reduction varPtr(%arg0 : memref<i32>) recipe(@reduction_mul_memref_i32) -> memref<i32>
  %priv_iv = acc.private varPtr(%iter_var : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
  acc.loop private(%priv_orphan, %priv_iv : memref<i32>, memref<i32>) reduction(%red_orphan : memref<i32>) control(%iv : i32) = (%c1_i32 : i32) to (%c8_i32 : i32) step (%c1_i32 : i32) {
    memref.store %iv, %priv_iv[] : memref<i32>
    %idx = arith.index_cast %iv : i32 to index
    %elem = memref.load %arg1[%idx] : memref<8xi32>
    memref.store %elem, %priv_orphan[] : memref<i32>
    %t = memref.load %priv_orphan[] : memref<i32>
    %mul = arith.muli %t, %c2_i32 : i32
    memref.store %mul, %arg0[] : memref<i32>
    acc.yield
  } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}

  // Second compute region - should NOT be converted
  acc.parallel combined(loop) {
    %priv2 = acc.private varPtr(%iter_var : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
    acc.loop combined(parallel) private(%priv2 : memref<i32>) control(%iv : i32) = (%c1_i32 : i32) to (%c8_i32 : i32) step (%c1_i32 : i32) {
      memref.store %iv, %priv2[] : memref<i32>
      %idx = arith.index_cast %iv : i32 to index
      memref.store %iv, %arg1[%idx] : memref<8xi32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  }
  acc.firstprivate.recipe @firstprivatization_memref_i32 : memref<i32> init {
  ^bb0(%arg0: memref<i32>):
    %alloca = memref.alloca() : memref<i32>
    acc.yield %alloca : memref<i32>
  } copy {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    memref.store %0, %arg1[] : memref<i32>
    acc.terminator
  }
  acc.reduction.recipe @reduction_add_memref_i32 : memref<i32> reduction_operator <add> init {
  ^bb0(%arg0: memref<i32>):
    %c0_i32 = arith.constant 0 : i32
    %alloca = memref.alloca() : memref<i32>
    memref.store %c0_i32, %alloca[] : memref<i32>
    acc.yield %alloca : memref<i32>
  } combiner {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    %1 = memref.load %arg1[] : memref<i32>
    %2 = arith.addi %0, %1 : i32
    memref.store %2, %arg0[] : memref<i32>
    acc.yield %arg0 : memref<i32>
  }
  acc.routine @acc_routine_private func(@private) seq 
  func.func @private(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_private]>} {
    %c0_i32 = arith.constant 0 : i32
    %0 = acc.private varPtr(%arg0 : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
    memref.store %c0_i32, %0[] : memref<i32>
    return
  }
  acc.routine @acc_routine_cache func(@cache) seq 
  func.func @cache(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_cache]>} {
    %c0_i32 = arith.constant 0 : i32
    %0 = acc.cache varPtr(%arg0 : memref<i32>) -> memref<i32>
    memref.store %c0_i32, %0[] : memref<i32>
    return
  }
  acc.routine @acc_routine_atomic func(@orphan_atomic_update) seq 
  func.func @orphan_atomic_update(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic]>} {
    acc.atomic.update %arg0 : memref<i32> {
    ^bb0(%arg1: i32):
      %c1_i32 = arith.constant 1 : i32
      %0 = arith.addi %arg1, %c1_i32 : i32
      acc.yield %0 : i32
    }
    return
  }
  acc.routine @acc_routine_atomic_read func(@orphan_atomic_read) seq 
  func.func @orphan_atomic_read(%arg0: memref<i32>, %arg1: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_read]>} {
    acc.atomic.read %arg1 = %arg0 : memref<i32>, memref<i32>, i32
    return
  }
  acc.routine @acc_routine_atomic_write func(@orphan_atomic_write) seq 
  func.func @orphan_atomic_write(%arg0: memref<i32>, %arg1: i32) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_write]>} {
    acc.atomic.write %arg0 = %arg1 : memref<i32>, i32
    return
  }
  acc.routine @acc_routine_atomic_capture func(@orphan_atomic_capture) seq 
  func.func @orphan_atomic_capture(%arg0: memref<i32>, %arg1: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_capture]>} {
    %c1_i32 = arith.constant 1 : i32
    acc.atomic.capture {
      acc.atomic.read %arg1 = %arg0 : memref<i32>, memref<i32>, i32
      acc.atomic.update %arg0 : memref<i32> {
      ^bb0(%arg2: i32):
        %0 = arith.addi %arg2, %c1_i32 : i32
        acc.yield %0 : i32
      }
    }
    return
  }
  acc.routine @acc_routine_private_parallel func(@private_attached_to_parallel) seq 
  func.func @private_attached_to_parallel(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_private_parallel]>} {
    %0 = acc.private varPtr(%arg0 : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
    acc.parallel private(%0 : memref<i32>) {
      %c1_i32 = arith.constant 1 : i32
      memref.store %c1_i32, %0[] : memref<i32>
      acc.yield
    }
    return
  }
  acc.routine @acc_routine_atomic_parallel func(@atomic_inside_parallel) seq 
  func.func @atomic_inside_parallel(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_parallel]>} {
    acc.parallel {
      acc.atomic.update %arg0 : memref<i32> {
      ^bb0(%arg1: i32):
        %c1_i32 = arith.constant 1 : i32
        %0 = arith.addi %arg1, %c1_i32 : i32
        acc.yield %0 : i32
      }
      acc.yield
    }
    return
  }
  acc.routine @acc_routine_loop_parallel func(@loop_inside_parallel) seq 
  func.func @loop_inside_parallel(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_loop_parallel]>} {
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %c1 = arith.constant 1 : index
    acc.parallel {
      acc.loop control(%arg1 : index) = (%c0 : index) to (%c10 : index)  step (%c1 : index) {
        %c5_i32 = arith.constant 5 : i32
        memref.store %c5_i32, %arg0[] : memref<i32>
        acc.yield
      } attributes {inclusiveUpperbound = array<i1: true>, seq = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
  acc.routine @acc_routine_private_loop func(@private_attached_to_loop) seq 
  func.func @private_attached_to_loop(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_private_loop]>} {
    %c0_i32 = arith.constant 0 : i32
    %c10_i32 = arith.constant 10 : i32
    %c1_i32 = arith.constant 1 : i32
    %0 = acc.private varPtr(%arg0 : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
    acc.loop private(%0 : memref<i32>) control(%arg1 : i32) = (%c0_i32 : i32) to (%c10_i32 : i32)  step (%c1_i32 : i32) {
      %c1_i32_0 = arith.constant 1 : i32
      memref.store %c1_i32_0, %0[] : memref<i32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, seq = [#acc.device_type<none>]}
    return
  }
  acc.routine @acc_routine_loop func(@orphan_loop) seq 
  func.func @orphan_loop(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_loop]>} {
    %c0_i32 = arith.constant 0 : i32
    %c10_i32 = arith.constant 10 : i32
    %c1_i32 = arith.constant 1 : i32
    acc.loop control(%arg1 : i32) = (%c0_i32 : i32) to (%c10_i32 : i32)  step (%c1_i32 : i32) {
      memref.store %arg1, %arg0[] : memref<i32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, seq = [#acc.device_type<none>]}
    return
  }
  acc.routine @acc_routine_nested_loop func(@nested_orphan_loop) seq 
  func.func @nested_orphan_loop(%arg0: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_nested_loop]>} {
    %c0_i32 = arith.constant 0 : i32
    %c10_i32 = arith.constant 10 : i32
    %c1_i32 = arith.constant 1 : i32
    acc.loop control(%arg1 : i32, %arg2 : i32) = (%c0_i32, %c0_i32 : i32, i32) to (%c10_i32, %c10_i32 : i32, i32)  step (%c1_i32, %c1_i32 : i32, i32) {
      %0 = arith.addi %arg1, %arg2 : i32
      memref.store %0, %arg0[] : memref<i32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true, true>, seq = [#acc.device_type<none>]}
    return
  }
  acc.routine @acc_routine_unstructured func(@orphan_unstructured_loop) seq 
  func.func @orphan_unstructured_loop(%arg0: memref<32xi32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_unstructured]>} {
    %c32_i32 = arith.constant 32 : i32
    %c2_i32 = arith.constant 2 : i32
    %c0_i32 = arith.constant 0 : i32
    %c1_i32 = arith.constant 1 : i32
    %alloca = memref.alloca() : memref<i32>
    %0 = acc.private varPtr(%alloca : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
    acc.loop private(%0 : memref<i32>) {
      %alloca_0 = memref.alloca() : memref<i32>
      memref.store %c32_i32, %alloca_0[] : memref<i32>
      memref.store %c1_i32, %0[] : memref<i32>
      cf.br ^bb1
    ^bb1:  // 2 preds: ^bb0, ^bb2
      %1 = memref.load %alloca_0[] : memref<i32>
      %2 = arith.cmpi sgt, %1, %c0_i32 : i32
      cf.cond_br %2, ^bb2, ^bb3
    ^bb2:  // pred: ^bb1
      %3 = memref.load %0[] : memref<i32>
      %4 = arith.index_cast %3 : i32 to index
      %5 = memref.load %arg0[%4] : memref<32xi32>
      %6 = arith.divsi %5, %c2_i32 : i32
      memref.store %6, %arg0[%4] : memref<32xi32>
      %7 = arith.subi %1, %c1_i32 : i32
      memref.store %7, %alloca_0[] : memref<i32>
      %8 = arith.addi %3, %c1_i32 : i32
      memref.store %8, %0[] : memref<i32>
      cf.br ^bb1
    ^bb3:  // pred: ^bb1
      acc.yield
    } attributes {independent = [#acc.device_type<none>], unstructured}
    return
  }
  acc.routine @acc_routine_loop_reduction func(@orphan_loop_with_reduction) seq 
  func.func @orphan_loop_with_reduction(%arg0: memref<i32>, %arg1: memref<100xi32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_loop_reduction]>} {
    %c100_i32 = arith.constant 100 : i32
    %c1_i32 = arith.constant 1 : i32
    %alloca = memref.alloca() : memref<i32>
    %0 = acc.reduction varPtr(%arg0 : memref<i32>) recipe(@reduction_add_memref_i32) -> memref<i32>
    %1 = acc.private varPtr(%alloca : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
    acc.loop vector private(%1 : memref<i32>) reduction(%0 : memref<i32>) control(%arg2 : i32) = (%c1_i32 : i32) to (%c100_i32 : i32)  step (%c1_i32 : i32) {
      memref.store %arg2, %1[] : memref<i32>
      %2 = memref.load %1[] : memref<i32>
      %3 = arith.index_cast %2 : i32 to index
      %4 = memref.load %arg1[%3] : memref<100xi32>
      %5 = memref.load %arg0[] : memref<i32>
      %6 = arith.addi %5, %4 : i32
      memref.store %6, %arg0[] : memref<i32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
    return
  }
  acc.routine @acc_routine_var_bounds func(@orphan_loop_variable_bounds) seq 
  func.func @orphan_loop_variable_bounds(%arg0: memref<i32>, %arg1: memref<i32>, %arg2: memref<i32>) attributes {acc.routine_info = #acc.routine_info<[@acc_routine_var_bounds]>} {
    %c1_i32 = arith.constant 1 : i32
    %0 = memref.load %arg0[] : memref<i32>
    %1 = memref.load %arg1[] : memref<i32>
    acc.loop vector control(%arg3 : i32) = (%0 : i32) to (%1 : i32)  step (%c1_i32 : i32) {
      memref.store %arg3, %arg2[] : memref<i32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
    return
  }
  acc.reduction.recipe @reduction_mul_memref_i32 : memref<i32> reduction_operator <mul> init {
  ^bb0(%arg0: memref<i32>):
    %c1_i32 = arith.constant 1 : i32
    %alloca = memref.alloca() : memref<i32>
    memref.store %c1_i32, %alloca[] : memref<i32>
    acc.yield %alloca : memref<i32>
  } combiner {
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = memref.load %arg0[] : memref<i32>
    %1 = memref.load %arg1[] : memref<i32>
    %2 = arith.muli %0, %1 : i32
    memref.store %2, %arg0[] : memref<i32>
    acc.yield %arg0 : memref<i32>
  }
  func.func @orphan_between_compute_regions(%arg0: memref<i32>, %arg1: memref<8xi32>, %arg2: memref<i32>) {
    %c2_i32 = arith.constant 2 : i32
    %c8_i32 = arith.constant 8 : i32
    %c1_i32 = arith.constant 1 : i32
    %alloca = memref.alloca() : memref<i32>
    acc.parallel combined(loop) {
      %3 = acc.private varPtr(%alloca : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
      acc.loop combined(parallel) private(%3 : memref<i32>) control(%arg3 : i32) = (%c1_i32 : i32) to (%c8_i32 : i32)  step (%c1_i32 : i32) {
        memref.store %arg3, %3[] : memref<i32>
        %4 = arith.index_cast %arg3 : i32 to index
        memref.store %c1_i32, %arg1[%4] : memref<8xi32>
        acc.yield
      } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
      acc.yield
    }
    %0 = acc.private varPtr(%arg2 : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
    %1 = acc.reduction varPtr(%arg0 : memref<i32>) recipe(@reduction_mul_memref_i32) -> memref<i32>
    %2 = acc.private varPtr(%alloca : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
    acc.loop private(%0, %2 : memref<i32>, memref<i32>) reduction(%1 : memref<i32>) control(%arg3 : i32) = (%c1_i32 : i32) to (%c8_i32 : i32)  step (%c1_i32 : i32) {
      memref.store %arg3, %2[] : memref<i32>
      %3 = arith.index_cast %arg3 : i32 to index
      %4 = memref.load %arg1[%3] : memref<8xi32>
      memref.store %4, %0[] : memref<i32>
      %5 = memref.load %0[] : memref<i32>
      %6 = arith.muli %5, %c2_i32 : i32
      memref.store %6, %arg0[] : memref<i32>
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
    acc.parallel combined(loop) {
      %3 = acc.private varPtr(%alloca : memref<i32>) recipe(@privatization_memref_i32) -> memref<i32>
      acc.loop combined(parallel) private(%3 : memref<i32>) control(%arg3 : i32) = (%c1_i32 : i32) to (%c8_i32 : i32)  step (%c1_i32 : i32) {
        memref.store %arg3, %3[] : memref<i32>
        %4 = arith.index_cast %arg3 : i32 to index
        memref.store %arg3, %arg1[%4] : memref<8xi32>
        acc.yield
      } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg46: memref<i32>):
    %83 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%83) : (memref<i32>) -> ()
  }, {
  }) : () -> ()
  "acc.firstprivate.recipe"() <{sym_name = "firstprivatization_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg45: memref<i32>):
    %82 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%82) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg43: memref<i32>, %arg44: memref<i32>):
    %81 = "memref.load"(%arg43) : (memref<i32>) -> i32
    "memref.store"(%81, %arg44) : (i32, memref<i32>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg42: memref<i32>):
    %79 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %80 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%79, %80) : (i32, memref<i32>) -> ()
    "acc.yield"(%80) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg40: memref<i32>, %arg41: memref<i32>):
    %76 = "memref.load"(%arg40) : (memref<i32>) -> i32
    %77 = "memref.load"(%arg41) : (memref<i32>) -> i32
    %78 = "arith.addi"(%76, %77) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "memref.store"(%78, %arg40) : (i32, memref<i32>) -> ()
    "acc.yield"(%arg40) : (memref<i32>) -> ()
  }, {
  }) : () -> ()
  "acc.routine"() <{func_name = @private, seq = [#acc.device_type<none>], sym_name = "acc_routine_private"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "private"}> ({
  ^bb0(%arg39: memref<i32>):
    %74 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %75 = "acc.private"(%arg39) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "memref.store"(%74, %75) : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_private]>} : () -> ()
  "acc.routine"() <{func_name = @cache, seq = [#acc.device_type<none>], sym_name = "acc_routine_cache"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "cache"}> ({
  ^bb0(%arg38: memref<i32>):
    %72 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %73 = "acc.cache"(%arg38) <{dataClause = #acc<data_clause acc_cache>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "memref.store"(%72, %73) : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_cache]>} : () -> ()
  "acc.routine"() <{func_name = @orphan_atomic_update, seq = [#acc.device_type<none>], sym_name = "acc_routine_atomic"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "orphan_atomic_update"}> ({
  ^bb0(%arg36: memref<i32>):
    "acc.atomic.update"(%arg36) ({
    ^bb0(%arg37: i32):
      %70 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %71 = "arith.addi"(%arg37, %70) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "acc.yield"(%71) : (i32) -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_atomic]>} : () -> ()
  "acc.routine"() <{func_name = @orphan_atomic_read, seq = [#acc.device_type<none>], sym_name = "acc_routine_atomic_read"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<i32>) -> (), sym_name = "orphan_atomic_read"}> ({
  ^bb0(%arg34: memref<i32>, %arg35: memref<i32>):
    "acc.atomic.read"(%arg34, %arg35) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_read]>} : () -> ()
  "acc.routine"() <{func_name = @orphan_atomic_write, seq = [#acc.device_type<none>], sym_name = "acc_routine_atomic_write"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>, i32) -> (), sym_name = "orphan_atomic_write"}> ({
  ^bb0(%arg32: memref<i32>, %arg33: i32):
    "acc.atomic.write"(%arg32, %arg33) : (memref<i32>, i32) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_write]>} : () -> ()
  "acc.routine"() <{func_name = @orphan_atomic_capture, seq = [#acc.device_type<none>], sym_name = "acc_routine_atomic_capture"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<i32>) -> (), sym_name = "orphan_atomic_capture"}> ({
  ^bb0(%arg29: memref<i32>, %arg30: memref<i32>):
    %68 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "acc.atomic.capture"() ({
      "acc.atomic.read"(%arg29, %arg30) <{element_type = i32}> : (memref<i32>, memref<i32>) -> ()
      "acc.atomic.update"(%arg29) ({
      ^bb0(%arg31: i32):
        %69 = "arith.addi"(%arg31, %68) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        "acc.yield"(%69) : (i32) -> ()
      }) : (memref<i32>) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_capture]>} : () -> ()
  "acc.routine"() <{func_name = @private_attached_to_parallel, seq = [#acc.device_type<none>], sym_name = "acc_routine_private_parallel"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "private_attached_to_parallel"}> ({
  ^bb0(%arg28: memref<i32>):
    %66 = "acc.private"(%arg28) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.parallel"(%66) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      %67 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      "memref.store"(%67, %66) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_private_parallel]>} : () -> ()
  "acc.routine"() <{func_name = @atomic_inside_parallel, seq = [#acc.device_type<none>], sym_name = "acc_routine_atomic_parallel"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "atomic_inside_parallel"}> ({
  ^bb0(%arg26: memref<i32>):
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.atomic.update"(%arg26) ({
      ^bb0(%arg27: i32):
        %64 = "arith.constant"() <{value = 1 : i32}> : () -> i32
        %65 = "arith.addi"(%arg27, %64) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        "acc.yield"(%65) : (i32) -> ()
      }) : (memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_atomic_parallel]>} : () -> ()
  "acc.routine"() <{func_name = @loop_inside_parallel, seq = [#acc.device_type<none>], sym_name = "acc_routine_loop_parallel"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "loop_inside_parallel"}> ({
  ^bb0(%arg24: memref<i32>):
    %60 = "arith.constant"() <{value = 0 : index}> : () -> index
    %61 = "arith.constant"() <{value = 10 : index}> : () -> index
    %62 = "arith.constant"() <{value = 1 : index}> : () -> index
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.loop"(%60, %61, %62) <{inclusiveUpperbound = array<i1: true>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg25: index):
        %63 = "arith.constant"() <{value = 5 : i32}> : () -> i32
        "memref.store"(%63, %arg24) : (i32, memref<i32>) -> ()
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_loop_parallel]>} : () -> ()
  "acc.routine"() <{func_name = @private_attached_to_loop, seq = [#acc.device_type<none>], sym_name = "acc_routine_private_loop"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "private_attached_to_loop"}> ({
  ^bb0(%arg22: memref<i32>):
    %55 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %56 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %57 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %58 = "acc.private"(%arg22) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.loop"(%55, %56, %57, %58) <{inclusiveUpperbound = array<i1: true>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0>, seq = [#acc.device_type<none>]}> ({
    ^bb0(%arg23: i32):
      %59 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      "memref.store"(%59, %58) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : (i32, i32, i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_private_loop]>} : () -> ()
  "acc.routine"() <{func_name = @orphan_loop, seq = [#acc.device_type<none>], sym_name = "acc_routine_loop"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "orphan_loop"}> ({
  ^bb0(%arg20: memref<i32>):
    %52 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %53 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %54 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "acc.loop"(%52, %53, %54) <{inclusiveUpperbound = array<i1: true>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
    ^bb0(%arg21: i32):
      "memref.store"(%arg21, %arg20) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : (i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_loop]>} : () -> ()
  "acc.routine"() <{func_name = @nested_orphan_loop, seq = [#acc.device_type<none>], sym_name = "acc_routine_nested_loop"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "nested_orphan_loop"}> ({
  ^bb0(%arg17: memref<i32>):
    %48 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %49 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %50 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "acc.loop"(%48, %48, %49, %49, %50, %50) <{inclusiveUpperbound = array<i1: true, true>, operandSegmentSizes = array<i32: 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
    ^bb0(%arg18: i32, %arg19: i32):
      %51 = "arith.addi"(%arg18, %arg19) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "memref.store"(%51, %arg17) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : (i32, i32, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_nested_loop]>} : () -> ()
  "acc.routine"() <{func_name = @orphan_unstructured_loop, seq = [#acc.device_type<none>], sym_name = "acc_routine_unstructured"}> : () -> ()
  "func.func"() <{function_type = (memref<32xi32>) -> (), sym_name = "orphan_unstructured_loop"}> ({
  ^bb0(%arg16: memref<32xi32>):
    %33 = "arith.constant"() <{value = 32 : i32}> : () -> i32
    %34 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %35 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %36 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %37 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    %38 = "acc.private"(%37) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.loop"(%38) <{independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0>, unstructured}> ({
      %39 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
      "memref.store"(%33, %39) : (i32, memref<i32>) -> ()
      "memref.store"(%36, %38) : (i32, memref<i32>) -> ()
      "cf.br"()[^bb1] : () -> ()
    ^bb1:  // 2 preds: ^bb0, ^bb2
      %40 = "memref.load"(%39) : (memref<i32>) -> i32
      %41 = "arith.cmpi"(%40, %35) <{predicate = 4 : i64}> : (i32, i32) -> i1
      "cf.cond_br"(%41)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      %42 = "memref.load"(%38) : (memref<i32>) -> i32
      %43 = "arith.index_cast"(%42) : (i32) -> index
      %44 = "memref.load"(%arg16, %43) : (memref<32xi32>, index) -> i32
      %45 = "arith.divsi"(%44, %34) : (i32, i32) -> i32
      "memref.store"(%45, %arg16, %43) : (i32, memref<32xi32>, index) -> ()
      %46 = "arith.subi"(%40, %36) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "memref.store"(%46, %39) : (i32, memref<i32>) -> ()
      %47 = "arith.addi"(%42, %36) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "memref.store"(%47, %38) : (i32, memref<i32>) -> ()
      "cf.br"()[^bb1] : () -> ()
    ^bb3:  // pred: ^bb1
      "acc.yield"() : () -> ()
    }) : (memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_unstructured]>} : () -> ()
  "acc.routine"() <{func_name = @orphan_loop_with_reduction, seq = [#acc.device_type<none>], sym_name = "acc_routine_loop_reduction"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<100xi32>) -> (), sym_name = "orphan_loop_with_reduction"}> ({
  ^bb0(%arg13: memref<i32>, %arg14: memref<100xi32>):
    %23 = "arith.constant"() <{value = 100 : i32}> : () -> i32
    %24 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %25 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    %26 = "acc.reduction"(%arg13) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    %27 = "acc.private"(%25) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.loop"(%24, %23, %24, %27, %26) <{inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 1>, vector = [#acc.device_type<none>]}> ({
    ^bb0(%arg15: i32):
      "memref.store"(%arg15, %27) : (i32, memref<i32>) -> ()
      %28 = "memref.load"(%27) : (memref<i32>) -> i32
      %29 = "arith.index_cast"(%28) : (i32) -> index
      %30 = "memref.load"(%arg14, %29) : (memref<100xi32>, index) -> i32
      %31 = "memref.load"(%arg13) : (memref<i32>) -> i32
      %32 = "arith.addi"(%31, %30) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "memref.store"(%32, %arg13) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : (i32, i32, i32, memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_loop_reduction]>} : () -> ()
  "acc.routine"() <{func_name = @orphan_loop_variable_bounds, seq = [#acc.device_type<none>], sym_name = "acc_routine_var_bounds"}> : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<i32>, memref<i32>) -> (), sym_name = "orphan_loop_variable_bounds"}> ({
  ^bb0(%arg9: memref<i32>, %arg10: memref<i32>, %arg11: memref<i32>):
    %20 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %21 = "memref.load"(%arg9) : (memref<i32>) -> i32
    %22 = "memref.load"(%arg10) : (memref<i32>) -> i32
    "acc.loop"(%21, %22, %20) <{inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, vector = [#acc.device_type<none>]}> ({
    ^bb0(%arg12: i32):
      "memref.store"(%arg12, %arg11) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : (i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) {acc.routine_info = #acc.routine_info<[@acc_routine_var_bounds]>} : () -> ()
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<mul>, sym_name = "reduction_mul_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg8: memref<i32>):
    %18 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %19 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%18, %19) : (i32, memref<i32>) -> ()
    "acc.yield"(%19) : (memref<i32>) -> ()
  }, {
  ^bb0(%arg6: memref<i32>, %arg7: memref<i32>):
    %15 = "memref.load"(%arg6) : (memref<i32>) -> i32
    %16 = "memref.load"(%arg7) : (memref<i32>) -> i32
    %17 = "arith.muli"(%15, %16) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "memref.store"(%17, %arg6) : (i32, memref<i32>) -> ()
    "acc.yield"(%arg6) : (memref<i32>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<8xi32>, memref<i32>) -> (), sym_name = "orphan_between_compute_regions"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<8xi32>, %arg2: memref<i32>):
    %0 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 8 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.parallel"() <{combined, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %13 = "acc.private"(%3) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
      "acc.loop"(%2, %1, %2, %13) <{combined = #acc.combined_constructs<parallel_loop>, inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      ^bb0(%arg5: i32):
        "memref.store"(%arg5, %13) : (i32, memref<i32>) -> ()
        %14 = "arith.index_cast"(%arg5) : (i32) -> index
        "memref.store"(%2, %arg1, %14) : (i32, memref<8xi32>, index) -> ()
        "acc.yield"() : () -> ()
      }) : (i32, i32, i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    %4 = "acc.private"(%arg2) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    %5 = "acc.reduction"(%arg0) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_mul_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    %6 = "acc.private"(%3) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.loop"(%2, %1, %2, %4, %6, %5) <{inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 2, 0, 1>}> ({
    ^bb0(%arg4: i32):
      "memref.store"(%arg4, %6) : (i32, memref<i32>) -> ()
      %9 = "arith.index_cast"(%arg4) : (i32) -> index
      %10 = "memref.load"(%arg1, %9) : (memref<8xi32>, index) -> i32
      "memref.store"(%10, %4) : (i32, memref<i32>) -> ()
      %11 = "memref.load"(%4) : (memref<i32>) -> i32
      %12 = "arith.muli"(%11, %0) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "memref.store"(%12, %arg0) : (i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : (i32, i32, i32, memref<i32>, memref<i32>, memref<i32>) -> ()
    "acc.parallel"() <{combined, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %7 = "acc.private"(%3) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
      "acc.loop"(%2, %1, %2, %7) <{combined = #acc.combined_constructs<parallel_loop>, inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0>}> ({
      ^bb0(%arg3: i32):
        "memref.store"(%arg3, %7) : (i32, memref<i32>) -> ()
        %8 = "arith.index_cast"(%arg3) : (i32) -> index
        "memref.store"(%arg3, %arg1, %8) : (i32, memref<8xi32>, index) -> ()
        "acc.yield"() : () -> ()
      }) : (i32, i32, i32, memref<i32>) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_2 {
            input: r#"func.func @teststructureddataclauseops(%a: memref<10xf32>, %b: memref<memref<10xf32>>, %c: memref<10x20xf32>) -> () {
  %deviceptr = acc.deviceptr varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {name = "arrayA"}
  acc.parallel dataOperands(%deviceptr : memref<10xf32>) {
  }

  %present = acc.present varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  acc.data dataOperands(%present : memref<10xf32>) {
  }

  %copyin = acc.copyin varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  acc.parallel dataOperands(%copyin : memref<10xf32>) {
  }

  %copyinreadonly = acc.copyin varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copyin_readonly>}
  acc.kernels dataOperands(%copyinreadonly : memref<10xf32>) {
  }

  %copyinfromcopy = acc.copyin varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copy>}
  acc.serial dataOperands(%copyinfromcopy : memref<10xf32>) {
  }
  acc.copyout accPtr(%copyinfromcopy : memref<10xf32>) to varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) {dataClause = #acc<data_clause acc_copy>}

  %create = acc.create varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  %createimplicit = acc.create varPtr(%c : memref<10x20xf32>) varType(tensor<10x20xf32>) -> memref<10x20xf32> {implicit = true}
  acc.parallel dataOperands(%create, %createimplicit : memref<10xf32>, memref<10x20xf32>) {
  }
  acc.delete accPtr(%create : memref<10xf32>) {dataClause = #acc<data_clause acc_create>}
  acc.delete accPtr(%createimplicit : memref<10x20xf32>) {dataClause = #acc<data_clause acc_create>, implicit = true}

  %copyoutzero = acc.create varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copyout_zero>}
  acc.parallel dataOperands(%copyoutzero: memref<10xf32>) {
  }
  acc.copyout accPtr(%copyoutzero : memref<10xf32>) to varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) {dataClause = #acc<data_clause acc_copyout_zero>}

  %attach = acc.attach varPtr(%b : memref<memref<10xf32>>) -> memref<memref<10xf32>>
  acc.parallel dataOperands(%attach : memref<memref<10xf32>>) {
  }
  acc.detach accPtr(%attach : memref<memref<10xf32>>) {dataClause = #acc<data_clause acc_attach>}

  %copyinparent = acc.copyin varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) varPtrPtr(%b : memref<memref<10xf32>>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copy>}
  acc.parallel dataOperands(%copyinparent : memref<10xf32>) {
  }
  acc.copyout accPtr(%copyinparent : memref<10xf32>) to varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) {dataClause = #acc<data_clause acc_copy>}

  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  %c9 = arith.constant 9 : index
  %c10 = arith.constant 10 : index
  %c20 = arith.constant 20 : index

  %bounds1full = acc.bounds lowerbound(%c0 : index) upperbound(%c9 : index) stride(%c1 : index)
  %copyinfullslice1 = acc.copyin varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) bounds(%bounds1full) -> memref<10xf32> {name = "arrayA[0:9]"}
  // Specify full-bounds but assume that startIdx of array reference is 1.
  %bounds2full = acc.bounds lowerbound(%c1 : index) upperbound(%c20 : index) extent(%c20 : index) stride(%c4 : index) startIdx(%c1 : index) {strideInBytes = true}
  %copyinfullslice2 = acc.copyin varPtr(%c : memref<10x20xf32>) varType(tensor<10x20xf32>) bounds(%bounds1full, %bounds2full) -> memref<10x20xf32>
  acc.parallel dataOperands(%copyinfullslice1, %copyinfullslice2 : memref<10xf32>, memref<10x20xf32>) {
  }

  %bounds1partial = acc.bounds lowerbound(%c4 : index) upperbound(%c9 : index) stride(%c1 : index)
  %copyinpartial = acc.copyin varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) bounds(%bounds1partial) -> memref<10xf32> {dataClause = #acc<data_clause acc_copy>}
  acc.parallel dataOperands(%copyinpartial : memref<10xf32>) {
  }
  acc.copyout accPtr(%copyinpartial : memref<10xf32>) bounds(%bounds1partial) to varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) {dataClause = #acc<data_clause acc_copy>}

  return
}
"#,
            custom: r#"module {
  func.func @teststructureddataclauseops(%arg0: memref<10xf32>, %arg1: memref<memref<10xf32>>, %arg2: memref<10x20xf32>) {
    %0 = acc.deviceptr varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {name = "arrayA"}
    acc.parallel dataOperands(%0 : memref<10xf32>) {
    }
    %1 = acc.present varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.data dataOperands(%1 : memref<10xf32>) {
    }
    %2 = acc.copyin varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.parallel dataOperands(%2 : memref<10xf32>) {
    }
    %3 = acc.copyin varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.kernels dataOperands(%3 : memref<10xf32>) {
    }
    %4 = acc.copyin varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copy>}
    acc.serial dataOperands(%4 : memref<10xf32>) {
    }
    acc.copyout accPtr(%4 : memref<10xf32>) to varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) {dataClause = #acc<data_clause acc_copy>}
    %5 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    %6 = acc.create varPtr(%arg2 : memref<10x20xf32>) varType(tensor<10x20xf32>) -> memref<10x20xf32> {implicit = true}
    acc.parallel dataOperands(%5, %6 : memref<10xf32>, memref<10x20xf32>) {
    }
    acc.delete accPtr(%5 : memref<10xf32>) {dataClause = #acc<data_clause acc_create>}
    acc.delete accPtr(%6 : memref<10x20xf32>) {dataClause = #acc<data_clause acc_create>, implicit = true}
    %7 = acc.create varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copyout_zero>}
    acc.parallel dataOperands(%7 : memref<10xf32>) {
    }
    acc.copyout accPtr(%7 : memref<10xf32>) to varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) {dataClause = #acc<data_clause acc_copyout_zero>}
    %8 = acc.attach varPtr(%arg1 : memref<memref<10xf32>>) -> memref<memref<10xf32>>
    acc.parallel dataOperands(%8 : memref<memref<10xf32>>) {
    }
    acc.detach accPtr(%8 : memref<memref<10xf32>>) {dataClause = #acc<data_clause acc_attach>}
    %9 = acc.copyin varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) varPtrPtr(%arg1 : memref<memref<10xf32>>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copy>}
    acc.parallel dataOperands(%9 : memref<10xf32>) {
    }
    acc.copyout accPtr(%9 : memref<10xf32>) to varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) {dataClause = #acc<data_clause acc_copy>}
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %c9 = arith.constant 9 : index
    %c10 = arith.constant 10 : index
    %c20 = arith.constant 20 : index
    %10 = acc.bounds lowerbound(%c0 : index) upperbound(%c9 : index) stride(%c1 : index)
    %11 = acc.copyin varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) bounds(%10) -> memref<10xf32> {name = "arrayA[0:9]"}
    %12 = acc.bounds lowerbound(%c1 : index) upperbound(%c20 : index) extent(%c20 : index) stride(%c4 : index) startIdx(%c1 : index) {strideInBytes = true}
    %13 = acc.copyin varPtr(%arg2 : memref<10x20xf32>) varType(tensor<10x20xf32>) bounds(%10, %12) -> memref<10x20xf32>
    acc.parallel dataOperands(%11, %13 : memref<10xf32>, memref<10x20xf32>) {
    }
    %14 = acc.bounds lowerbound(%c4 : index) upperbound(%c9 : index) stride(%c1 : index)
    %15 = acc.copyin varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) bounds(%14) -> memref<10xf32> {dataClause = #acc<data_clause acc_copy>}
    acc.parallel dataOperands(%15 : memref<10xf32>) {
    }
    acc.copyout accPtr(%15 : memref<10xf32>) bounds(%14) to varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) {dataClause = #acc<data_clause acc_copy>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>, memref<memref<10xf32>>, memref<10x20xf32>) -> (), sym_name = "teststructureddataclauseops"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<memref<10xf32>>, %arg2: memref<10x20xf32>):
    %0 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "arrayA", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
    }) : (memref<10xf32>) -> ()
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.data"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
    }) : (memref<10xf32>) -> ()
    %2 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"(%2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
    }) : (memref<10xf32>) -> ()
    %3 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.kernels"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
    }) : (memref<10xf32>) -> ()
    %4 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1>}> ({
    }) : (memref<10xf32>) -> ()
    "acc.copyout"(%4, %arg0) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> ()
    %5 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    %6 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create>, implicit = true, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10x20xf32>}> : (memref<10x20xf32>) -> memref<10x20xf32>
    "acc.parallel"(%5, %6) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2>}> ({
    }) : (memref<10xf32>, memref<10x20xf32>) -> ()
    "acc.delete"(%5) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<10xf32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_create>, implicit = true, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<10x20xf32>) -> ()
    %7 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"(%7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
    }) : (memref<10xf32>) -> ()
    "acc.copyout"(%7, %arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> ()
    %8 = "acc.attach"(%arg1) <{dataClause = #acc<data_clause acc_attach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = memref<10xf32>}> : (memref<memref<10xf32>>) -> memref<memref<10xf32>>
    "acc.parallel"(%8) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
    }) : (memref<memref<10xf32>>) -> ()
    "acc.detach"(%8) <{dataClause = #acc<data_clause acc_attach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<memref<10xf32>>) -> ()
    %9 = "acc.copyin"(%arg0, %arg1) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<memref<10xf32>>) -> memref<10xf32>
    "acc.parallel"(%9) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
    }) : (memref<10xf32>) -> ()
    "acc.copyout"(%9, %arg0) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> ()
    %10 = "arith.constant"() <{value = 0 : index}> : () -> index
    %11 = "arith.constant"() <{value = 1 : index}> : () -> index
    %12 = "arith.constant"() <{value = 4 : index}> : () -> index
    %13 = "arith.constant"() <{value = 9 : index}> : () -> index
    %14 = "arith.constant"() <{value = 10 : index}> : () -> index
    %15 = "arith.constant"() <{value = 20 : index}> : () -> index
    %16 = "acc.bounds"(%10, %13, %11) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 0>, strideInBytes = false}> : (index, index, index) -> !acc.data_bounds_ty
    %17 = "acc.copyin"(%arg0, %16) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, name = "arrayA[0:9]", operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, !acc.data_bounds_ty) -> memref<10xf32>
    %18 = "acc.bounds"(%11, %15, %15, %12, %11) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>, strideInBytes = true}> : (index, index, index, index, index) -> !acc.data_bounds_ty
    %19 = "acc.copyin"(%arg2, %16, %18) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 2, 0>, structured = true, varType = tensor<10x20xf32>}> : (memref<10x20xf32>, !acc.data_bounds_ty, !acc.data_bounds_ty) -> memref<10x20xf32>
    "acc.parallel"(%17, %19) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2>}> ({
    }) : (memref<10xf32>, memref<10x20xf32>) -> ()
    %20 = "acc.bounds"(%12, %13, %11) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 0>, strideInBytes = false}> : (index, index, index) -> !acc.data_bounds_ty
    %21 = "acc.copyin"(%arg0, %20) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 1, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, !acc.data_bounds_ty) -> memref<10xf32>
    "acc.parallel"(%21) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
    }) : (memref<10xf32>) -> ()
    "acc.copyout"(%21, %arg0, %20) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 1, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>, !acc.data_bounds_ty) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_3 {
            input: r#"func.func @compute_region_two_dims(%data: memref<8xi32>,
                                   %reduction_var: memref<i32>) {
  %c8 = arith.constant 8 : index
  %c128 = arith.constant 128 : index
  %copyin_data = acc.copyin varPtr(%data : memref<8xi32>) -> memref<8xi32>
  %copyin_red = acc.copyin varPtr(%reduction_var : memref<i32>) -> memref<i32> {dataClause = #acc<data_clause acc_reduction>}
  acc.kernel_environment dataOperands(%copyin_data, %copyin_red : memref<8xi32>, memref<i32>) {
    %w0 = acc.par_width %c8 {par_dim = #acc.par_dim<block_x>}
    %w1 = acc.par_width %c128 {par_dim = #acc.par_dim<thread_x>}
    acc.compute_region launch(%arg0 = %w0, %arg1 = %w1)
        ins(%arg2 = %copyin_data, %arg3 = %copyin_red) : (memref<8xi32>, memref<i32>) {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %c8_inner = arith.constant 8 : index
      %c0_i32 = arith.constant 0 : i32
      %init = acc.reduction_init %arg3 <add> : memref<i32> {
        %alloca = memref.alloca() : memref<i32>
        memref.store %c0_i32, %alloca[] : memref<i32>
        acc.yield %alloca : memref<i32>
      }
      scf.parallel (%iv) = (%c0) to (%c8_inner) step (%c1) {
        %v = memref.load %arg2[%iv] : memref<8xi32>
        %cur = memref.load %init[] : memref<i32>
        %sum = arith.addi %cur, %v : i32
        memref.store %sum, %init[] : memref<i32>
        scf.reduce
      } {acc.par_dims = #acc<par_dims[block_x, thread_x]>}
      acc.reduction_combine %init into %arg3 <add> : memref<i32>
      acc.yield
    } {origin = "acc.parallel"}
  }
  acc.copyout accPtr(%copyin_red : memref<i32>) to varPtr(%reduction_var : memref<i32>) {dataClause = #acc<data_clause acc_reduction>}
  acc.delete accPtr(%copyin_data : memref<8xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @compute_region_two_dims(%arg0: memref<8xi32>, %arg1: memref<i32>) {
    %c8 = arith.constant 8 : index
    %c128 = arith.constant 128 : index
    %0 = acc.copyin varPtr(%arg0 : memref<8xi32>) -> memref<8xi32>
    %1 = acc.copyin varPtr(%arg1 : memref<i32>) -> memref<i32> {dataClause = #acc<data_clause acc_reduction>}
    acc.kernel_environment dataOperands(%0, %1 : memref<8xi32>, memref<i32>) {
      %2 = acc.par_width %c8 {par_dim = #acc.par_dim<block_x>}
      %3 = acc.par_width %c128 {par_dim = #acc.par_dim<thread_x>}
      acc.compute_region launch(%arg2 = %2, %arg3 = %3) ins(%arg4 = %0, %arg5 = %1) : (memref<8xi32>, memref<i32>) {
        %c0 = arith.constant 0 : index
        %c1 = arith.constant 1 : index
        %c8_0 = arith.constant 8 : index
        %c0_i32 = arith.constant 0 : i32
        %4 = acc.reduction_init %arg5 <add> : memref<i32> {
          %alloca = memref.alloca() : memref<i32>
          memref.store %c0_i32, %alloca[] : memref<i32>
          acc.yield %alloca : memref<i32>
        }
        scf.parallel (%arg6) = (%c0) to (%c8_0) step (%c1) {
          %5 = memref.load %arg4[%arg6] : memref<8xi32>
          %6 = memref.load %4[] : memref<i32>
          %7 = arith.addi %6, %5 : i32
          memref.store %7, %4[] : memref<i32>
          scf.reduce 
        } {acc.par_dims = #acc<par_dims[block_x, thread_x]>}
        acc.reduction_combine %4 into %arg5 <add> : memref<i32>
        acc.yield
      } {origin = "acc.parallel"}
    }
    acc.copyout accPtr(%1 : memref<i32>) to varPtr(%arg1 : memref<i32>) {dataClause = #acc<data_clause acc_reduction>}
    acc.delete accPtr(%0 : memref<8xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>, memref<i32>) -> (), sym_name = "compute_region_two_dims"}> ({
  ^bb0(%arg0: memref<8xi32>, %arg1: memref<i32>):
    %0 = "arith.constant"() <{value = 8 : index}> : () -> index
    %1 = "arith.constant"() <{value = 128 : index}> : () -> index
    %2 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<8xi32>) -> memref<8xi32>
    %3 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.kernel_environment"(%2, %3) <{operandSegmentSizes = array<i32: 2, 0, 0, 0>}> ({
      %4 = "acc.par_width"(%0) <{par_dim = #acc.par_dim<block_x>}> : (index) -> index
      %5 = "acc.par_width"(%1) <{par_dim = #acc.par_dim<thread_x>}> : (index) -> index
      "acc.compute_region"(%4, %5, %2, %3) <{operandSegmentSizes = array<i32: 2, 2, 0>, origin = "acc.parallel"}> ({
      ^bb0(%arg2: index, %arg3: index, %arg4: memref<8xi32>, %arg5: memref<i32>):
        %6 = "arith.constant"() <{value = 0 : index}> : () -> index
        %7 = "arith.constant"() <{value = 1 : index}> : () -> index
        %8 = "arith.constant"() <{value = 8 : index}> : () -> index
        %9 = "arith.constant"() <{value = 0 : i32}> : () -> i32
        %10 = "acc.reduction_init"(%arg5) <{reductionOperator = #acc.reduction_operator<add>}> ({
          %14 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
          "memref.store"(%9, %14) : (i32, memref<i32>) -> ()
          "acc.yield"(%14) : (memref<i32>) -> ()
        }) : (memref<i32>) -> memref<i32>
        "scf.parallel"(%6, %8, %7) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        ^bb0(%arg6: index):
          %11 = "memref.load"(%arg4, %arg6) : (memref<8xi32>, index) -> i32
          %12 = "memref.load"(%10) : (memref<i32>) -> i32
          %13 = "arith.addi"(%12, %11) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
          "memref.store"(%13, %10) : (i32, memref<i32>) -> ()
          "scf.reduce"() : () -> ()
        }) {acc.par_dims = #acc<par_dims[block_x, thread_x]>} : (index, index, index) -> ()
        "acc.reduction_combine"(%arg5, %10) <{reductionOperator = #acc.reduction_operator<add>}> : (memref<i32>, memref<i32>) -> ()
        "acc.yield"() : () -> ()
      }) : (index, index, memref<8xi32>, memref<i32>) -> ()
    }) : (memref<8xi32>, memref<i32>) -> ()
    "acc.copyout"(%3, %arg1) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<i32>, memref<i32>) -> ()
    "acc.delete"(%2) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<8xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_4 {
            input: r#"func.func @testdeclareop(%a: memref<f32>, %b: memref<f32>, %c: memref<f32>) -> () {
  %0 = acc.copyin varPtr(%a : memref<f32>) -> memref<f32>
  // copyin(zero)
  %1 = acc.copyin varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
  // copy
  %2 = acc.copyin varPtr(%c : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copy>}
  acc.declare_enter dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)

  %3 = acc.create varPtr(%a : memref<f32>) -> memref<f32>
  // copyout
  %4 = acc.create varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
  %5 = acc.present varPtr(%c : memref<f32>) -> memref<f32>
  acc.declare_enter dataOperands(%3, %4, %5 : memref<f32>, memref<f32>, memref<f32>)

  %6 = acc.deviceptr varPtr(%a : memref<f32>) -> memref<f32>
  %7 = acc.declare_device_resident varPtr(%b : memref<f32>) -> memref<f32>
  %8 = acc.declare_link varPtr(%c : memref<f32>) -> memref<f32>
  acc.declare_enter dataOperands(%6, %7, %8 : memref<f32>, memref<f32>, memref<f32>)

  acc.declare_exit dataOperands(%7, %8 : memref<f32>, memref<f32>)
  acc.delete accPtr(%7 : memref<f32>) {dataClause = #acc<data_clause acc_declare_device_resident> }
  acc.delete accPtr(%8 : memref<f32>) {dataClause = #acc<data_clause acc_declare_link> }

  acc.declare_exit dataOperands(%3, %4, %5 : memref<f32>, memref<f32>, memref<f32>)
  acc.delete accPtr(%3 : memref<f32>) {dataClause = #acc<data_clause acc_create> }
  acc.copyout accPtr(%4 : memref<f32>) to varPtr(%b : memref<f32>)
  acc.delete accPtr(%5 : memref<f32>) {dataClause = #acc<data_clause acc_present> }

  acc.declare_exit dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
  acc.delete accPtr(%0 : memref<f32>) {dataClause = #acc<data_clause acc_copyin> }
  acc.delete accPtr(%1 : memref<f32>) {dataClause = #acc<data_clause acc_copyin_readonly> }
  acc.copyout accPtr(%2 : memref<f32>) to varPtr(%c : memref<f32>) { dataClause = #acc<data_clause acc_copy> }

  return
}
"#,
            custom: r#"module {
  func.func @testdeclareop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %0 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %1 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %2 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copy>}
    %3 = acc.declare_enter dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    %4 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32>
    %5 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %6 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    %7 = acc.declare_enter dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    %8 = acc.deviceptr varPtr(%arg0 : memref<f32>) -> memref<f32>
    %9 = acc.declare_device_resident varPtr(%arg1 : memref<f32>) -> memref<f32>
    %10 = acc.declare_link varPtr(%arg2 : memref<f32>) -> memref<f32>
    %11 = acc.declare_enter dataOperands(%8, %9, %10 : memref<f32>, memref<f32>, memref<f32>)
    acc.declare_exit dataOperands(%9, %10 : memref<f32>, memref<f32>)
    acc.delete accPtr(%9 : memref<f32>) {dataClause = #acc<data_clause acc_declare_device_resident>}
    acc.delete accPtr(%10 : memref<f32>) {dataClause = #acc<data_clause acc_declare_link>}
    acc.declare_exit dataOperands(%4, %5, %6 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%4 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
    acc.copyout accPtr(%5 : memref<f32>) to varPtr(%arg1 : memref<f32>)
    acc.delete accPtr(%6 : memref<f32>) {dataClause = #acc<data_clause acc_present>}
    acc.declare_exit dataOperands(%0, %1, %2 : memref<f32>, memref<f32>, memref<f32>)
    acc.delete accPtr(%0 : memref<f32>) {dataClause = #acc<data_clause acc_copyin>}
    acc.delete accPtr(%1 : memref<f32>) {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.copyout accPtr(%2 : memref<f32>) to varPtr(%arg2 : memref<f32>) {dataClause = #acc<data_clause acc_copy>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdeclareop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %2 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %3 = "acc.declare_enter"(%0, %1, %2) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %4 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %6 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.declare_enter"(%4, %5, %6) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    %8 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %9 = "acc.declare_device_resident"(%arg1) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.declare_link"(%arg2) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.declare_enter"(%8, %9, %10) : (memref<f32>, memref<f32>, memref<f32>) -> !acc.declare_token
    "acc.declare_exit"(%9, %10) <{operandSegmentSizes = array<i32: 0, 2>}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%9) <{dataClause = #acc<data_clause acc_declare_device_resident>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%10) <{dataClause = #acc<data_clause acc_declare_link>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%4, %5, %6) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%4) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%5, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.delete"(%6) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.declare_exit"(%0, %1, %2) <{operandSegmentSizes = array<i32: 0, 3>}> : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.copyout"(%2, %arg2) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_5 {
            input: r#"acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %0 = memref.alloc() : memref<10xf32>
  acc.yield %0 : memref<10xf32>
} destroy {
^bb0(%arg0: memref<10xf32>):
  memref.dealloc %arg0 : memref<10xf32> 
  acc.terminator
}

acc.private.recipe @privatization_memref_10_10_f32 : memref<10x10xf32> init {
^bb0(%arg0: memref<10x10xf32>):
  %0 = memref.alloc() : memref<10x10xf32>
  acc.yield %0 : memref<10x10xf32>
} destroy {
^bb0(%arg0: memref<10x10xf32>):
  memref.dealloc %arg0 : memref<10x10xf32> 
  acc.terminator
}

acc.firstprivate.recipe @firstprivatization_memref_10xf32 : memref<10xf32> init {
^bb0(%arg0: memref<10xf32>):
  %0 = memref.alloc() : memref<10xf32>
  acc.yield %0 : memref<10xf32>
} copy {
^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>):
  acc.terminator
} destroy {
^bb0(%arg0: memref<10xf32>):
  memref.dealloc %arg0 : memref<10xf32> 
  acc.terminator
}

acc.reduction.recipe @reduction_add_i64 : i64 reduction_operator<add> init {
^bb0(%0: i64):
  %1 = arith.constant 0 : i64
  acc.yield %1 : i64
} combiner {
^bb0(%0: i64, %1: i64):
  %2 = arith.addi %0, %1 : i64
  acc.yield %2 : i64
}

acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator<add> init {
^bb0(%arg0: memref<i64>):
  %0 = memref.alloca() : memref<i64>
  %c0 = arith.constant 0 : i64
  memref.store %c0, %0[] : memref<i64>
  acc.yield %0 : memref<i64>
} combiner {
^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
  %0 = memref.load %arg0[] : memref<i64>
  %1 = memref.load %arg1[] : memref<i64>
  %2 = arith.addi %0, %1 : i64
  memref.store %2, %arg0[] : memref<i64>
  acc.terminator
}


func.func @testserialop(%a: memref<10xf32>, %b: memref<10xf32>, %c: memref<10x10xf32>) -> () {
  %i64value = arith.constant 1 : i64
  %i32value = arith.constant 1 : i32
  %idxValue = arith.constant 1 : index
  acc.serial async(%i64value: i64) {
  }
  acc.serial async(%i32value: i32) {
  }
  acc.serial async(%idxValue: index) {
  }
  acc.serial wait({%i64value: i64}) {
  }
  acc.serial wait({%i32value: i32}) {
  }
  acc.serial wait({%idxValue: index}) {
  }
  acc.serial wait({%i64value : i64, %i32value : i32, %idxValue : index}) {
  }
  %firstprivate = acc.firstprivate varPtr(%b : memref<10xf32>) recipe(@firstprivatization_memref_10xf32) -> memref<10xf32>
  %c_private = acc.private varPtr(%c : memref<10x10xf32>) recipe(@privatization_memref_10_10_f32) -> memref<10x10xf32>
  acc.serial private(%c_private : memref<10x10xf32>) firstprivate(%firstprivate : memref<10xf32>) {
  }
  %copyinfromcopy = acc.copyin varPtr(%a : memref<10xf32>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copy>}
  acc.serial dataOperands(%copyinfromcopy : memref<10xf32>) {
  }
  %i64mem = memref.alloca() : memref<i64>
  memref.store %i64value, %i64mem[] : memref<i64>
  %i64reduction = acc.reduction varPtr(%i64mem : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
  acc.serial reduction(%i64reduction : memref<i64>) {
  }
  acc.serial combined(loop) {
    acc.loop combined(serial) control(%arg3 : index) = (%idxValue : index) to (%idxValue : index) step (%idxValue : index) {
      acc.yield
    } attributes {seq = [#acc.device_type<none>]}
    acc.terminator
  }
  acc.serial {
  } attributes {defaultAttr = #acc<defaultvalue none>}
  acc.serial {
  } attributes {defaultAttr = #acc<defaultvalue present>}
  acc.serial {
  } attributes {asyncAttr}
  acc.serial {
  } attributes {waitAttr}
  acc.serial {
  } attributes {selfAttr}
  acc.serial {
    acc.yield
  } attributes {selfAttr}
  return
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_10_f32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    memref.dealloc %arg0 : memref<10xf32>
    acc.terminator
  }
  acc.private.recipe @privatization_memref_10_10_f32 : memref<10x10xf32> init {
  ^bb0(%arg0: memref<10x10xf32>):
    %alloc = memref.alloc() : memref<10x10xf32>
    acc.yield %alloc : memref<10x10xf32>
  } destroy {
  ^bb0(%arg0: memref<10x10xf32>):
    memref.dealloc %arg0 : memref<10x10xf32>
    acc.terminator
  }
  acc.firstprivate.recipe @firstprivatization_memref_10xf32 : memref<10xf32> init {
  ^bb0(%arg0: memref<10xf32>):
    %alloc = memref.alloc() : memref<10xf32>
    acc.yield %alloc : memref<10xf32>
  } copy {
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>):
    acc.terminator
  } destroy {
  ^bb0(%arg0: memref<10xf32>):
    memref.dealloc %arg0 : memref<10xf32>
    acc.terminator
  }
  acc.reduction.recipe @reduction_add_i64 : i64 reduction_operator <add> init {
  ^bb0(%arg0: i64):
    %c0_i64 = arith.constant 0 : i64
    acc.yield %c0_i64 : i64
  } combiner {
  ^bb0(%arg0: i64, %arg1: i64):
    %0 = arith.addi %arg0, %arg1 : i64
    acc.yield %0 : i64
  }
  acc.reduction.recipe @reduction_add_memref_i64 : memref<i64> reduction_operator <add> init {
  ^bb0(%arg0: memref<i64>):
    %alloca = memref.alloca() : memref<i64>
    %c0_i64 = arith.constant 0 : i64
    memref.store %c0_i64, %alloca[] : memref<i64>
    acc.yield %alloca : memref<i64>
  } combiner {
  ^bb0(%arg0: memref<i64>, %arg1: memref<i64>):
    %0 = memref.load %arg0[] : memref<i64>
    %1 = memref.load %arg1[] : memref<i64>
    %2 = arith.addi %0, %1 : i64
    memref.store %2, %arg0[] : memref<i64>
    acc.terminator
  }
  func.func @testserialop(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10x10xf32>) {
    %c1_i64 = arith.constant 1 : i64
    %c1_i32 = arith.constant 1 : i32
    %c1 = arith.constant 1 : index
    acc.serial async(%c1_i64 : i64) {
    }
    acc.serial async(%c1_i32 : i32) {
    }
    acc.serial async(%c1 : index) {
    }
    acc.serial wait({%c1_i64 : i64}) {
    }
    acc.serial wait({%c1_i32 : i32}) {
    }
    acc.serial wait({%c1 : index}) {
    }
    acc.serial wait({%c1_i64 : i64, %c1_i32 : i32, %c1 : index}) {
    }
    %0 = acc.firstprivate varPtr(%arg1 : memref<10xf32>) recipe(@firstprivatization_memref_10xf32) -> memref<10xf32>
    %1 = acc.private varPtr(%arg2 : memref<10x10xf32>) recipe(@privatization_memref_10_10_f32) -> memref<10x10xf32>
    acc.serial firstprivate(%0 : memref<10xf32>) private(%1 : memref<10x10xf32>) {
    }
    %2 = acc.copyin varPtr(%arg0 : memref<10xf32>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copy>}
    acc.serial dataOperands(%2 : memref<10xf32>) {
    }
    %alloca = memref.alloca() : memref<i64>
    memref.store %c1_i64, %alloca[] : memref<i64>
    %3 = acc.reduction varPtr(%alloca : memref<i64>) recipe(@reduction_add_memref_i64) -> memref<i64>
    acc.serial reduction(%3 : memref<i64>) {
    }
    acc.serial combined(loop) {
      acc.loop combined(serial) control(%arg3 : index) = (%c1 : index) to (%c1 : index)  step (%c1 : index) {
        acc.yield
      } attributes {seq = [#acc.device_type<none>]}
      acc.terminator
    }
    acc.serial {
    } attributes {defaultAttr = #acc<defaultvalue none>}
    acc.serial {
    } attributes {defaultAttr = #acc<defaultvalue present>}
    acc.serial {
    } attributes {asyncAttr}
    acc.serial {
    } attributes {waitAttr}
    acc.serial {
    } attributes {selfAttr}
    acc.serial {
      acc.yield
    } attributes {selfAttr}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_f32", type = memref<10xf32>}> ({
  ^bb0(%arg17: memref<10xf32>):
    %17 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%17) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg16: memref<10xf32>):
    "memref.dealloc"(%arg16) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.private.recipe"() <{sym_name = "privatization_memref_10_10_f32", type = memref<10x10xf32>}> ({
  ^bb0(%arg15: memref<10x10xf32>):
    %16 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10x10xf32>
    "acc.yield"(%16) : (memref<10x10xf32>) -> ()
  }, {
  ^bb0(%arg14: memref<10x10xf32>):
    "memref.dealloc"(%arg14) : (memref<10x10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.firstprivate.recipe"() <{sym_name = "firstprivatization_memref_10xf32", type = memref<10xf32>}> ({
  ^bb0(%arg13: memref<10xf32>):
    %15 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    "acc.yield"(%15) : (memref<10xf32>) -> ()
  }, {
  ^bb0(%arg11: memref<10xf32>, %arg12: memref<10xf32>):
    "acc.terminator"() : () -> ()
  }, {
  ^bb0(%arg10: memref<10xf32>):
    "memref.dealloc"(%arg10) : (memref<10xf32>) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_i64", type = i64}> ({
  ^bb0(%arg9: i64):
    %14 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    "acc.yield"(%14) : (i64) -> ()
  }, {
  ^bb0(%arg7: i64, %arg8: i64):
    %13 = "arith.addi"(%arg7, %arg8) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "acc.yield"(%13) : (i64) -> ()
  }, {
  }) : () -> ()
  "acc.reduction.recipe"() <{reductionOperator = #acc.reduction_operator<add>, sym_name = "reduction_add_memref_i64", type = memref<i64>}> ({
  ^bb0(%arg6: memref<i64>):
    %11 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    %12 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    "memref.store"(%12, %11) : (i64, memref<i64>) -> ()
    "acc.yield"(%11) : (memref<i64>) -> ()
  }, {
  ^bb0(%arg4: memref<i64>, %arg5: memref<i64>):
    %8 = "memref.load"(%arg4) : (memref<i64>) -> i64
    %9 = "memref.load"(%arg5) : (memref<i64>) -> i64
    %10 = "arith.addi"(%8, %9) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "memref.store"(%10, %arg4) : (i64, memref<i64>) -> ()
    "acc.terminator"() : () -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<10xf32>, memref<10xf32>, memref<10x10xf32>) -> (), sym_name = "testserialop"}> ({
  ^bb0(%arg0: memref<10xf32>, %arg1: memref<10xf32>, %arg2: memref<10x10xf32>):
    %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    "acc.serial"(%0) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : (i64) -> ()
    "acc.serial"(%1) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : (i32) -> ()
    "acc.serial"(%2) <{asyncOperandsDeviceType = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : (index) -> ()
    "acc.serial"(%0) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
    }) : (i64) -> ()
    "acc.serial"(%1) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
    }) : (i32) -> ()
    "acc.serial"(%2) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
    }) : (index) -> ()
    "acc.serial"(%0, %1, %2) <{hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 3, 0, 0, 0, 0, 0, 0>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 3>}> ({
    }) : (i64, i32, index) -> ()
    %3 = "acc.firstprivate"(%arg1) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @firstprivatization_memref_10xf32, structured = true, varType = f32}> : (memref<10xf32>) -> memref<10xf32>
    %4 = "acc.private"(%arg2) <{dataClause = #acc<data_clause acc_private>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_10_10_f32, structured = true, varType = f32}> : (memref<10x10xf32>) -> memref<10x10xf32>
    "acc.serial"(%4, %3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 1, 0>}> ({
    }) : (memref<10x10xf32>, memref<10xf32>) -> ()
    %5 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<10xf32>) -> memref<10xf32>
    "acc.serial"(%5) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1>}> ({
    }) : (memref<10xf32>) -> ()
    %6 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i64>
    "memref.store"(%0, %6) : (i64, memref<i64>) -> ()
    %7 = "acc.reduction"(%6) <{dataClause = #acc<data_clause acc_reduction>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @reduction_add_memref_i64, structured = true, varType = i64}> : (memref<i64>) -> memref<i64>
    "acc.serial"(%7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    }) : (memref<i64>) -> ()
    "acc.serial"() <{combined, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "acc.loop"(%2, %2, %2) <{combined = #acc.combined_constructs<serial_loop>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>, seq = [#acc.device_type<none>]}> ({
      ^bb0(%arg3: index):
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : () -> ()
    "acc.serial"() <{defaultAttr = #acc<defaultvalue none>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : () -> ()
    "acc.serial"() <{defaultAttr = #acc<defaultvalue present>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) : () -> ()
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) {asyncAttr} : () -> ()
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
    }) {waitAttr} : () -> ()
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>, selfAttr}> ({
    }) : () -> ()
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>, selfAttr}> ({
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_6 {
            input: r#"func.func @predicate_region_gang_redundant_setup(%idx: memref<i32>, %table: memref<10xi32>) {
  %c3 = arith.constant 3 : index
  %c16 = arith.constant 16 : index
  %copy_idx = acc.copyin varPtr(%idx : memref<i32>) -> memref<i32> {dataClause = #acc<data_clause acc_copy>}
  %copy_table = acc.copyin varPtr(%table : memref<10xi32>) -> memref<10xi32>
  acc.kernel_environment dataOperands(%copy_idx, %copy_table : memref<i32>, memref<10xi32>) {
    %w_gang = acc.par_width %c3 {par_dim = #acc.par_dim<block_x>}
    %w_vector = acc.par_width %c16 {par_dim = #acc.par_dim<thread_x>}
    acc.compute_region launch(%arg0 = %w_gang, %arg1 = %w_vector)
        ins(%arg2 = %copy_idx, %arg3 = %copy_table) : (memref<i32>, memref<10xi32>) {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %c10 = arith.constant 10 : index
      %v = memref.load %arg3[%c0] : memref<10xi32>
      acc.predicate_region {
        memref.store %v, %arg2[] : memref<i32>
      }
      scf.parallel (%i) = (%c1) to (%c10) step (%c1) {
        %i_val = memref.load %arg2[] : memref<i32>
        %twice = arith.addi %i_val, %i_val : i32
        memref.store %twice, %arg2[] : memref<i32>
        scf.parallel (%j) = (%c1) to (%c10) step (%c1) {
          scf.reduce
        } {acc.par_dims = #acc<par_dims[thread_x]>}
        scf.reduce
      } {acc.par_dims = #acc<par_dims[block_x]>}
      acc.yield
    } {origin = "acc.kernels"}
  }
  acc.copyout accPtr(%copy_idx : memref<i32>) to varPtr(%idx : memref<i32>) {dataClause = #acc<data_clause acc_copy>}
  acc.delete accPtr(%copy_table : memref<10xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @predicate_region_gang_redundant_setup(%arg0: memref<i32>, %arg1: memref<10xi32>) {
    %c3 = arith.constant 3 : index
    %c16 = arith.constant 16 : index
    %0 = acc.copyin varPtr(%arg0 : memref<i32>) -> memref<i32> {dataClause = #acc<data_clause acc_copy>}
    %1 = acc.copyin varPtr(%arg1 : memref<10xi32>) -> memref<10xi32>
    acc.kernel_environment dataOperands(%0, %1 : memref<i32>, memref<10xi32>) {
      %2 = acc.par_width %c3 {par_dim = #acc.par_dim<block_x>}
      %3 = acc.par_width %c16 {par_dim = #acc.par_dim<thread_x>}
      acc.compute_region launch(%arg2 = %2, %arg3 = %3) ins(%arg4 = %0, %arg5 = %1) : (memref<i32>, memref<10xi32>) {
        %c0 = arith.constant 0 : index
        %c1 = arith.constant 1 : index
        %c10 = arith.constant 10 : index
        %4 = memref.load %arg5[%c0] : memref<10xi32>
        acc.predicate_region {
          memref.store %4, %arg4[] : memref<i32>
        }
        scf.parallel (%arg6) = (%c1) to (%c10) step (%c1) {
          %5 = memref.load %arg4[] : memref<i32>
          %6 = arith.addi %5, %5 : i32
          memref.store %6, %arg4[] : memref<i32>
          scf.parallel (%arg7) = (%c1) to (%c10) step (%c1) {
            scf.reduce 
          } {acc.par_dims = #acc<par_dims[thread_x]>}
          scf.reduce 
        } {acc.par_dims = #acc<par_dims[block_x]>}
        acc.yield
      } {origin = "acc.kernels"}
    }
    acc.copyout accPtr(%0 : memref<i32>) to varPtr(%arg0 : memref<i32>) {dataClause = #acc<data_clause acc_copy>}
    acc.delete accPtr(%1 : memref<10xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<10xi32>) -> (), sym_name = "predicate_region_gang_redundant_setup"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<10xi32>):
    %0 = "arith.constant"() <{value = 3 : index}> : () -> index
    %1 = "arith.constant"() <{value = 16 : index}> : () -> index
    %2 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    %3 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<10xi32>) -> memref<10xi32>
    "acc.kernel_environment"(%2, %3) <{operandSegmentSizes = array<i32: 2, 0, 0, 0>}> ({
      %4 = "acc.par_width"(%0) <{par_dim = #acc.par_dim<block_x>}> : (index) -> index
      %5 = "acc.par_width"(%1) <{par_dim = #acc.par_dim<thread_x>}> : (index) -> index
      "acc.compute_region"(%4, %5, %2, %3) <{operandSegmentSizes = array<i32: 2, 2, 0>, origin = "acc.kernels"}> ({
      ^bb0(%arg2: index, %arg3: index, %arg4: memref<i32>, %arg5: memref<10xi32>):
        %6 = "arith.constant"() <{value = 0 : index}> : () -> index
        %7 = "arith.constant"() <{value = 1 : index}> : () -> index
        %8 = "arith.constant"() <{value = 10 : index}> : () -> index
        %9 = "memref.load"(%arg5, %6) : (memref<10xi32>, index) -> i32
        "acc.predicate_region"() ({
          "memref.store"(%9, %arg4) : (i32, memref<i32>) -> ()
        }) : () -> ()
        "scf.parallel"(%7, %8, %7) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        ^bb0(%arg6: index):
          %10 = "memref.load"(%arg4) : (memref<i32>) -> i32
          %11 = "arith.addi"(%10, %10) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
          "memref.store"(%11, %arg4) : (i32, memref<i32>) -> ()
          "scf.parallel"(%7, %8, %7) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
          ^bb0(%arg7: index):
            "scf.reduce"() : () -> ()
          }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index) -> ()
          "scf.reduce"() : () -> ()
        }) {acc.par_dims = #acc<par_dims[block_x]>} : (index, index, index) -> ()
        "acc.yield"() : () -> ()
      }) : (index, index, memref<i32>, memref<10xi32>) -> ()
    }) : (memref<i32>, memref<10xi32>) -> ()
    "acc.copyout"(%2, %arg0) <{dataClause = #acc<data_clause acc_copy>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<i32>, memref<i32>) -> ()
    "acc.delete"(%3) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<10xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_7 {
            input: r#"func.func @testdataop(%a: memref<f32>, %b: memref<f32>, %c: memref<f32>) -> () {
  %ifCond = arith.constant true

  %0 = acc.present varPtr(%a : memref<f32>) -> memref<f32>
  acc.data if(%ifCond) dataOperands(%0 : memref<f32>) {
  }

  %1 = acc.present varPtr(%a : memref<f32>) -> memref<f32>
  acc.data dataOperands(%1 : memref<f32>) if(%ifCond) {
  }

  %2 = acc.present varPtr(%a : memref<f32>) -> memref<f32>
  %3 = acc.present varPtr(%b : memref<f32>) -> memref<f32>
  %4 = acc.present varPtr(%c : memref<f32>) -> memref<f32>
  acc.data dataOperands(%2, %3, %4 : memref<f32>, memref<f32>, memref<f32>) {
  }

  %5 = acc.copyin varPtr(%a : memref<f32>) -> memref<f32>
  %6 = acc.copyin varPtr(%b : memref<f32>) -> memref<f32>
  %7 = acc.copyin varPtr(%c : memref<f32>) -> memref<f32>
  acc.data dataOperands(%5, %6, %7 : memref<f32>, memref<f32>, memref<f32>) {
  }

  %8 = acc.copyin varPtr(%a : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
  %9 = acc.copyin varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
  %10 = acc.copyin varPtr(%c : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
  acc.data dataOperands(%8, %9, %10 : memref<f32>, memref<f32>, memref<f32>) {
  }

  %11 = acc.create varPtr(%a : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
  %12 = acc.create varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
  %13 = acc.create varPtr(%c : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
  acc.data dataOperands(%11, %12, %13 : memref<f32>, memref<f32>, memref<f32>) {
  }
  acc.copyout accPtr(%11 : memref<f32>) to varPtr(%a : memref<f32>)
  acc.copyout accPtr(%12 : memref<f32>) to varPtr(%b : memref<f32>)
  acc.copyout accPtr(%13 : memref<f32>) to varPtr(%c : memref<f32>)

  %14 = acc.create varPtr(%a : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
  %15 = acc.create varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
  %16 = acc.create varPtr(%c : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
  acc.data dataOperands(%14, %15, %16 : memref<f32>, memref<f32>, memref<f32>) {
  }
  acc.copyout accPtr(%14 : memref<f32>) to varPtr(%a : memref<f32>) {dataClause = #acc<data_clause acc_copyout_zero>}
  acc.copyout accPtr(%15 : memref<f32>) to varPtr(%b : memref<f32>) {dataClause = #acc<data_clause acc_copyout_zero>}
  acc.copyout accPtr(%16 : memref<f32>) to varPtr(%c : memref<f32>) {dataClause = #acc<data_clause acc_copyout_zero>}

  %17 = acc.create varPtr(%a : memref<f32>) -> memref<f32>
  %18 = acc.create varPtr(%b : memref<f32>) -> memref<f32>
  %19 = acc.create varPtr(%c : memref<f32>) -> memref<f32>
  acc.data dataOperands(%17, %18, %19 : memref<f32>, memref<f32>, memref<f32>) {
  }
  acc.delete accPtr(%17 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
  acc.delete accPtr(%18 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
  acc.delete accPtr(%19 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
  
  %20 = acc.create varPtr(%a : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
  %21 = acc.create varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
  %22 = acc.create varPtr(%c : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
  acc.data dataOperands(%20, %21, %22 : memref<f32>, memref<f32>, memref<f32>) {
  }
  acc.delete accPtr(%20 : memref<f32>) {dataClause = #acc<data_clause acc_create_zero>}
  acc.delete accPtr(%21 : memref<f32>) {dataClause = #acc<data_clause acc_create_zero>}
  acc.delete accPtr(%22 : memref<f32>) {dataClause = #acc<data_clause acc_create_zero>}

  %23 = acc.nocreate varPtr(%a : memref<f32>) -> memref<f32>
  %24 = acc.nocreate varPtr(%b : memref<f32>) -> memref<f32>
  %25 = acc.nocreate varPtr(%c : memref<f32>) -> memref<f32>
  acc.data dataOperands(%23, %24, %25 : memref<f32>, memref<f32>, memref<f32>) {
  }

  %26 = acc.deviceptr varPtr(%a : memref<f32>) -> memref<f32>
  %27 = acc.deviceptr varPtr(%b : memref<f32>) -> memref<f32>
  %28 = acc.deviceptr varPtr(%c : memref<f32>) -> memref<f32>
  acc.data dataOperands(%26, %27, %28 : memref<f32>, memref<f32>, memref<f32>) {
  }

  %29 = acc.attach varPtr(%a : memref<f32>) -> memref<f32>
  %30 = acc.attach varPtr(%b : memref<f32>) -> memref<f32>
  %31 = acc.attach varPtr(%c : memref<f32>) -> memref<f32>
  acc.data dataOperands(%29, %30, %31 : memref<f32>, memref<f32>, memref<f32>) {
  }

  %32 = acc.copyin varPtr(%a : memref<f32>) -> memref<f32>
  %33 = acc.create varPtr(%b : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
  %34 = acc.present varPtr(%c : memref<f32>) -> memref<f32>
  acc.data dataOperands(%32, %33, %34 : memref<f32>, memref<f32>, memref<f32>) {
  }
  acc.copyout accPtr(%33 : memref<f32>) to varPtr(%b : memref<f32>)

  %35 = acc.present varPtr(%a : memref<f32>) -> memref<f32>
  acc.data dataOperands(%35 : memref<f32>) {
  } attributes { defaultAttr = #acc<defaultvalue none> }
  

  %36 = acc.present varPtr(%a : memref<f32>) -> memref<f32>
  acc.data dataOperands(%36 : memref<f32>) {
  } attributes { defaultAttr = #acc<defaultvalue present> }

  acc.data {
  } attributes { defaultAttr = #acc<defaultvalue none> }

  acc.data async {
  } attributes { defaultAttr = #acc<defaultvalue none> }

  %a1 = arith.constant 1 : i64
  acc.data async(%a1 : i64) {
  } attributes { defaultAttr = #acc<defaultvalue none> }

  acc.data wait {
  } attributes { defaultAttr = #acc<defaultvalue none> }

  %w1 = arith.constant 1 : i64
  acc.data wait({%w1 : i64}) {
  } attributes { defaultAttr = #acc<defaultvalue none> }

  %wd1 = arith.constant 1 : i64
  acc.data wait({devnum: %wd1 : i64, %w1 : i64}) {
  } attributes { defaultAttr = #acc<defaultvalue none> }

  return
}
"#,
            custom: r#"module {
  func.func @testdataop(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>) {
    %true = arith.constant true
    %0 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.data if(%true) dataOperands(%0 : memref<f32>) {
    }
    %1 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.data if(%true) dataOperands(%1 : memref<f32>) {
    }
    %2 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    %3 = acc.present varPtr(%arg1 : memref<f32>) -> memref<f32>
    %4 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%2, %3, %4 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %5 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %6 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32>
    %7 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%5, %6, %7 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %8 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %9 = acc.copyin varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    %10 = acc.copyin varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyin_readonly>}
    acc.data dataOperands(%8, %9, %10 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %11 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %12 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %13 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    acc.data dataOperands(%11, %12, %13 : memref<f32>, memref<f32>, memref<f32>) {
    }
    acc.copyout accPtr(%11 : memref<f32>) to varPtr(%arg0 : memref<f32>)
    acc.copyout accPtr(%12 : memref<f32>) to varPtr(%arg1 : memref<f32>)
    acc.copyout accPtr(%13 : memref<f32>) to varPtr(%arg2 : memref<f32>)
    %14 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %15 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    %16 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout_zero>}
    acc.data dataOperands(%14, %15, %16 : memref<f32>, memref<f32>, memref<f32>) {
    }
    acc.copyout accPtr(%14 : memref<f32>) to varPtr(%arg0 : memref<f32>) {dataClause = #acc<data_clause acc_copyout_zero>}
    acc.copyout accPtr(%15 : memref<f32>) to varPtr(%arg1 : memref<f32>) {dataClause = #acc<data_clause acc_copyout_zero>}
    acc.copyout accPtr(%16 : memref<f32>) to varPtr(%arg2 : memref<f32>) {dataClause = #acc<data_clause acc_copyout_zero>}
    %17 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32>
    %18 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32>
    %19 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%17, %18, %19 : memref<f32>, memref<f32>, memref<f32>) {
    }
    acc.delete accPtr(%17 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
    acc.delete accPtr(%18 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
    acc.delete accPtr(%19 : memref<f32>) {dataClause = #acc<data_clause acc_create>}
    %20 = acc.create varPtr(%arg0 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %21 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    %22 = acc.create varPtr(%arg2 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_create_zero>}
    acc.data dataOperands(%20, %21, %22 : memref<f32>, memref<f32>, memref<f32>) {
    }
    acc.delete accPtr(%20 : memref<f32>) {dataClause = #acc<data_clause acc_create_zero>}
    acc.delete accPtr(%21 : memref<f32>) {dataClause = #acc<data_clause acc_create_zero>}
    acc.delete accPtr(%22 : memref<f32>) {dataClause = #acc<data_clause acc_create_zero>}
    %23 = acc.nocreate varPtr(%arg0 : memref<f32>) -> memref<f32>
    %24 = acc.nocreate varPtr(%arg1 : memref<f32>) -> memref<f32>
    %25 = acc.nocreate varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%23, %24, %25 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %26 = acc.deviceptr varPtr(%arg0 : memref<f32>) -> memref<f32>
    %27 = acc.deviceptr varPtr(%arg1 : memref<f32>) -> memref<f32>
    %28 = acc.deviceptr varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%26, %27, %28 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %29 = acc.attach varPtr(%arg0 : memref<f32>) -> memref<f32>
    %30 = acc.attach varPtr(%arg1 : memref<f32>) -> memref<f32>
    %31 = acc.attach varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%29, %30, %31 : memref<f32>, memref<f32>, memref<f32>) {
    }
    %32 = acc.copyin varPtr(%arg0 : memref<f32>) -> memref<f32>
    %33 = acc.create varPtr(%arg1 : memref<f32>) -> memref<f32> {dataClause = #acc<data_clause acc_copyout>}
    %34 = acc.present varPtr(%arg2 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%32, %33, %34 : memref<f32>, memref<f32>, memref<f32>) {
    }
    acc.copyout accPtr(%33 : memref<f32>) to varPtr(%arg1 : memref<f32>)
    %35 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%35 : memref<f32>) {
    } attributes {defaultAttr = #acc<defaultvalue none>}
    %36 = acc.present varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.data dataOperands(%36 : memref<f32>) {
    } attributes {defaultAttr = #acc<defaultvalue present>}
    acc.data {
    } attributes {defaultAttr = #acc<defaultvalue none>}
    acc.data async {
    } attributes {defaultAttr = #acc<defaultvalue none>}
    %c1_i64 = arith.constant 1 : i64
    acc.data async(%c1_i64 : i64) {
    } attributes {defaultAttr = #acc<defaultvalue none>}
    acc.data wait {
    } attributes {defaultAttr = #acc<defaultvalue none>}
    %c1_i64_0 = arith.constant 1 : i64
    acc.data wait({%c1_i64_0 : i64}) {
    } attributes {defaultAttr = #acc<defaultvalue none>}
    %c1_i64_1 = arith.constant 1 : i64
    acc.data wait({devnum: %c1_i64_1 : i64, %c1_i64_0 : i64}) {
    } attributes {defaultAttr = #acc<defaultvalue none>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, memref<f32>, memref<f32>) -> (), sym_name = "testdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: memref<f32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %1) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %2 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%0, %2) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>}> ({
    }) : (i1, memref<f32>) -> ()
    %3 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %4 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %5 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%3, %4, %5) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %6 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %7 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %8 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%6, %7, %8) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %9 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %10 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %11 = "acc.copyin"(%arg2) <{dataClause = #acc<data_clause acc_copyin_readonly>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%9, %10, %11) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %12 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %13 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %14 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%12, %13, %14) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.copyout"(%12, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.copyout"(%13, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.copyout"(%14, %arg2) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    %15 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %16 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %17 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%15, %16, %17) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.copyout"(%15, %arg0) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.copyout"(%16, %arg1) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.copyout"(%17, %arg2) <{dataClause = #acc<data_clause acc_copyout_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    %18 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %19 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %20 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%18, %19, %20) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%18) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%19) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%20) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    %21 = "acc.create"(%arg0) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %22 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %23 = "acc.create"(%arg2) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%21, %22, %23) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.delete"(%21) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%22) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    "acc.delete"(%23) <{dataClause = #acc<data_clause acc_create_zero>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<f32>) -> ()
    %24 = "acc.nocreate"(%arg0) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %25 = "acc.nocreate"(%arg1) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %26 = "acc.nocreate"(%arg2) <{dataClause = #acc<data_clause acc_no_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%24, %25, %26) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %27 = "acc.deviceptr"(%arg0) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %28 = "acc.deviceptr"(%arg1) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %29 = "acc.deviceptr"(%arg2) <{dataClause = #acc<data_clause acc_deviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%27, %28, %29) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %30 = "acc.attach"(%arg0) <{dataClause = #acc<data_clause acc_attach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %31 = "acc.attach"(%arg1) <{dataClause = #acc<data_clause acc_attach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %32 = "acc.attach"(%arg2) <{dataClause = #acc<data_clause acc_attach>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%30, %31, %32) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    %33 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %34 = "acc.create"(%arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %35 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%33, %34, %35) <{operandSegmentSizes = array<i32: 0, 0, 0, 3>}> ({
    }) : (memref<f32>, memref<f32>, memref<f32>) -> ()
    "acc.copyout"(%34, %arg1) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    %36 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%36) <{defaultAttr = #acc<defaultvalue none>, operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
    }) : (memref<f32>) -> ()
    %37 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.data"(%37) <{defaultAttr = #acc<defaultvalue present>, operandSegmentSizes = array<i32: 0, 0, 0, 1>}> ({
    }) : (memref<f32>) -> ()
    "acc.data"() <{defaultAttr = #acc<defaultvalue none>, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
    }) : () -> ()
    "acc.data"() <{asyncOnly = [#acc.device_type<none>], defaultAttr = #acc<defaultvalue none>, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
    }) : () -> ()
    %38 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    "acc.data"(%38) <{asyncOperandsDeviceType = [#acc.device_type<none>], defaultAttr = #acc<defaultvalue none>, operandSegmentSizes = array<i32: 0, 1, 0, 0>}> ({
    }) : (i64) -> ()
    "acc.data"() <{defaultAttr = #acc<defaultvalue none>, operandSegmentSizes = array<i32: 0, 0, 0, 0>, waitOnly = [#acc.device_type<none>]}> ({
    }) : () -> ()
    %39 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    "acc.data"(%39) <{defaultAttr = #acc<defaultvalue none>, hasWaitDevnum = [false], operandSegmentSizes = array<i32: 0, 0, 1, 0>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 1>}> ({
    }) : (i64) -> ()
    %40 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    "acc.data"(%40, %39) <{defaultAttr = #acc<defaultvalue none>, hasWaitDevnum = [true], operandSegmentSizes = array<i32: 0, 0, 2, 0>, waitOnly = [], waitOperandsDeviceType = [#acc.device_type<none>], waitOperandsSegments = array<i32: 2>}> ({
    }) : (i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_8 {
            input: r#"// Test private recipe with data bounds for array slicing
acc.private.recipe @privatization_memref_slice : memref<10x10xf32> init {
^bb0(%arg0: memref<10x10xf32>, %bounds0: !acc.data_bounds_ty, %bounds1: !acc.data_bounds_ty):
  // NOTE: OpenACC bounds are ordered from inner-most to outer-most dimension (rank 0 = inner-most)
  // MLIR memref<10x10xf32> has first dimension as outer (10) and second as inner (10)
  // So bounds0 corresponds to memref's second dimension (inner), bounds1 to first dimension (outer)

  // Extract bounds information for the slice
  // bounds0 = inner dimension (memref dimension 1)
  %lb0 = acc.get_lowerbound %bounds0 : (!acc.data_bounds_ty) -> index
  %extent0 = acc.get_extent %bounds0 : (!acc.data_bounds_ty) -> index
  %stride0 = acc.get_stride %bounds0 : (!acc.data_bounds_ty) -> index

  // bounds1 = outer dimension (memref dimension 0)
  %lb1 = acc.get_lowerbound %bounds1 : (!acc.data_bounds_ty) -> index
  %extent1 = acc.get_extent %bounds1 : (!acc.data_bounds_ty) -> index
  %stride1 = acc.get_stride %bounds1 : (!acc.data_bounds_ty) -> index

  // Allocate memory for only the slice dimensions on the stack
  // Note: memref dimensions are outer-first, so extent1 (outer) comes first, extent0 (inner) second
  %slice_alloc = memref.alloca(%extent1, %extent0) : memref<?x?xf32>

  // Adjust base pointer to account for the slice offset
  // We need to create a view that makes the slice appear as if it starts at the original indices
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %c1 = arith.constant 1 : index

  // Calculate linear offset: -(lb1 * stride1 + lb0 * stride0)
  // For memref<10x10xf32>, stride1=10, stride0=1
  %lb1_scaled = arith.muli %lb1, %c10 : index  // lb1 * 10
  %lb0_scaled = arith.muli %lb0, %c1 : index   // lb0 * 1
  %total_offset = arith.addi %lb1_scaled, %lb0_scaled : index  // lb1*10 + lb0*1
  %neg_offset = arith.subi %c0, %total_offset : index  // -(lb1*10 + lb0*1)

  // Create a view that adjusts for the lowerbound offset
  // This makes accesses like result[lb1][lb0] map to slice_alloc[0][0]
  //
  // Example for slice a[2:4, 3:5] where:
  // - bounds0 (inner): lb0=3, extent0=2
  // - bounds1 (outer): lb1=2, extent1=2
  // - Allocated memory: 2x2 array (extent1 x extent0 = 2 rows x 2 cols)
  // - Linear offset calculation: -(2*10 + 3*1) = -23
  // - Result mapping:
  //   * result[2][3] -> slice_alloc[0][0] (because 2*10+3 + (-23) = 0)
  //   * result[2][4] -> slice_alloc[0][1] (because 2*10+4 + (-23) = 1)
  //   * result[3][3] -> slice_alloc[1][0] (because 3*10+3 + (-23) = 10)
  //   * result[3][4] -> slice_alloc[1][1] (because 3*10+4 + (-23) = 11)
  %adjusted_view = memref.reinterpret_cast %slice_alloc to
    offset: [%neg_offset], sizes: [10, 10], strides: [%c10, %c1]
    : memref<?x?xf32> to memref<10x10xf32, strided<[?, ?], offset: ?>>

  // Cast to the expected return type
  %result = memref.cast %adjusted_view : memref<10x10xf32, strided<[?, ?], offset: ?>> to memref<10x10xf32>

  acc.yield %result : memref<10x10xf32>
}
"#,
            custom: r#"module {
  acc.private.recipe @privatization_memref_slice : memref<10x10xf32> init {
  ^bb0(%arg0: memref<10x10xf32>, %arg1: !acc.data_bounds_ty, %arg2: !acc.data_bounds_ty):
    %0 = acc.get_lowerbound %arg1 : (!acc.data_bounds_ty) -> index
    %1 = acc.get_extent %arg1 : (!acc.data_bounds_ty) -> index
    %2 = acc.get_stride %arg1 : (!acc.data_bounds_ty) -> index
    %3 = acc.get_lowerbound %arg2 : (!acc.data_bounds_ty) -> index
    %4 = acc.get_extent %arg2 : (!acc.data_bounds_ty) -> index
    %5 = acc.get_stride %arg2 : (!acc.data_bounds_ty) -> index
    %alloca = memref.alloca(%4, %1) : memref<?x?xf32>
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %c1 = arith.constant 1 : index
    %6 = arith.muli %3, %c10 : index
    %7 = arith.muli %0, %c1 : index
    %8 = arith.addi %6, %7 : index
    %9 = arith.subi %c0, %8 : index
    %reinterpret_cast = memref.reinterpret_cast %alloca to offset: [%9], sizes: [10, 10], strides: [%c10, %c1] : memref<?x?xf32> to memref<10x10xf32, strided<[?, ?], offset: ?>>
    %cast = memref.cast %reinterpret_cast : memref<10x10xf32, strided<[?, ?], offset: ?>> to memref<10x10xf32>
    acc.yield %cast : memref<10x10xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "acc.private.recipe"() <{sym_name = "privatization_memref_slice", type = memref<10x10xf32>}> ({
  ^bb0(%arg0: memref<10x10xf32>, %arg1: !acc.data_bounds_ty, %arg2: !acc.data_bounds_ty):
    %0 = "acc.get_lowerbound"(%arg1) : (!acc.data_bounds_ty) -> index
    %1 = "acc.get_extent"(%arg1) : (!acc.data_bounds_ty) -> index
    %2 = "acc.get_stride"(%arg1) : (!acc.data_bounds_ty) -> index
    %3 = "acc.get_lowerbound"(%arg2) : (!acc.data_bounds_ty) -> index
    %4 = "acc.get_extent"(%arg2) : (!acc.data_bounds_ty) -> index
    %5 = "acc.get_stride"(%arg2) : (!acc.data_bounds_ty) -> index
    %6 = "memref.alloca"(%4, %1) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    %7 = "arith.constant"() <{value = 0 : index}> : () -> index
    %8 = "arith.constant"() <{value = 10 : index}> : () -> index
    %9 = "arith.constant"() <{value = 1 : index}> : () -> index
    %10 = "arith.muli"(%3, %8) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %11 = "arith.muli"(%0, %9) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %12 = "arith.addi"(%10, %11) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %13 = "arith.subi"(%7, %12) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %14 = "memref.reinterpret_cast"(%6, %13, %8, %9) <{operandSegmentSizes = array<i32: 1, 1, 0, 2>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, 10>, static_strides = array<i64: -9223372036854775808, -9223372036854775808>}> : (memref<?x?xf32>, index, index, index) -> memref<10x10xf32, strided<[?, ?], offset: ?>>
    %15 = "memref.cast"(%14) : (memref<10x10xf32, strided<[?, ?], offset: ?>>) -> memref<10x10xf32>
    "acc.yield"(%15) : (memref<10x10xf32>) -> ()
  }, {
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_9 {
            input: r#"func.func @testunstructuredclauseops(%a: memref<10xf32>) -> () {
  %copyin = acc.copyin varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {structured = false}
  acc.enter_data dataOperands(%copyin : memref<10xf32>)

  %devptr = acc.getdeviceptr varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copyout>}
  acc.exit_data dataOperands(%devptr : memref<10xf32>)
  acc.copyout accPtr(%devptr : memref<10xf32>) to varPtr(%a : memref<10xf32>) varType(tensor<10xf32>) {structured = false}

  return
}
"#,
            custom: r#"module {
  func.func @testunstructuredclauseops(%arg0: memref<10xf32>) {
    %0 = acc.copyin varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {structured = false}
    acc.enter_data dataOperands(%0 : memref<10xf32>)
    %1 = acc.getdeviceptr varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32> {dataClause = #acc<data_clause acc_copyout>}
    acc.exit_data dataOperands(%1 : memref<10xf32>)
    acc.copyout accPtr(%1 : memref<10xf32>) to varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) {structured = false}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "testunstructuredclauseops"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = false, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.enter_data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (memref<10xf32>) -> ()
    %1 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.exit_data"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1>}> : (memref<10xf32>) -> ()
    "acc.copyout"(%1, %arg0) <{dataClause = #acc<data_clause acc_copyout>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = false, varType = tensor<10xf32>}> : (memref<10xf32>, memref<10xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_10 {
            input: r#"func.func @testhostdataop(%a: memref<f32>, %ifCond: i1) -> () {
  %0 = acc.use_device varPtr(%a : memref<f32>) -> memref<f32>
  %1 = arith.constant 1 : i32
  %2 = arith.constant 10 : i32
  %false = arith.constant false
  acc.host_data dataOperands(%0 : memref<f32>) if(%false) {
    acc.loop control(%iv : i32) = (%1 : i32) to (%2 : i32) step (%1 : i32) {
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
    acc.loop control(%iv : i32) = (%1 : i32) to (%2 : i32) step (%1 : i32) {
      acc.yield
    } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
    acc.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @testhostdataop(%arg0: memref<f32>, %arg1: i1) {
    %0 = acc.use_device varPtr(%arg0 : memref<f32>) -> memref<f32>
    %c1_i32 = arith.constant 1 : i32
    %c10_i32 = arith.constant 10 : i32
    %false = arith.constant false
    acc.host_data if(%false) dataOperands(%0 : memref<f32>) {
      acc.loop control(%arg2 : i32) = (%c1_i32 : i32) to (%c10_i32 : i32)  step (%c1_i32 : i32) {
        acc.yield
      } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
      acc.loop control(%arg2 : i32) = (%c1_i32 : i32) to (%c10_i32 : i32)  step (%c1_i32 : i32) {
        acc.yield
      } attributes {inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>]}
      acc.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>, i1) -> (), sym_name = "testhostdataop"}> ({
  ^bb0(%arg0: memref<f32>, %arg1: i1):
    %0 = "acc.use_device"(%arg0) <{dataClause = #acc<data_clause acc_use_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 10 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = false}> : () -> i1
    "acc.host_data"(%3, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
      "acc.loop"(%1, %2, %1) <{inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg3: i32):
        "acc.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
      "acc.loop"(%1, %2, %1) <{inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg2: i32):
        "acc.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
      "acc.terminator"() : () -> ()
    }) : (i1, memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_11 {
            input: r#"func.func @reduction_accumulate_array(%private: memref<4xi32>, %bounds: !acc.data_bounds_ty) {
  acc.reduction_accumulate_array %private bounds(%bounds) <add> : memref<4xi32> {par_dims = #acc<par_dims[block_x, thread_x]>}
  return
}
"#,
            custom: r#"module {
  func.func @reduction_accumulate_array(%arg0: memref<4xi32>, %arg1: !acc.data_bounds_ty) {
    acc.reduction_accumulate_array %arg0 bounds(%arg1) <add> : memref<4xi32> {par_dims = #acc<par_dims[block_x, thread_x]>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4xi32>, !acc.data_bounds_ty) -> (), sym_name = "reduction_accumulate_array"}> ({
  ^bb0(%arg0: memref<4xi32>, %arg1: !acc.data_bounds_ty):
    "acc.reduction_accumulate_array"(%arg0, %arg1) <{par_dims = #acc<par_dims[block_x, thread_x]>, reductionOperator = #acc.reduction_operator<add>}> : (memref<4xi32>, !acc.data_bounds_ty) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_12 {
            input: r#"func.func @host_device_ops(%a: memref<f32>) -> () {
  %devptr = acc.getdeviceptr varPtr(%a : memref<f32>) -> memref<f32>
  acc.update_host accPtr(%devptr : memref<f32>) to varPtr(%a : memref<f32>) {structured = false}
  acc.update dataOperands(%devptr : memref<f32>)

  %accPtr = acc.update_device varPtr(%a : memref<f32>) -> memref<f32>
  acc.update dataOperands(%accPtr : memref<f32>)
  return
}
"#,
            custom: r#"module {
  func.func @host_device_ops(%arg0: memref<f32>) {
    %0 = acc.getdeviceptr varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.update_host accPtr(%0 : memref<f32>) to varPtr(%arg0 : memref<f32>) {structured = false}
    acc.update dataOperands(%0 : memref<f32>)
    %1 = acc.update_device varPtr(%arg0 : memref<f32>) -> memref<f32>
    acc.update dataOperands(%1 : memref<f32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> (), sym_name = "host_device_ops"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "acc.getdeviceptr"(%arg0) <{dataClause = #acc<data_clause acc_getdeviceptr>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.update_host"(%0, %arg0) <{dataClause = #acc<data_clause acc_update_host>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = false, varType = f32}> : (memref<f32>, memref<f32>) -> ()
    "acc.update"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> : (memref<f32>) -> ()
    %1 = "acc.update_device"(%arg0) <{dataClause = #acc<data_clause acc_update_device>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<f32>) -> memref<f32>
    "acc.update"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>}> : (memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_13 {
            input: r#"func.func @test_firstprivate_map(%arg0: memref<10xf32>) {
  // Map the function argument using firstprivate_map to enable
  // moving to accelerator but prevent any present counter updates.
  %mapped = acc.firstprivate_map varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>

  acc.parallel {
    // Allocate a local variable inside the parallel region to represent
    // materialized privatization.
    %local = memref.alloca() : memref<10xf32>

    // Initialize the local variable with the mapped firstprivate value
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %c1 = arith.constant 1 : index

    scf.for %i = %c0 to %c10 step %c1 {
      %val = memref.load %mapped[%i] : memref<10xf32>
      memref.store %val, %local[%i] : memref<10xf32>
    }

    acc.yield
  }

  return
}
"#,
            custom: r#"module {
  func.func @test_firstprivate_map(%arg0: memref<10xf32>) {
    %0 = acc.firstprivate_map varPtr(%arg0 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.parallel {
      %alloca = memref.alloca() : memref<10xf32>
      %c0 = arith.constant 0 : index
      %c10 = arith.constant 10 : index
      %c1 = arith.constant 1 : index
      scf.for %arg1 = %c0 to %c10 step %c1 {
        %1 = memref.load %0[%arg1] : memref<10xf32>
        memref.store %1, %alloca[%arg1] : memref<10xf32>
      }
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xf32>) -> (), sym_name = "test_firstprivate_map"}> ({
  ^bb0(%arg0: memref<10xf32>):
    %0 = "acc.firstprivate_map"(%arg0) <{dataClause = #acc<data_clause acc_firstprivate>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.for"(%2, %3, %4) ({
      ^bb0(%arg1: index):
        %5 = "memref.load"(%0, %arg1) : (memref<10xf32>, index) -> f32
        "memref.store"(%5, %1, %arg1) : (f32, memref<10xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_14 {
            input: r#"func.func @unwrap_private_to_byte_memref() {
  %h = acc.privatize : () -> !acc.private_type<memref<f64>>
  %storage = acc.unwrap_private %h : !acc.private_type<memref<f64>> to memref<?xi8>
  return
}
"#,
            custom: r#"module {
  func.func @unwrap_private_to_byte_memref() {
    %0 = acc.privatize : () -> !acc.private_type<memref<f64>>
    %1 = acc.unwrap_private %0 : !acc.private_type<memref<f64>> to memref<?xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "unwrap_private_to_byte_memref"}> ({
    %0 = "acc.privatize"() : () -> !acc.private_type<memref<f64>>
    %1 = "acc.unwrap_private"(%0) : (!acc.private_type<memref<f64>>) -> memref<?xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_15 {
            input: r#"func.func @parallel_reduction_pattern(%data: memref<8xi32>, %shared: memref<i32>) {
  %c0 = arith.constant 0 : index
  %c8 = arith.constant 8 : index
  %c1 = arith.constant 1 : index
  %c0_i32 = arith.constant 0 : i32
  %private = memref.alloca() {acc.par_dims = #acc<par_dims[thread_x]>} : memref<i32>
  memref.store %c0_i32, %private[] : memref<i32>
  %partial = scf.parallel (%iv) = (%c0) to (%c8) step (%c1) init (%c0_i32) -> i32 {
    %v = memref.load %data[%iv] : memref<8xi32>
    scf.reduce(%v : i32) {
    ^bb0(%lhs: i32, %rhs: i32):
      %sum = arith.addi %lhs, %rhs : i32
      scf.reduce.return %sum : i32
    }
  } {acc.par_dims = #acc<par_dims[thread_x]>}
  acc.reduction_accumulate %partial to %private <add>
      : i32 -> memref<i32> {par_dims = #acc<par_dims[thread_x]>}
  acc.reduction_combine %private into %shared <add> : memref<i32>
      {acc.par_dims = #acc<par_dims[thread_x]>}
  return
}
"#,
            custom: r#"module {
  func.func @parallel_reduction_pattern(%arg0: memref<8xi32>, %arg1: memref<i32>) {
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c1 = arith.constant 1 : index
    %c0_i32 = arith.constant 0 : i32
    %alloca = memref.alloca() {acc.par_dims = #acc<par_dims[thread_x]>} : memref<i32>
    memref.store %c0_i32, %alloca[] : memref<i32>
    %0 = scf.parallel (%arg2) = (%c0) to (%c8) step (%c1) init (%c0_i32) -> i32 {
      %1 = memref.load %arg0[%arg2] : memref<8xi32>
      scf.reduce(%1 : i32) {
      ^bb0(%arg3: i32, %arg4: i32):
        %2 = arith.addi %arg3, %arg4 : i32
        scf.reduce.return %2 : i32
      }
    } {acc.par_dims = #acc<par_dims[thread_x]>}
    acc.reduction_accumulate %0 to %alloca <add> : i32 -> memref<i32> {par_dims = #acc<par_dims[thread_x]>}
    acc.reduction_combine %alloca into %arg1 <add> : memref<i32> {acc.par_dims = #acc<par_dims[thread_x]>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32>, memref<i32>) -> (), sym_name = "parallel_reduction_pattern"}> ({
  ^bb0(%arg0: memref<8xi32>, %arg1: memref<i32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 8 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %4 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> {acc.par_dims = #acc<par_dims[thread_x]>} : () -> memref<i32>
    "memref.store"(%3, %4) : (i32, memref<i32>) -> ()
    %5 = "scf.parallel"(%0, %1, %2, %3) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>}> ({
    ^bb0(%arg2: index):
      %6 = "memref.load"(%arg0, %arg2) : (memref<8xi32>, index) -> i32
      "scf.reduce"(%6) ({
      ^bb0(%arg3: i32, %arg4: i32):
        %7 = "arith.addi"(%arg3, %arg4) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        "scf.reduce.return"(%7) : (i32) -> ()
      }) : (i32) -> ()
    }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index, i32) -> i32
    "acc.reduction_accumulate"(%5, %4) <{par_dims = #acc<par_dims[thread_x]>, reductionOperator = #acc.reduction_operator<add>}> : (i32, memref<i32>) -> ()
    "acc.reduction_combine"(%arg1, %4) <{reductionOperator = #acc.reduction_operator<add>}> {acc.par_dims = #acc<par_dims[thread_x]>} : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_16 {
            input: r#"func.func @compute3(%a: memref<10x10xf32>, %b: memref<10x10xf32>, %c: memref<10xf32>, %d: memref<10xf32>) {
  %lb = arith.constant 0 : index
  %st = arith.constant 1 : index
  %c10 = arith.constant 10 : index
  %numGangs = arith.constant 10 : i64
  %numWorkers = arith.constant 10 : i64

  %c20 = arith.constant 20 : i32
  %alloc = llvm.alloca %c20 x i32 { acc.declare = #acc.declare<dataClause = acc_create, implicit = true> } : (i32) -> !llvm.ptr
  %createlocal = acc.create varPtr(%alloc : !llvm.ptr) varType(!llvm.array<20 x i32>) -> !llvm.ptr {implicit = true}

  %pa = acc.present varPtr(%a : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
  %pb = acc.present varPtr(%b : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
  %pc = acc.present varPtr(%c : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  %pd = acc.present varPtr(%d : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
  acc.declare dataOperands(%pa, %pb, %pc, %pd, %createlocal: memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>, !llvm.ptr) {
  }

  return
}
"#,
            custom: r#"module {
  func.func @compute3(%arg0: memref<10x10xf32>, %arg1: memref<10x10xf32>, %arg2: memref<10xf32>, %arg3: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %c10_i64 = arith.constant 10 : i64
    %c10_i64_0 = arith.constant 10 : i64
    %c20_i32 = arith.constant 20 : i32
    %0 = llvm.alloca %c20_i32 x i32 {acc.declare = #acc.declare<dataClause = acc_create, implicit = true>} : (i32) -> !llvm.ptr
    %1 = acc.create varPtr(%0 : !llvm.ptr) varType(!llvm.array<20 x i32>) -> !llvm.ptr {implicit = true}
    %2 = acc.present varPtr(%arg0 : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
    %3 = acc.present varPtr(%arg1 : memref<10x10xf32>) varType(tensor<10x10xf32>) -> memref<10x10xf32>
    %4 = acc.present varPtr(%arg2 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    %5 = acc.present varPtr(%arg3 : memref<10xf32>) varType(tensor<10xf32>) -> memref<10xf32>
    acc.declare dataOperands(%2, %3, %4, %5, %1 : memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>, !llvm.ptr) {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>) -> (), sym_name = "compute3"}> ({
  ^bb0(%arg0: memref<10x10xf32>, %arg1: memref<10x10xf32>, %arg2: memref<10xf32>, %arg3: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 10 : index}> : () -> index
    %3 = "arith.constant"() <{value = 10 : i64}> : () -> i64
    %4 = "arith.constant"() <{value = 10 : i64}> : () -> i64
    %5 = "arith.constant"() <{value = 20 : i32}> : () -> i32
    %6 = "llvm.alloca"(%5) <{elem_type = i32}> {acc.declare = #acc.declare<dataClause = acc_create, implicit = true>} : (i32) -> !llvm.ptr
    %7 = "acc.create"(%6) <{dataClause = #acc<data_clause acc_create>, implicit = true, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = !llvm.array<20 x i32>}> : (!llvm.ptr) -> !llvm.ptr
    %8 = "acc.present"(%arg0) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10x10xf32>}> : (memref<10x10xf32>) -> memref<10x10xf32>
    %9 = "acc.present"(%arg1) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10x10xf32>}> : (memref<10x10xf32>) -> memref<10x10xf32>
    %10 = "acc.present"(%arg2) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    %11 = "acc.present"(%arg3) <{dataClause = #acc<data_clause acc_present>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = tensor<10xf32>}> : (memref<10xf32>) -> memref<10xf32>
    "acc.declare"(%8, %9, %10, %11, %7) ({
    }) : (memref<10x10xf32>, memref<10x10xf32>, memref<10xf32>, memref<10xf32>, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_17 {
            input: r#"%devTypeInt = arith.constant 2 : i32
%onHostInt = acc.on_device %devTypeInt : i32 -> i1
%devTypeIndex = arith.constant 2 : index
%onHostIndex = acc.on_device %devTypeIndex : index -> i1
"#,
            custom: r#"module {
  %c2_i32 = arith.constant 2 : i32
  %0 = acc.on_device %c2_i32 : i32 -> i1
  %c2 = arith.constant 2 : index
  %1 = acc.on_device %c2 : index -> i1
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "arith.constant"() <{value = 2 : i32}> : () -> i32
  %1 = "acc.on_device"(%0) : (i32) -> i1
  %2 = "arith.constant"() <{value = 2 : index}> : () -> index
  %3 = "acc.on_device"(%2) : (index) -> i1
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_18 {
            input: r#"func.func @gpu_shared_memory_worker_copies() {
  %sm = acc.gpu_shared_memory()
      {num_copies = 4 : i64, static_upper_bound_bytes = 256 : i64}
      : () -> memref<8xf32, #gpu.address_space<workgroup>>
  return
}
"#,
            custom: r#"module {
  func.func @gpu_shared_memory_worker_copies() {
    %0 = acc.gpu_shared_memory {num_copies = 4 : i64, static_upper_bound_bytes = 256 : i64} : () -> memref<8xf32, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "gpu_shared_memory_worker_copies"}> ({
    %0 = "acc.gpu_shared_memory"() <{num_copies = 4 : i64, static_upper_bound_bytes = 256 : i64}> : () -> memref<8xf32, #gpu.address_space<workgroup>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_19 {
            input: r#"%i64Value = arith.constant 1 : i64
%i32Value = arith.constant 1 : i32
%i32Value2 = arith.constant 2 : i32
%idxValue = arith.constant 1 : index
%ifCond = arith.constant true
acc.set attributes {device_type = #acc.device_type<nvidia>}
acc.set device_num(%i64Value : i64)
acc.set device_num(%i32Value : i32)
acc.set device_num(%idxValue : index)
acc.set device_num(%idxValue : index) if(%ifCond)
acc.set default_async(%i32Value : i32)
"#,
            custom: r#"module {
  %c1_i64 = arith.constant 1 : i64
  %c1_i32 = arith.constant 1 : i32
  %c2_i32 = arith.constant 2 : i32
  %c1 = arith.constant 1 : index
  %true = arith.constant true
  acc.set attributes {device_type = #acc.device_type<nvidia>}
  acc.set device_num(%c1_i64 : i64)
  acc.set device_num(%c1_i32 : i32)
  acc.set device_num(%c1 : index)
  acc.set device_num(%c1 : index) if(%true)
  acc.set default_async(%c1_i32 : i32)
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "arith.constant"() <{value = 1 : i64}> : () -> i64
  %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
  %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
  %3 = "arith.constant"() <{value = 1 : index}> : () -> index
  %4 = "arith.constant"() <{value = true}> : () -> i1
  "acc.set"() <{device_type = #acc.device_type<nvidia>, operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> ()
  "acc.set"(%0) <{operandSegmentSizes = array<i32: 0, 1, 0>}> : (i64) -> ()
  "acc.set"(%1) <{operandSegmentSizes = array<i32: 0, 1, 0>}> : (i32) -> ()
  "acc.set"(%3) <{operandSegmentSizes = array<i32: 0, 1, 0>}> : (index) -> ()
  "acc.set"(%3, %4) <{operandSegmentSizes = array<i32: 0, 1, 1>}> : (index, i1) -> ()
  "acc.set"(%1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_20 {
            input: r#"func.func @f(%bounds: !acc.data_bounds_ty) {
  %ub = acc.get_upperbound %bounds : (!acc.data_bounds_ty) -> index
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !acc.data_bounds_ty) {
    %0 = acc.get_upperbound %arg0 : (!acc.data_bounds_ty) -> index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!acc.data_bounds_ty) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !acc.data_bounds_ty):
    %0 = "acc.get_upperbound"(%arg0) : (!acc.data_bounds_ty) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept acc_dialect_cover_21 {
            input: r#"func.func @f(%a: memref<i32>, %b: memref<i32>) {
  acc.reduction_combine_region %a into %b : memref<i32> {
    acc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: memref<i32>, %arg1: memref<i32>) {
    acc.reduction_combine_region %arg0 into %arg1 : memref<i32> {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    "acc.reduction_combine_region"(%arg1, %arg0) ({
      "acc.yield"() : () -> ()
    }) : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify acc_rule_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "globalvar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %5 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "llvm.return"(%5) : (i32) -> ()
  }) {acc.declare = #acc.declare<dataClause = acc_create>} : () -> ()
  "acc.global_ctor"() <{sym_name = "acc_constructor"}> ({
    %2 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %3 = "acc.create"(%2) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    %4 = "acc.declare_enter"(%3) : (!llvm.ptr) -> !acc.declare_token
  }) : () -> ()
  "acc.global_dtor"() <{sym_name = "acc_destructor"}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %1 = "acc.getdeviceptr"(%0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    "acc.declare_exit"(%1) <{operandSegmentSizes = array<i32: 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %2 = "acc.declare_enter"(%1) : (!llvm.ptr) -> !acc.declare_token"#,
        }
        reject_verify acc_rule_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64xf32>) -> (), sym_name = "privatize_inside_compute_region"}> ({
  ^bb0(%arg0: memref<64xf32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<64xf32>) -> memref<64xf32>
    "acc.kernel_environment"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>}> ({
      %1 = "arith.constant"() <{value = 64 : index}> : () -> index
      %2 = "acc.par_width"(%1) <{par_dim = #acc.par_dim<thread_x>}> : (index) -> index
      "acc.compute_region"(%2, %0) <{operandSegmentSizes = array<i32: 1, 1, 0>, origin = "acc.parallel"}> ({
      ^bb0(%arg1: index, %arg2: memref<64xf32>):
        %3 = "acc.privatize"() <{par_dims = #acc<par_dims[thread_x]>}> : () -> !acc.private_type<memref<f32>>
        %4 = "arith.constant"() <{value = 0 : index}> : () -> index
        %5 = "arith.constant"() <{value = 1 : index}> : () -> index
        %6 = "arith.constant"() <{value = 64 : index}> : () -> index
        "scf.parallel"(%4, %6, %5) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        ^bb0(%arg3: index):
          %7 = "acc.private_local"(%3) : (!acc.private_type<memref<f32>>) -> memref<f32>
          %8 = "memref.load"(%arg2, %arg3) : (memref<64xf32>, index) -> f32
          "memref.store"(%8, %7) : (f32, memref<f32>) -> ()
          "scf.reduce"() : () -> ()
        }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index) -> ()
      }) : (index, memref<64xf32>) -> ()
    }) : (memref<64xf32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has "#,
        }
        reject_verify acc_rule_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64xf32>) -> (), sym_name = "privatize_inside_compute_region"}> ({
  ^bb0(%arg0: memref<64xf32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<64xf32>) -> memref<64xf32>
    "acc.kernel_environment"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>}> ({
      %1 = "arith.constant"() <{value = 64 : index}> : () -> index
      %2 = "acc.par_width"(%1) <{par_dim = #acc.par_dim<thread_x>}> : (index) -> index
      "acc.yield"() : () -> ()
      "acc.compute_region"(%2, %0) <{operandSegmentSizes = array<i32: 1, 1, 0>, origin = "acc.parallel"}> ({
      ^bb0(%arg1: index, %arg2: memref<64xf32>):
        %3 = "acc.privatize"() <{par_dims = #acc<par_dims[thread_x]>}> : () -> !acc.private_type<memref<f32>>
        %4 = "arith.constant"() <{value = 0 : index}> : () -> index
        %5 = "arith.constant"() <{value = 1 : index}> : () -> index
        %6 = "arith.constant"() <{value = 64 : index}> : () -> index
        "scf.parallel"(%4, %6, %5) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        ^bb0(%arg3: index):
          %7 = "acc.private_local"(%3) : (!acc.private_type<memref<f32>>) -> memref<f32>
          %8 = "memref.load"(%arg2, %arg3) : (memref<64xf32>, index) -> f32
          "memref.store"(%8, %7) : (f32, memref<f32>) -> ()
          "scf.reduce"() : () -> ()
        }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index) -> ()
      }) : (index, memref<64xf32>) -> ()
    }) : (memref<64xf32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'acc.yield' op expects parent op to be one of 'acc.firstprivate.recipe, acc.loop, acc.parallel, acc.private.recipe, acc.reduction.recipe, acc.reduction_init, acc.reduction_combine_region, acc.serial, acc.atomic.update, acc.compute_region'"#,
        }
        reject_verify acc_rule_cover_3 {
            input: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "globalvar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %5 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "llvm.return"(%5) : (i32) -> ()
  }) {acc.declare = #acc.declare<dataClause = acc_create>} : () -> ()
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "acc.global_ctor"() <{sym_name = "acc_constructor"}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %2 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %3 = "acc.create"(%2) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    %4 = "acc.declare_enter"(%3) : (!llvm.ptr) -> !acc.declare_token
    "acc.terminator"() : () -> ()
  }) : () -> ()
  "acc.global_dtor"() <{sym_name = "acc_destructor"}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %1 = "acc.getdeviceptr"(%0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    "acc.declare_exit"(%1) <{operandSegmentSizes = array<i32: 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify acc_rule_cover_4 {
            input: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "globalvar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %5 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "llvm.return"(%5) : (i32) -> ()
  }) {acc.declare = #acc.declare<dataClause = acc_create>} : () -> ()
  "acc.global_ctor"() <{sym_name = "acc_constructor"}> ({
    %2 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %3 = "acc.create"(%2) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    %4 = "acc.declare_enter"(%3) : (!llvm.ptr) -> !acc.declare_token
    "acc.terminator"() : () -> ()
  }) : () -> ()
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "acc.global_dtor"() <{sym_name = "acc_destructor"}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %0 = "llvm.mlir.addressof"() <{global_name = @globalvar}> {acc.declare = #acc.declare<dataClause = acc_create>} : () -> !llvm.ptr
    %1 = "acc.getdeviceptr"(%0) <{dataClause = #acc<data_clause acc_create>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (!llvm.ptr) -> !llvm.ptr
    "acc.declare_exit"(%1) <{operandSegmentSizes = array<i32: 0, 1>}> : (!llvm.ptr) -> ()
    "acc.delete"(%1) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (!llvm.ptr) -> ()
    "acc.terminator"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify acc_rule_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64xf32>) -> (), sym_name = "privatize_inside_compute_region"}> ({
  ^bb0(%arg0: memref<64xf32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<64xf32>) -> memref<64xf32>
    "acc.kernel_environment"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>}> ({
      %1 = "arith.constant"() <{value = 64 : index}> : () -> index
      %2 = "acc.par_width"(%1) <{par_dim = #acc.par_dim<thread_x>}> : (index) -> index
      %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
      "acc.compute_region"(%2, %0) <{operandSegmentSizes = array<i32: 1, 1, 0>, origin = "acc.parallel"}> ({
      ^bb0(%arg1: index, %arg2: memref<64xf32>):
        %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        %3 = "acc.privatize"() <{par_dims = #acc<par_dims[thread_x]>}> : () -> !acc.private_type<memref<f32>>
        %4 = "arith.constant"() <{value = 0 : index}> : () -> index
        %5 = "arith.constant"() <{value = 1 : index}> : () -> index
        %6 = "arith.constant"() <{value = 64 : index}> : () -> index
        "scf.parallel"(%4, %6, %5) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        ^bb0(%arg3: index):
          %7 = "acc.private_local"(%3) : (!acc.private_type<memref<f32>>) -> memref<f32>
          %8 = "memref.load"(%arg2, %arg3) : (memref<64xf32>, index) -> f32
          "memref.store"(%8, %7) : (f32, memref<f32>) -> ()
          "scf.reduce"() : () -> ()
        }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index) -> ()
        "acc.yield"() : () -> ()
      }) : (index, memref<64xf32>) -> ()
    }) : (memref<64xf32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify acc_rule_cover_6 {
            input: r#""builtin.module"() ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "acc.private.recipe"() <{sym_name = "privatization_memref_i32", type = memref<i32>}> ({
  ^bb0(%arg3: memref<i32>):
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %8 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "acc.yield"(%8) : (memref<i32>) -> ()
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (memref<i32>, memref<32xi32>) -> (), sym_name = "kpriv_"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<32xi32>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 32 : index}> : () -> index
    %2 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    %3 = "memref.load"(%arg0) : (memref<i32>) -> i32
    "memref.store"(%3, %2) : (i32, memref<i32>) -> ()
    %4 = "acc.copyin"(%arg1) <{dataClause = #acc<data_clause acc_copy>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "a", operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = i32}> : (memref<32xi32>) -> memref<32xi32>
    %5 = "acc.private"(%2) <{dataClause = #acc<data_clause acc_private>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "s", operandSegmentSizes = array<i32: 1, 0, 0, 0>, recipe = @privatization_memref_i32, structured = true, varType = i32}> : (memref<i32>) -> memref<i32>
    "acc.kernels"(%5, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1>}> ({
      "acc.loop"(%0, %1, %0) <{inclusiveUpperbound = array<i1: true>, independent = [#acc.device_type<none>], operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      ^bb0(%arg2: index):
        %6 = "arith.index_cast"(%arg2) : (index) -> i32
        "memref.store"(%6, %2) : (i32, memref<i32>) -> ()
        %7 = "memref.load"(%5) : (memref<i32>) -> i32
        "memref.store"(%7, %4, %arg2) : (i32, memref<32xi32>, index) -> ()
        "acc.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "acc.terminator"() : () -> ()
    }) : (memref<i32>, memref<32xi32>) -> ()
    "acc.copyout"(%4, %arg1) <{dataClause = #acc<data_clause acc_copy>, implicit = true, modifiers = #acc<data_clause_modifier none>, name = "a", operandSegmentSizes = array<i32: 1, 1, 0, 0>, structured = true, varType = i32}> : (memref<32xi32>, memref<32xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        accept acc_rule_cover_7 {
            input: r#"func.func @privatize_inside_compute_region(%data : memref<64xf32>) {
  %copy = acc.copyin varPtr(%data : memref<64xf32>) -> memref<64xf32>
  acc.kernel_environment dataOperands(%copy : memref<64xf32>) {
    %c64_kw = arith.constant 64 : index
    %w = acc.par_width %c64_kw {par_dim = #acc.par_dim<thread_x>}
    acc.compute_region launch(%lw = %w) ins(%d = %copy) : (memref<64xf32>) {
      %priv = acc.privatize [#acc<par_dims[thread_x]>] : () -> !acc.private_type<memref<f32>>
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %ub = arith.constant 64 : index
      scf.parallel (%iv) = (%c0) to (%ub) step (%c1) {
        %acc = acc.private_local %priv : (!acc.private_type<memref<f32>>) -> memref<f32>
        %v = memref.load %d[%iv] : memref<64xf32>
        memref.store %v, %acc[] : memref<f32>
        scf.reduce
      } {acc.par_dims = #acc<par_dims[thread_x]>}
    } {origin = "acc.parallel"}
  }
  acc.delete accPtr(%copy : memref<64xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @privatize_inside_compute_region(%arg0: memref<64xf32>) {
    %0 = acc.copyin varPtr(%arg0 : memref<64xf32>) -> memref<64xf32>
    acc.kernel_environment dataOperands(%0 : memref<64xf32>) {
      %c64 = arith.constant 64 : index
      %1 = acc.par_width %c64 {par_dim = #acc.par_dim<thread_x>}
      acc.compute_region launch(%arg1 = %1) ins(%arg2 = %0) : (memref<64xf32>) {
        %2 = acc.privatize [#acc<par_dims[thread_x]>] : () -> !acc.private_type<memref<f32>>
        %c0 = arith.constant 0 : index
        %c1 = arith.constant 1 : index
        %c64_0 = arith.constant 64 : index
        scf.parallel (%arg3) = (%c0) to (%c64_0) step (%c1) {
          %3 = acc.private_local %2 : (!acc.private_type<memref<f32>>) -> memref<f32>
          %4 = memref.load %arg2[%arg3] : memref<64xf32>
          memref.store %4, %3[] : memref<f32>
          scf.reduce 
        } {acc.par_dims = #acc<par_dims[thread_x]>}
        acc.yield
      } {origin = "acc.parallel"}
    }
    acc.delete accPtr(%0 : memref<64xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64xf32>) -> (), sym_name = "privatize_inside_compute_region"}> ({
  ^bb0(%arg0: memref<64xf32>):
    %0 = "acc.copyin"(%arg0) <{dataClause = #acc<data_clause acc_copyin>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, structured = true, varType = f32}> : (memref<64xf32>) -> memref<64xf32>
    "acc.kernel_environment"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>}> ({
      %1 = "arith.constant"() <{value = 64 : index}> : () -> index
      %2 = "acc.par_width"(%1) <{par_dim = #acc.par_dim<thread_x>}> : (index) -> index
      "acc.compute_region"(%2, %0) <{operandSegmentSizes = array<i32: 1, 1, 0>, origin = "acc.parallel"}> ({
      ^bb0(%arg1: index, %arg2: memref<64xf32>):
        %3 = "acc.privatize"() <{par_dims = #acc<par_dims[thread_x]>}> : () -> !acc.private_type<memref<f32>>
        %4 = "arith.constant"() <{value = 0 : index}> : () -> index
        %5 = "arith.constant"() <{value = 1 : index}> : () -> index
        %6 = "arith.constant"() <{value = 64 : index}> : () -> index
        "scf.parallel"(%4, %6, %5) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
        ^bb0(%arg3: index):
          %7 = "acc.private_local"(%3) : (!acc.private_type<memref<f32>>) -> memref<f32>
          %8 = "memref.load"(%arg2, %arg3) : (memref<64xf32>, index) -> f32
          "memref.store"(%8, %7) : (f32, memref<f32>) -> ()
          "scf.reduce"() : () -> ()
        }) {acc.par_dims = #acc<par_dims[thread_x]>} : (index, index, index) -> ()
        "acc.yield"() : () -> ()
      }) : (index, memref<64xf32>) -> ()
    }) : (memref<64xf32>) -> ()
    "acc.delete"(%0) <{dataClause = #acc<data_clause acc_delete>, implicit = false, modifiers = #acc<data_clause_modifier none>, operandSegmentSizes = array<i32: 1, 0, 0>, structured = true}> : (memref<64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
