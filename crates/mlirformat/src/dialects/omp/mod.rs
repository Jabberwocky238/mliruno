//! The `omp` dialect, as upstream's `OpenMPOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::op as hand;

use crate::op::named;
use crate::op::str_of;
use crate::op::visible;
use crate::Attribute;
use crate::FunctionType;
use crate::NamedAttr;
use crate::op::Op;
use crate::op::Role;
use crate::Str;
use crate::Type;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::Sep;
use crate::mlir;
use crate::omp;
use crate::RegionId;
use crate::ValueId;
use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::BlockId;

mod _syntax;
pub use _syntax::*;
mod _types;
mod _verify;
pub(crate) use _verify::Omp as Rules;
use _types::*;
mod affinity_entry;
pub use affinity_entry::*;
mod alloc_shared_mem;
pub use alloc_shared_mem::*;
mod allocate_dir;
pub use allocate_dir::*;
mod allocate_free;
pub use allocate_free::*;
mod atomic_capture;
pub use atomic_capture::*;
mod atomic_compare;
pub use atomic_compare::*;
mod atomic_read;
pub use atomic_read::*;
mod atomic_update;
pub use atomic_update::*;
mod atomic_write;
pub use atomic_write::*;
mod barrier;
pub use barrier::*;
mod cancel;
pub use cancel::*;
mod cancellation_point;
pub use cancellation_point::*;
mod canonical_loop;
pub use canonical_loop::*;
mod critical;
pub use critical::*;
mod critical_declare;
pub use critical_declare::*;
mod declare_mapper;
pub use declare_mapper::*;
mod declare_mapper_info;
pub use declare_mapper_info::*;
mod declare_reduction;
pub use declare_reduction::*;
mod declare_simd;
pub use declare_simd::*;
mod distribute;
pub use distribute::*;
mod flush;
pub use flush::*;
mod free_shared_mem;
pub use free_shared_mem::*;
mod fuse;
pub use fuse::*;
mod groupprivate;
pub use groupprivate::*;
mod iterator;
pub use iterator::*;
mod r#loop;
pub use r#loop::*;
mod loop_nest;
pub use loop_nest::*;
mod map_bounds;
pub use map_bounds::*;
mod map_info;
pub use map_info::*;
mod masked;
pub use masked::*;
mod master;
pub use master::*;
mod new_cli;
pub use new_cli::*;
mod ordered;
pub use ordered::*;
mod ordered_region;
pub use ordered_region::*;
mod parallel;
pub use parallel::*;
mod private;
pub use private::*;
mod scan;
pub use scan::*;
mod scope;
pub use scope::*;
mod section;
pub use section::*;
mod sections;
pub use sections::*;
mod simd;
pub use simd::*;
mod single;
pub use single::*;
mod target;
pub use target::*;
mod target_allocmem;
pub use target_allocmem::*;
mod target_data;
pub use target_data::*;
mod target_enter_data;
pub use target_enter_data::*;
mod target_exit_data;
pub use target_exit_data::*;
mod target_freemem;
pub use target_freemem::*;
mod target_update;
pub use target_update::*;
mod task;
pub use task::*;
mod taskgroup;
pub use taskgroup::*;
mod taskloop_context;
pub use taskloop_context::*;
mod taskloop_wrapper;
pub use taskloop_wrapper::*;
mod taskwait;
pub use taskwait::*;
mod taskyield;
pub use taskyield::*;
mod teams;
pub use teams::*;
mod terminator;
pub use terminator::*;
mod threadprivate;
pub use threadprivate::*;
mod tile;
pub use tile::*;
mod unroll_heuristic;
pub use unroll_heuristic::*;
mod unroll_partial;
pub use unroll_partial::*;
mod workdistribute;
pub use workdistribute::*;
mod workshare;
pub use workshare::*;
mod workshare_loop_wrapper;
pub use workshare_loop_wrapper::*;
mod wsloop;
pub use wsloop::*;
mod r#yield;
pub use r#yield::*;

/// The `omp` dialect.
#[mlir::dialect(
    "omp",
    ops = [
        AffinityEntryOp<'a>,
        AllocSharedMemOp<'a>,
        AllocateDirOp<'a>,
        AllocateFreeOp<'a>,
        AtomicCaptureOp<'a>,
        AtomicCompareOp<'a>,
        AtomicReadOp<'a>,
        AtomicUpdateOp<'a>,
        AtomicWriteOp<'a>,
        BarrierOp<'a>,
        CancelOp<'a>,
        CancellationPointOp<'a>,
        crate::dialects::omp::CanonicalLoopOp<'a>,
        CriticalDeclareOp<'a>,
        CriticalOp<'a>,
        DeclareMapperInfoOp<'a>,
        DeclareMapperOp<'a>,
        DeclareReductionOp<'a>,
        DeclareSimdOp<'a>,
        DistributeOp<'a>,
        FlushOp<'a>,
        FreeSharedMemOp<'a>,
        FuseOp<'a>,
        GroupprivateOp<'a>,
        IteratorOp<'a>,
        LoopNestOp<'a>,
        LoopOp<'a>,
        MapBoundsOp<'a>,
        MapInfoOp<'a>,
        MaskedOp<'a>,
        MasterOp<'a>,
        NewCliOp<'a>,
        OrderedOp<'a>,
        OrderedRegionOp<'a>,
        ParallelOp<'a>,
        PrivateClauseOp<'a>,
        ScanOp<'a>,
        ScopeOp<'a>,
        SectionOp<'a>,
        SectionsOp<'a>,
        SimdOp<'a>,
        SingleOp<'a>,
        TargetAllocMemOp<'a>,
        TargetDataOp<'a>,
        TargetEnterDataOp<'a>,
        TargetExitDataOp<'a>,
        TargetFreeMemOp<'a>,
        TargetOp<'a>,
        TargetUpdateOp<'a>,
        TaskOp<'a>,
        TaskgroupOp<'a>,
        TaskloopContextOp<'a>,
        TaskloopWrapperOp<'a>,
        TaskwaitOp<'a>,
        TaskyieldOp<'a>,
        TeamsOp<'a>,
        TerminatorOp<'a>,
        ThreadprivateOp<'a>,
        TileOp<'a>,
        crate::dialects::omp::UnrollHeuristicOp<'a>,
        crate::dialects::omp::UnrollPartialOp<'a>,
        WorkdistributeOp<'a>,
        WorkshareLoopWrapperOp<'a>,
        WorkshareOp<'a>,
        WsloopOp<'a>,
        YieldOp<'a>
    ],
    interfaces = [
        SymbolOpInterface(
            CriticalDeclareOp,
            DeclareMapperOp,
            DeclareReductionOp,
            GroupprivateOp,
            PrivateClauseOp
        )
    ]
)]
pub enum OmpDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept omp_combined_0 {
            input: r#"llvm.func @cancel_parallel() {
  omp.parallel {
    omp.cancel cancellation_construct_type(parallel)
    omp.terminator
  }
  llvm.return
}

llvm.func @cancel_parallel_if(%arg0 : i1) {
  omp.parallel {
    omp.cancel cancellation_construct_type(parallel) if(%arg0)
    omp.terminator
  }
  llvm.return
}

llvm.func @cancel_sections_if(%cond : i1) {
  omp.sections {
    omp.section {
      omp.cancel cancellation_construct_type(sections) if(%cond)
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}

llvm.func @cancel_wsloop_if(%lb : i32, %ub : i32, %step : i32, %cond : i1) {
  omp.wsloop {
    omp.loop_nest (%iv) : i32 = (%lb) to (%ub) step (%step) {
      omp.cancel cancellation_construct_type(loop) if(%cond)
      omp.yield
    }
  }
  llvm.return
}

omp.private {type = firstprivate} @i32_priv : i32 copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  %0 = llvm.load %arg0 : !llvm.ptr -> i32
  llvm.store %0, %arg1 : i32, !llvm.ptr
  omp.yield(%arg1 : !llvm.ptr)
}

llvm.func @do_something(!llvm.ptr)

llvm.func @cancel_taskgroup(%arg0: !llvm.ptr) {
  omp.taskgroup {
    omp.task private(@i32_priv %arg0 -> %arg1 : !llvm.ptr) {
      omp.cancel cancellation_construct_type(taskgroup)
      llvm.call @do_something(%arg1) : (!llvm.ptr) -> ()
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @cancel_parallel() {
    omp.parallel {
      omp.cancel cancellation_construct_type(parallel)
      omp.terminator
    }
    llvm.return
  }
  llvm.func @cancel_parallel_if(%arg0: i1) {
    omp.parallel {
      omp.cancel cancellation_construct_type(parallel) if(%arg0)
      omp.terminator
    }
    llvm.return
  }
  llvm.func @cancel_sections_if(%arg0: i1) {
    omp.sections {
      omp.section {
        omp.cancel cancellation_construct_type(sections) if(%arg0)
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
  llvm.func @cancel_wsloop_if(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i1) {
    omp.wsloop {
      omp.loop_nest (%arg4) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.cancel cancellation_construct_type(loop) if(%arg3)
        omp.yield
      }
    }
    llvm.return
  }
  omp.private {type = firstprivate} @i32_priv : i32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> i32
    llvm.store %0, %arg1 : i32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  }
  llvm.func @do_something(!llvm.ptr)
  llvm.func @cancel_taskgroup(%arg0: !llvm.ptr) {
    omp.taskgroup {
      omp.task private(@i32_priv %arg0 -> %arg1 : !llvm.ptr) {
        omp.cancel cancellation_construct_type(taskgroup)
        llvm.call @do_something(%arg1) : (!llvm.ptr) -> ()
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "cancel_parallel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype parallel>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_parallel_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg10: i1):
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancel"(%arg10) <{cancel_directive = #omp<cancellationconstructtype parallel>}> : (i1) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_sections_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: i1):
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.section"() ({
        "omp.cancel"(%arg9) <{cancel_directive = #omp<cancellationconstructtype sections>}> : (i1) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_wsloop_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: i32, %arg5: i32, %arg6: i32, %arg7: i1):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg4, %arg5, %arg6) ({
      ^bb0(%arg8: i32):
        "omp.cancel"(%arg7) <{cancel_directive = #omp<cancellationconstructtype loop>}> : (i1) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "i32_priv", type = i32}> ({
  }, {
  ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
    %0 = "llvm.load"(%arg2) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%0, %arg3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.yield"(%arg3) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "do_something", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "cancel_taskgroup", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      "omp.task"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>, private_syms = [@i32_priv]}> ({
      ^bb0(%arg1: !llvm.ptr):
        "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype taskgroup>}> : () -> ()
        "llvm.call"(%arg1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @do_something, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_combined_1 {
            input: r#"llvm.func @cancellation_point_parallel() {
  omp.parallel {
    omp.cancellation_point cancellation_construct_type(parallel)
    omp.terminator
  }
  llvm.return
}

llvm.func @cancellation_point_sections() {
  omp.sections {
    omp.section {
      omp.cancellation_point cancellation_construct_type(sections)
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}

llvm.func @cancellation_point_wsloop(%lb : i32, %ub : i32, %step : i32) {
  omp.wsloop {
    omp.loop_nest (%iv) : i32 = (%lb) to (%ub) step (%step) {
      omp.cancellation_point cancellation_construct_type(loop)
      omp.yield
    }
  }
  llvm.return
}


llvm.func @cancellation_point_taskgroup() {
  omp.taskgroup {
    omp.task {
      omp.cancellation_point cancellation_construct_type(taskgroup)
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @cancellation_point_parallel() {
    omp.parallel {
      omp.cancellation_point cancellation_construct_type(parallel)
      omp.terminator
    }
    llvm.return
  }
  llvm.func @cancellation_point_sections() {
    omp.sections {
      omp.section {
        omp.cancellation_point cancellation_construct_type(sections)
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
  llvm.func @cancellation_point_wsloop(%arg0: i32, %arg1: i32, %arg2: i32) {
    omp.wsloop {
      omp.loop_nest (%arg3) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.cancellation_point cancellation_construct_type(loop)
        omp.yield
      }
    }
    llvm.return
  }
  llvm.func @cancellation_point_taskgroup() {
    omp.taskgroup {
      omp.task {
        omp.cancellation_point cancellation_construct_type(taskgroup)
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "cancellation_point_parallel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancellation_point"() <{cancel_directive = #omp<cancellationconstructtype parallel>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "cancellation_point_sections", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.section"() ({
        "omp.cancellation_point"() <{cancel_directive = #omp<cancellationconstructtype sections>}> : () -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "cancellation_point_wsloop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: i32):
        "omp.cancellation_point"() <{cancel_directive = #omp<cancellationconstructtype loop>}> : () -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "cancellation_point_taskgroup", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      "omp.task"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        "omp.cancellation_point"() <{cancel_directive = #omp<cancellationconstructtype taskgroup>}> : () -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_combined_2 {
            input: r#"omp.private {type = private} @_QFEi_private_i32 : i32
llvm.func @test_teams_distribute_parallel_do_simd() {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
  %2 = llvm.mlir.constant(1000 : i32) : i32
  %3 = llvm.mlir.constant(1 : i32) : i32
  %4 = llvm.mlir.constant(1 : i64) : i64
  omp.teams {
    omp.parallel {
      omp.distribute {
        omp.wsloop {
          omp.simd private(@_QFEi_private_i32 %1 -> %arg0 : !llvm.ptr) {
            omp.loop_nest (%arg1) : i32 = (%3) to (%2) inclusive step (%3) {
              llvm.store %arg1, %arg0 : i32, !llvm.ptr
              omp.yield
            }
          } {omp.composite}
        } {omp.composite}
      } {omp.composite}
      omp.terminator
    } {omp.composite}
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = private} @_QFEi_private_i32 : i32
  llvm.func @test_teams_distribute_parallel_do_simd() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    %2 = llvm.mlir.constant(1000 : i32) : i32
    %3 = llvm.mlir.constant(1 : i32) : i32
    %4 = llvm.mlir.constant(1 : i64) : i64
    omp.teams {
      omp.parallel {
        omp.distribute {
          omp.wsloop {
            omp.simd private(@_QFEi_private_i32 %1 -> %arg0 : !llvm.ptr) {
              omp.loop_nest (%arg1) : i32 = (%3) to (%2) inclusive step (%3) {
                llvm.store %arg1, %arg0 : i32, !llvm.ptr
                omp.yield
              }
            } {omp.composite}
          } {omp.composite}
        } {omp.composite}
        omp.terminator
      } {omp.composite}
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFEi_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_teams_distribute_parallel_do_simd", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    %2 = "llvm.mlir.constant"() <{value = 1000 : i32}> : () -> i32
    %3 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %4 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
        "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
          "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
            "omp.simd"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0>, private_syms = [@_QFEi_private_i32]}> ({
            ^bb0(%arg0: !llvm.ptr):
              "omp.loop_nest"(%3, %2, %3) <{loop_inclusive}> ({
              ^bb0(%arg1: i32):
                "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
                "omp.yield"() : () -> ()
              }) : (i32, i32, i32) -> ()
            }) {omp.composite} : (!llvm.ptr) -> ()
          }) {omp.composite} : () -> ()
        }) {omp.composite} : () -> ()
        "omp.terminator"() : () -> ()
      }) {omp.composite} : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_0 {
            input: r#"// Only check the overall shape of the code and the presence of relevant
// runtime calls. Actual IR checking is done at the OpenMPIRBuilder level.

module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.alloca_memory_space", 5 : ui32>>, llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8", llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_gpu = true, omp.is_target_device = true } {
  omp.private {type = private} @_QFEj_private_i32 : i32
  omp.declare_reduction @add_reduction_f32 : f32 init {
  ^bb0(%arg0: f32):
    %0 = llvm.mlir.constant(0.000000e+00 : f32) : f32
    omp.yield(%0 : f32)
  } combiner {
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = llvm.fadd %arg0, %arg1 {fastmathFlags = #llvm.fastmath<contract>} : f32
    omp.yield(%0 : f32)
  }
  omp.declare_reduction @add_reduction_f64 : f64 init {
  ^bb0(%arg0: f64):
    %0 = llvm.mlir.constant(0.000000e+00 : f64) : f64
    omp.yield(%0 : f64)
  } combiner {
  ^bb0(%arg0: f64, %arg1: f64):
    %0 = llvm.fadd %arg0, %arg1 {fastmathFlags = #llvm.fastmath<contract>} : f64
    omp.yield(%0 : f64)
  }
  llvm.func @_QQmain() attributes {fir.bindc_name = "reduction", frame_pointer = #llvm.framePointerKind<all>, omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (to)>, target_cpu = "gfx1030", target_features = #llvm.target_features<["+16-bit-insts", "+ci-insts", "+dl-insts", "+dot1-insts", "+dot10-insts", "+dot2-insts", "+dot5-insts", "+dot6-insts", "+dot7-insts", "+dpp", "+gfx10-3-insts", "+gfx10-insts", "+gfx8-insts", "+gfx9-insts", "+gws", "+image-insts", "+s-memrealtime", "+s-memtime-inst", "+vmem-to-lds-load-insts", "+wavefrontsize32"]>} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "k"} : (i64) -> !llvm.ptr<5>
    %2 = llvm.addrspacecast %1 : !llvm.ptr<5> to !llvm.ptr
    %3 = llvm.mlir.constant(1 : i64) : i64
    %4 = llvm.alloca %3 x i32 {bindc_name = "j"} : (i64) -> !llvm.ptr<5>
    %5 = llvm.addrspacecast %4 : !llvm.ptr<5> to !llvm.ptr
    %6 = llvm.mlir.constant(1 : i64) : i64
    %7 = llvm.alloca %6 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr<5>
    %8 = llvm.addrspacecast %7 : !llvm.ptr<5> to !llvm.ptr
    %9 = llvm.mlir.constant(1 : i64) : i64
    %10 = llvm.alloca %9 x f32 {bindc_name = "ce4"} : (i64) -> !llvm.ptr<5>
    %11 = llvm.addrspacecast %10 : !llvm.ptr<5> to !llvm.ptr
    %12 = llvm.mlir.constant(1 : i64) : i64
    %13 = llvm.alloca %12 x f32 {bindc_name = "ce3"} : (i64) -> !llvm.ptr<5>
    %14 = llvm.addrspacecast %13 : !llvm.ptr<5> to !llvm.ptr
    %15 = llvm.mlir.constant(1 : i64) : i64
    %16 = llvm.alloca %15 x f64 {bindc_name = "ce2"} : (i64) -> !llvm.ptr<5>
    %17 = llvm.addrspacecast %16 : !llvm.ptr<5> to !llvm.ptr
    %18 = llvm.mlir.constant(1 : i64) : i64
    %19 = llvm.alloca %18 x f64 {bindc_name = "ce1"} : (i64) -> !llvm.ptr<5>
    %20 = llvm.addrspacecast %19 : !llvm.ptr<5> to !llvm.ptr
    %21 = llvm.mlir.constant(0.000000e+00 : f32) : f32
    %22 = llvm.mlir.constant(0.000000e+00 : f64) : f64
    %23 = llvm.mlir.constant(1 : i64) : i64
    %24 = llvm.mlir.constant(1 : i64) : i64
    %25 = llvm.mlir.constant(1 : i64) : i64
    %26 = llvm.mlir.constant(1 : i64) : i64
    %27 = llvm.mlir.constant(1 : i64) : i64
    %28 = llvm.mlir.constant(1 : i64) : i64
    %29 = llvm.mlir.constant(1 : i64) : i64
    llvm.store %22, %20 : f64, !llvm.ptr
    llvm.store %22, %17 : f64, !llvm.ptr
    llvm.store %21, %14 : f32, !llvm.ptr
    llvm.store %21, %11 : f32, !llvm.ptr
    %30 = omp.map.info var_ptr(%20 : !llvm.ptr, f64) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = "ce1"}
    %31 = omp.map.info var_ptr(%17 : !llvm.ptr, f64) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = "ce2"}
    %32 = omp.map.info var_ptr(%14 : !llvm.ptr, f32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = "ce3"}
    %33 = omp.map.info var_ptr(%11 : !llvm.ptr, f32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = "ce4"}
    %34 = omp.map.info var_ptr(%5 : !llvm.ptr, i32) map_clauses(implicit, exit_release_or_enter_alloc) capture(ByCopy) -> !llvm.ptr {name = "j"}
    omp.target kernel_type(spmd) map_entries(%30 -> %arg0, %31 -> %arg1, %32 -> %arg2, %33 -> %arg3, %34 -> %arg4 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      %35 = llvm.mlir.constant(1.000000e+00 : f32) : f32
      %36 = llvm.mlir.constant(1.000000e+00 : f64) : f64
      %37 = llvm.mlir.constant(1000 : i32) : i32
      %38 = llvm.mlir.constant(1 : i32) : i32
      omp.teams reduction(@add_reduction_f64 %arg0 -> %arg5, @add_reduction_f64 %arg1 -> %arg6, @add_reduction_f32 %arg2 -> %arg7, @add_reduction_f32 %arg3 -> %arg8 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
        omp.parallel {
          omp.distribute {
            omp.wsloop reduction(@add_reduction_f64 %arg5 -> %arg9, @add_reduction_f64 %arg6 -> %arg10, @add_reduction_f32 %arg7 -> %arg11, @add_reduction_f32 %arg8 -> %arg12 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
              omp.simd private(@_QFEj_private_i32 %arg4 -> %arg13 : !llvm.ptr) reduction(@add_reduction_f64 %arg9 -> %arg14, @add_reduction_f64 %arg10 -> %arg15, @add_reduction_f32 %arg11 -> %arg16, @add_reduction_f32 %arg12 -> %arg17 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
                omp.loop_nest (%arg18) : i32 = (%38) to (%37) inclusive step (%38) {
                  llvm.store %arg18, %arg13 : i32, !llvm.ptr
                  %39 = llvm.load %arg14 : !llvm.ptr -> f64
                  %40 = llvm.fadd %39, %36 {fastmathFlags = #llvm.fastmath<contract>} : f64
                  llvm.store %40, %arg14 : f64, !llvm.ptr
                  %41 = llvm.load %arg15 : !llvm.ptr -> f64
                  %42 = llvm.fadd %41, %36 {fastmathFlags = #llvm.fastmath<contract>} : f64
                  llvm.store %42, %arg15 : f64, !llvm.ptr
                  %43 = llvm.load %arg16 : !llvm.ptr -> f32
                  %44 = llvm.fadd %43, %35 {fastmathFlags = #llvm.fastmath<contract>} : f32
                  llvm.store %44, %arg16 : f32, !llvm.ptr
                  %45 = llvm.load %arg17 : !llvm.ptr -> f32
                  %46 = llvm.fadd %45, %35 {fastmathFlags = #llvm.fastmath<contract>} : f32
                  llvm.store %46, %arg17 : f32, !llvm.ptr
                  omp.yield
                }
              } {omp.composite}
            } {omp.composite}
          } {omp.composite}
          omp.terminator
        } {omp.composite}
        omp.terminator
      } {omp.combined}
      omp.terminator
    } {omp.combined}
    llvm.return
  }
}
"#,
            custom: r#"module attributes {dlti.dl_spec = #dlti.dl_spec<"dlti.alloca_memory_space" = 5 : ui32>, llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8", llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_gpu = true, omp.is_target_device = true} {
  omp.private {type = private} @_QFEj_private_i32 : i32
  omp.declare_reduction @add_reduction_f32 : f32 init {
  ^bb0(%arg0: f32):
    %0 = llvm.mlir.constant(0.000000e+00 : f32) : f32
    omp.yield(%0 : f32)
  } combiner {
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = llvm.fadd %arg0, %arg1 {fastmathFlags = #llvm.fastmath<contract>} : f32
    omp.yield(%0 : f32)
  }
  omp.declare_reduction @add_reduction_f64 : f64 init {
  ^bb0(%arg0: f64):
    %0 = llvm.mlir.constant(0.000000e+00 : f64) : f64
    omp.yield(%0 : f64)
  } combiner {
  ^bb0(%arg0: f64, %arg1: f64):
    %0 = llvm.fadd %arg0, %arg1 {fastmathFlags = #llvm.fastmath<contract>} : f64
    omp.yield(%0 : f64)
  }
  llvm.func @_QQmain() attributes {fir.bindc_name = "reduction", frame_pointer = #llvm.framePointerKind<all>, omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (to)>, target_cpu = "gfx1030", target_features = #llvm.target_features<["+16-bit-insts", "+ci-insts", "+dl-insts", "+dot1-insts", "+dot10-insts", "+dot2-insts", "+dot5-insts", "+dot6-insts", "+dot7-insts", "+dpp", "+gfx10-3-insts", "+gfx10-insts", "+gfx8-insts", "+gfx9-insts", "+gws", "+image-insts", "+s-memrealtime", "+s-memtime-inst", "+vmem-to-lds-load-insts", "+wavefrontsize32"]>} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "k"} : (i64) -> !llvm.ptr<5>
    %2 = llvm.addrspacecast %1 : !llvm.ptr<5> to !llvm.ptr
    %3 = llvm.mlir.constant(1 : i64) : i64
    %4 = llvm.alloca %3 x i32 {bindc_name = "j"} : (i64) -> !llvm.ptr<5>
    %5 = llvm.addrspacecast %4 : !llvm.ptr<5> to !llvm.ptr
    %6 = llvm.mlir.constant(1 : i64) : i64
    %7 = llvm.alloca %6 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr<5>
    %8 = llvm.addrspacecast %7 : !llvm.ptr<5> to !llvm.ptr
    %9 = llvm.mlir.constant(1 : i64) : i64
    %10 = llvm.alloca %9 x f32 {bindc_name = "ce4"} : (i64) -> !llvm.ptr<5>
    %11 = llvm.addrspacecast %10 : !llvm.ptr<5> to !llvm.ptr
    %12 = llvm.mlir.constant(1 : i64) : i64
    %13 = llvm.alloca %12 x f32 {bindc_name = "ce3"} : (i64) -> !llvm.ptr<5>
    %14 = llvm.addrspacecast %13 : !llvm.ptr<5> to !llvm.ptr
    %15 = llvm.mlir.constant(1 : i64) : i64
    %16 = llvm.alloca %15 x f64 {bindc_name = "ce2"} : (i64) -> !llvm.ptr<5>
    %17 = llvm.addrspacecast %16 : !llvm.ptr<5> to !llvm.ptr
    %18 = llvm.mlir.constant(1 : i64) : i64
    %19 = llvm.alloca %18 x f64 {bindc_name = "ce1"} : (i64) -> !llvm.ptr<5>
    %20 = llvm.addrspacecast %19 : !llvm.ptr<5> to !llvm.ptr
    %21 = llvm.mlir.constant(0.000000e+00 : f32) : f32
    %22 = llvm.mlir.constant(0.000000e+00 : f64) : f64
    %23 = llvm.mlir.constant(1 : i64) : i64
    %24 = llvm.mlir.constant(1 : i64) : i64
    %25 = llvm.mlir.constant(1 : i64) : i64
    %26 = llvm.mlir.constant(1 : i64) : i64
    %27 = llvm.mlir.constant(1 : i64) : i64
    %28 = llvm.mlir.constant(1 : i64) : i64
    %29 = llvm.mlir.constant(1 : i64) : i64
    llvm.store %22, %20 : f64, !llvm.ptr
    llvm.store %22, %17 : f64, !llvm.ptr
    llvm.store %21, %14 : f32, !llvm.ptr
    llvm.store %21, %11 : f32, !llvm.ptr
    %30 = omp.map.info var_ptr(%20 : !llvm.ptr, f64) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = "ce1"}
    %31 = omp.map.info var_ptr(%17 : !llvm.ptr, f64) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = "ce2"}
    %32 = omp.map.info var_ptr(%14 : !llvm.ptr, f32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = "ce3"}
    %33 = omp.map.info var_ptr(%11 : !llvm.ptr, f32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = "ce4"}
    %34 = omp.map.info var_ptr(%5 : !llvm.ptr, i32) map_clauses(implicit) capture(ByCopy) -> !llvm.ptr {name = "j"}
    omp.target kernel_type(spmd) map_entries(%30 -> %arg0, %31 -> %arg1, %32 -> %arg2, %33 -> %arg3, %34 -> %arg4 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      %35 = llvm.mlir.constant(1.000000e+00 : f32) : f32
      %36 = llvm.mlir.constant(1.000000e+00 : f64) : f64
      %37 = llvm.mlir.constant(1000 : i32) : i32
      %38 = llvm.mlir.constant(1 : i32) : i32
      omp.teams reduction(@add_reduction_f64 %arg0 -> %arg5, @add_reduction_f64 %arg1 -> %arg6, @add_reduction_f32 %arg2 -> %arg7, @add_reduction_f32 %arg3 -> %arg8 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
        omp.parallel {
          omp.distribute {
            omp.wsloop reduction(@add_reduction_f64 %arg5 -> %arg9, @add_reduction_f64 %arg6 -> %arg10, @add_reduction_f32 %arg7 -> %arg11, @add_reduction_f32 %arg8 -> %arg12 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
              omp.simd private(@_QFEj_private_i32 %arg4 -> %arg13 : !llvm.ptr) reduction(@add_reduction_f64 %arg9 -> %arg14, @add_reduction_f64 %arg10 -> %arg15, @add_reduction_f32 %arg11 -> %arg16, @add_reduction_f32 %arg12 -> %arg17 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
                omp.loop_nest (%arg18) : i32 = (%38) to (%37) inclusive step (%38) {
                  llvm.store %arg18, %arg13 : i32, !llvm.ptr
                  %39 = llvm.load %arg14 : !llvm.ptr -> f64
                  %40 = llvm.fadd %39, %36 {fastmathFlags = #llvm.fastmath<contract>} : f64
                  llvm.store %40, %arg14 : f64, !llvm.ptr
                  %41 = llvm.load %arg15 : !llvm.ptr -> f64
                  %42 = llvm.fadd %41, %36 {fastmathFlags = #llvm.fastmath<contract>} : f64
                  llvm.store %42, %arg15 : f64, !llvm.ptr
                  %43 = llvm.load %arg16 : !llvm.ptr -> f32
                  %44 = llvm.fadd %43, %35 {fastmathFlags = #llvm.fastmath<contract>} : f32
                  llvm.store %44, %arg16 : f32, !llvm.ptr
                  %45 = llvm.load %arg17 : !llvm.ptr -> f32
                  %46 = llvm.fadd %45, %35 {fastmathFlags = #llvm.fastmath<contract>} : f32
                  llvm.store %46, %arg17 : f32, !llvm.ptr
                  omp.yield
                }
              } {omp.composite}
            } {omp.composite}
          } {omp.composite}
          omp.terminator
        } {omp.composite}
        omp.terminator
      } {omp.combined}
      omp.terminator
    } {omp.combined}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFEj_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "omp.declare_reduction"() <{sym_name = "add_reduction_f32", type = f32}> ({
  }, {
  ^bb0(%arg24: f32):
    %50 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "omp.yield"(%50) : (f32) -> ()
  }, {
  ^bb0(%arg22: f32, %arg23: f32):
    %49 = "llvm.fadd"(%arg22, %arg23) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
    "omp.yield"(%49) : (f32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "omp.declare_reduction"() <{sym_name = "add_reduction_f64", type = f64}> ({
  }, {
  ^bb0(%arg21: f64):
    %48 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    "omp.yield"(%48) : (f64) -> ()
  }, {
  ^bb0(%arg19: f64, %arg20: f64):
    %47 = "llvm.fadd"(%arg19, %arg20) <{fastmathFlags = #llvm.fastmath<contract>}> : (f64, f64) -> f64
    "omp.yield"(%47) : (f64) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, frame_pointer = #llvm.framePointerKind<all>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", target_cpu = "gfx1030", target_features = #llvm.target_features<["+16-bit-insts", "+ci-insts", "+dl-insts", "+dot1-insts", "+dot10-insts", "+dot2-insts", "+dot5-insts", "+dot6-insts", "+dot7-insts", "+dpp", "+gfx10-3-insts", "+gfx10-insts", "+gfx8-insts", "+gfx9-insts", "+gws", "+image-insts", "+s-memrealtime", "+s-memtime-inst", "+vmem-to-lds-load-insts", "+wavefrontsize32"]>, unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "k"} : (i64) -> !llvm.ptr<5>
    %2 = "llvm.addrspacecast"(%1) : (!llvm.ptr<5>) -> !llvm.ptr
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> {bindc_name = "j"} : (i64) -> !llvm.ptr<5>
    %5 = "llvm.addrspacecast"(%4) : (!llvm.ptr<5>) -> !llvm.ptr
    %6 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %7 = "llvm.alloca"(%6) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr<5>
    %8 = "llvm.addrspacecast"(%7) : (!llvm.ptr<5>) -> !llvm.ptr
    %9 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %10 = "llvm.alloca"(%9) <{elem_type = f32}> {bindc_name = "ce4"} : (i64) -> !llvm.ptr<5>
    %11 = "llvm.addrspacecast"(%10) : (!llvm.ptr<5>) -> !llvm.ptr
    %12 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %13 = "llvm.alloca"(%12) <{elem_type = f32}> {bindc_name = "ce3"} : (i64) -> !llvm.ptr<5>
    %14 = "llvm.addrspacecast"(%13) : (!llvm.ptr<5>) -> !llvm.ptr
    %15 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %16 = "llvm.alloca"(%15) <{elem_type = f64}> {bindc_name = "ce2"} : (i64) -> !llvm.ptr<5>
    %17 = "llvm.addrspacecast"(%16) : (!llvm.ptr<5>) -> !llvm.ptr
    %18 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %19 = "llvm.alloca"(%18) <{elem_type = f64}> {bindc_name = "ce1"} : (i64) -> !llvm.ptr<5>
    %20 = "llvm.addrspacecast"(%19) : (!llvm.ptr<5>) -> !llvm.ptr
    %21 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %22 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %23 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %24 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %25 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %26 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %27 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %28 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %29 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    "llvm.store"(%22, %20) <{ordering = 0 : i64}> : (f64, !llvm.ptr) -> ()
    "llvm.store"(%22, %17) <{ordering = 0 : i64}> : (f64, !llvm.ptr) -> ()
    "llvm.store"(%21, %14) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
    "llvm.store"(%21, %11) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
    %30 = "omp.map.info"(%20) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "ce1", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = f64}> : (!llvm.ptr) -> !llvm.ptr
    %31 = "omp.map.info"(%17) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "ce2", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = f64}> : (!llvm.ptr) -> !llvm.ptr
    %32 = "omp.map.info"(%14) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "ce3", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = f32}> : (!llvm.ptr) -> !llvm.ptr
    %33 = "omp.map.info"(%11) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "ce4", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = f32}> : (!llvm.ptr) -> !llvm.ptr
    %34 = "omp.map.info"(%5) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags implicit>, name = "j", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%30, %31, %32, %33, %34) <{kernel_type = #omp<kernel_type(spmd)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0>}> ({
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: !llvm.ptr, %arg4: !llvm.ptr):
      %35 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %36 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f64}> : () -> f64
      %37 = "llvm.mlir.constant"() <{value = 1000 : i32}> : () -> i32
      %38 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
      "omp.teams"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 4, 0>, reduction_byref = array<i1: false, false, false, false>, reduction_syms = [@add_reduction_f64, @add_reduction_f64, @add_reduction_f32, @add_reduction_f32]}> ({
      ^bb0(%arg5: !llvm.ptr, %arg6: !llvm.ptr, %arg7: !llvm.ptr, %arg8: !llvm.ptr):
        "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
          "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
            "omp.wsloop"(%arg5, %arg6, %arg7, %arg8) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 4, 0>, reduction_byref = array<i1: false, false, false, false>, reduction_syms = [@add_reduction_f64, @add_reduction_f64, @add_reduction_f32, @add_reduction_f32]}> ({
            ^bb0(%arg9: !llvm.ptr, %arg10: !llvm.ptr, %arg11: !llvm.ptr, %arg12: !llvm.ptr):
              "omp.simd"(%arg4, %arg9, %arg10, %arg11, %arg12) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 4>, private_syms = [@_QFEj_private_i32], reduction_byref = array<i1: false, false, false, false>, reduction_syms = [@add_reduction_f64, @add_reduction_f64, @add_reduction_f32, @add_reduction_f32]}> ({
              ^bb0(%arg13: !llvm.ptr, %arg14: !llvm.ptr, %arg15: !llvm.ptr, %arg16: !llvm.ptr, %arg17: !llvm.ptr):
                "omp.loop_nest"(%38, %37, %38) <{loop_inclusive}> ({
                ^bb0(%arg18: i32):
                  "llvm.store"(%arg18, %arg13) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
                  %39 = "llvm.load"(%arg14) <{ordering = 0 : i64}> : (!llvm.ptr) -> f64
                  %40 = "llvm.fadd"(%39, %36) <{fastmathFlags = #llvm.fastmath<contract>}> : (f64, f64) -> f64
                  "llvm.store"(%40, %arg14) <{ordering = 0 : i64}> : (f64, !llvm.ptr) -> ()
                  %41 = "llvm.load"(%arg15) <{ordering = 0 : i64}> : (!llvm.ptr) -> f64
                  %42 = "llvm.fadd"(%41, %36) <{fastmathFlags = #llvm.fastmath<contract>}> : (f64, f64) -> f64
                  "llvm.store"(%42, %arg15) <{ordering = 0 : i64}> : (f64, !llvm.ptr) -> ()
                  %43 = "llvm.load"(%arg16) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
                  %44 = "llvm.fadd"(%43, %35) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
                  "llvm.store"(%44, %arg16) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
                  %45 = "llvm.load"(%arg17) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
                  %46 = "llvm.fadd"(%45, %35) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
                  "llvm.store"(%46, %arg17) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
                  "omp.yield"() : () -> ()
                }) : (i32, i32, i32) -> ()
              }) {omp.composite} : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
            }) {omp.composite} : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
          }) {omp.composite} : () -> ()
          "omp.terminator"() : () -> ()
        }) {omp.composite} : () -> ()
        "omp.terminator"() : () -> ()
      }) {omp.combined} : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) {omp.combined} : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.bindc_name = "reduction", omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (to)>} : () -> ()
}) {dlti.dl_spec = #dlti.dl_spec<"dlti.alloca_memory_space" = 5 : ui32>, llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8", llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_gpu = true, omp.is_target_device = true} : () -> ()

"#,
        }
        accept omp_dialect_cover_1 {
            input: r#"module attributes {omp.is_target_device = true} {
  llvm.func @external() attributes {sym_visibility = "private"}

  llvm.func @basic_checks(%arg0: !llvm.ptr) -> !llvm.struct<(i32, f32)> {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = llvm.mlir.constant(10 : i32) : i32
    %3 = llvm.mlir.constant(2.500000e+00 : f32) : f32

    llvm.call @foo() : () -> ()

    %4 = llvm.mlir.addressof @global_scalar : !llvm.ptr
    %5 = llvm.mlir.constant(1 : i64) : i64

    %6 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %7 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %8 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %9 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) has_device_addr(%8 -> %arg1 : !llvm.ptr) map_entries(%6 -> %arg2, %7 -> %arg3, %9 -> %arg4 : !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      llvm.call @foo() : () -> ()
      omp.terminator
    }

    omp.parallel {
      llvm.call @foo() : () -> ()
      omp.terminator
    }

    %10 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %11 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %12 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %13 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target_data map_entries(%10, %11, %12, %13 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      llvm.call @foo() : () -> ()
      omp.terminator
    }

    %14 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target_enter_data map_entries(%14 : !llvm.ptr)
    %15 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr
    omp.target_exit_data map_entries(%15 : !llvm.ptr)
    %16 = omp.map.info var_ptr(%1 : !llvm.ptr, !llvm.ptr) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target_update map_entries(%16 : !llvm.ptr)

    llvm.call @foo() : () -> ()

    %17 = llvm.mlir.poison : !llvm.struct<(i32, f32)>
    %18 = llvm.insertvalue %2, %17[0] : !llvm.struct<(i32, f32)>
    %19 = llvm.insertvalue %3, %18[1] : !llvm.struct<(i32, f32)>
    llvm.return %19 : !llvm.struct<(i32, f32)>
  }

  llvm.func @member_map_complex_init(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> : (i64) -> !llvm.ptr
    %4 = llvm.mlir.constant(1 : i64) : i64
    %5 = llvm.alloca %4 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> : (i64) -> !llvm.ptr
    %6 = llvm.mlir.constant(1 : i32) : i32
    %7 = llvm.mlir.constant(0 : i8) : i8
    %8 = llvm.mlir.constant(1 : i64) : i64
    %9 = llvm.mlir.constant(1 : i64) : i64
    %10 = llvm.mlir.zero : !llvm.ptr
    llvm.call @LangRTPlaceholderFunc(%5, %arg0, %10, %7, %6) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i8, i32) -> ()
    %11 = llvm.mlir.constant(384 : i32) : i32
    "llvm.intr.memcpy"(%1, %5, %11) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %12 = llvm.mlir.constant(24 : i32) : i32
    %13 = llvm.getelementptr %1[0, 3] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>
    %14 = llvm.load %13 : !llvm.ptr -> i8
    %15 = llvm.sext %14 : i8 to i32
    %16 = llvm.mlir.constant(24 : i32) : i32
    %17 = llvm.mul %16, %15 : i32
    %18 = llvm.add %12, %17 : i32
    "llvm.intr.memcpy"(%3, %1, %18) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %19 = llvm.getelementptr %3[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>

    %20 = omp.map.info var_ptr(%3 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>) map_clauses(tofrom) capture(ByRef) var_ptr_ptr(%19 : !llvm.ptr, f32) -> !llvm.ptr
    %21 = omp.map.info var_ptr(%3 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>) map_clauses(to) capture(ByRef) members(%20 : [0] : !llvm.ptr) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%21 -> %arg1, %20 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }

  llvm.func @target_data(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %1 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(return_param) capture(ByRef) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%arg2 : !llvm.ptr, !llvm.struct<"MyStruct", (i64)>) map_clauses(return_param) capture(ByRef) -> !llvm.ptr

    omp.target_data map_entries(%0 : !llvm.ptr) use_device_addr(%1 -> %arg3 : !llvm.ptr) use_device_ptr(%2 -> %arg4 : !llvm.ptr) {
      %3 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %4 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %5 = omp.map.info var_ptr(%arg4 : !llvm.ptr, !llvm.struct<"MyStruct", (i64)>) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

      llvm.call @foo() : () -> ()

      omp.target kernel_type(generic) map_entries(%3 -> %arg5, %4 -> %arg6, %5 -> %arg7 : !llvm.ptr, !llvm.ptr, !llvm.ptr) {
        omp.terminator
      }

      llvm.call @foo() : () -> ()
      omp.terminator
    }

    llvm.return
  }

  llvm.func @no_target(%arg0: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%0 : !llvm.ptr) {
      %1 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target_data map_entries(%1 : !llvm.ptr) {
        llvm.call @foo() : () -> ()
        omp.terminator
      }
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.return
  }

  llvm.func @map_info_members(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.mlir.constant(0 : index) : i64
    %3 = llvm.mlir.constant(1 : index) : i64
    %4 = llvm.mlir.constant(9 : index) : i64
    %5 = llvm.mlir.constant(48 : i32) : i32
    "llvm.intr.memcpy"(%1, %arg0, %5) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %6 = llvm.getelementptr %1[0, 7, %2, 0] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %7 = llvm.load %6 : !llvm.ptr -> i64
    %8 = llvm.getelementptr %1[0, 7, %2, 1] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %9 = llvm.load %8 : !llvm.ptr -> i64
    %10 = llvm.getelementptr %1[0, 7, %2, 2] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %11 = llvm.load %10 : !llvm.ptr -> i64
    %12 = llvm.sub %3, %7 : i64
    %13 = llvm.sub %4, %7 : i64
    %14 = omp.map.bounds lower_bound(%12 : i64) upper_bound(%13 : i64) extent(%9 : i64) stride(%11 : i64) start_idx(%7 : i64) {stride_in_bytes = true}
    %15 = llvm.getelementptr %arg0[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>

    %16 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>) map_clauses(tofrom) capture(ByRef) var_ptr_ptr(%15 : !llvm.ptr, f32) bounds(%14) -> !llvm.ptr
    %17 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>) map_clauses(to) capture(ByRef) members(%16 : [0] : !llvm.ptr) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%17 -> %arg1, %16 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      omp.terminator
    }

    llvm.return
  }

  llvm.func @control_flow(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = llvm.load %arg1 : !llvm.ptr -> i32
    %1 = llvm.mlir.constant(0 : i32) : i32
    %2 = llvm.icmp "ne" %0, %1 : i32
    llvm.cond_br %2, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    llvm.call @foo() : () -> ()
    %3 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%3 -> %arg2 : !llvm.ptr) {
      omp.terminator
    }
    llvm.call @foo() : () -> ()
    llvm.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    llvm.call @foo() : () -> ()

    %4 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%4 : !llvm.ptr) {
      llvm.call @foo() : () -> ()
      %5 = llvm.load %arg1 : !llvm.ptr -> i32
      %6 = llvm.mlir.constant(0 : i32) : i32
      %7 = llvm.icmp "ne" %5, %6 : i32
      llvm.cond_br %7, ^bb1, ^bb2
    ^bb1:  // pred: ^bb0
      llvm.call @foo() : () -> ()
      %8 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

      omp.target kernel_type(generic) map_entries(%8 -> %arg2 : !llvm.ptr) {
        omp.terminator
      }

      llvm.call @foo() : () -> ()
      llvm.br ^bb2
    ^bb2:  // 2 preds: ^bb0, ^bb1
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.call @foo() : () -> ()

    llvm.return
  }

  llvm.func @block_args(%arg0: !llvm.ptr) {
    omp.parallel private(@privatizer %arg0 -> %arg1 : !llvm.ptr) {
      %0 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

      omp.target kernel_type(generic) map_entries(%0 -> %arg2 : !llvm.ptr) {
        omp.terminator
      }
      omp.terminator
    }

    omp.parallel private(@privatizer %arg0 -> %arg1 : !llvm.ptr) {
      %0 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target_data map_entries(%0 : !llvm.ptr) {
        omp.parallel private(@privatizer %arg1 -> %arg2 : !llvm.ptr) {
          %1 = omp.map.info var_ptr(%arg2 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

          omp.target kernel_type(generic) map_entries(%1 -> %arg3 : !llvm.ptr) {
            omp.terminator
          }
          omp.terminator
        }
        omp.terminator
      }
      omp.terminator
    }

    llvm.return
  }

  llvm.func @reuse_tests() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.addressof @global_scalar : !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%2 : !llvm.ptr) {
      %5 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %6 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

      omp.target kernel_type(generic) map_entries(%5 -> %arg0, %6 -> %arg1 : !llvm.ptr, !llvm.ptr) {
        omp.terminator
      }
      omp.terminator
    }

    %3 = llvm.load %1 : !llvm.ptr -> i32
    %4 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) thread_limit(%3 : i32) map_entries(%4 -> %arg0 : !llvm.ptr) {
      omp.terminator
    }

    omp.target kernel_type(generic) thread_limit(%0 : i32) {
      omp.terminator
    }

    omp.target kernel_type(generic) thread_limit(%0 : i32) {
      omp.terminator
    }

    llvm.return
  }

  llvm.func @all_non_map_clauses(%arg0: !llvm.ptr, %arg1: i32, %arg2: i1) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data device(%arg1 : i32) if(%arg2) map_entries(%0 : !llvm.ptr) {
      omp.terminator
    }

    omp.target kernel_type(generic) allocate(%arg0 : !llvm.ptr -> %arg0 : !llvm.ptr) depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2) thread_limit(%arg1 : i32) in_reduction(@reduction %arg0 -> %arg3 : !llvm.ptr) private(@privatizer %arg0 -> %arg4 : !llvm.ptr) {
      omp.terminator
    }

    omp.target_enter_data depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)
    omp.target_exit_data depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)
    omp.target_update depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)

    llvm.return
  }

  llvm.func @private_with_map_idx(%arg0: !llvm.ptr, %arg1: i64) {
    %0 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, i64)>
    %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, i64)>
    %3 = llvm.extractvalue %2[0] : !llvm.struct<(ptr, i64)>
    %4 = llvm.extractvalue %2[1] : !llvm.struct<(ptr, i64)>
    %5 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %6 = llvm.insertvalue %3, %5[0] : !llvm.struct<(ptr, i64)>
    %7 = llvm.insertvalue %4, %6[1] : !llvm.struct<(ptr, i64)>

    omp.target kernel_type(generic) private(@struct_firstprivatizer %7 -> %arg2 [map_idx=0] : !llvm.struct<(ptr, i64)>) {
      omp.terminator
    }

    llvm.return
  }

  omp.private {type = firstprivate} @struct_firstprivatizer : !llvm.struct<(ptr, i64)> copy {
  ^bb0(%arg0: !llvm.struct<(ptr, i64)>, %arg1: !llvm.struct<(ptr, i64)>):
    omp.yield(%arg0 : !llvm.struct<(ptr, i64)>)
  }

  llvm.func @map_from_global_gep(%arg0: i64) {
    %0 = llvm.mlir.addressof @global_array : !llvm.ptr
    %1 = llvm.getelementptr %0[%arg0] : (!llvm.ptr, i64) -> !llvm.ptr, i8

    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%2 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }

    llvm.return
  }

  llvm.func @reciprocal_a() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%2 -> %arg0 : !llvm.ptr) {
      omp.terminator
    }

    llvm.call @reciprocal_b(%0) : (i64) -> ()

    llvm.return
  }

  llvm.func @reciprocal_b(%arg0 : i64) {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr

    omp.target kernel_type(generic) map_entries(%2 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }

    llvm.call @reciprocal_a() : () -> ()

    llvm.return
  }

  llvm.func @foo() attributes {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter)>, sym_visibility = "private"}
  omp.private {type = firstprivate} @privatizer : i32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> i32
    llvm.store %0, %arg1 : i32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  }
  omp.declare_reduction @reduction : i32 init {

  ^bb0(%arg0: i32):
    %0 = llvm.mlir.constant(0 : i32) : i32
    omp.yield(%0 : i32)
  } combiner {

  ^bb0(%arg0: i32, %arg1: i32):
    %0 = llvm.add %arg0, %arg1 : i32
    omp.yield(%0 : i32)
  }

  llvm.mlir.global external constant @global_scalar() {addr_space = 0 : i32} : i32
  llvm.mlir.global external @global_array() {addr_space = 0 : i32} : !llvm.array<8 x i8>

  llvm.mlir.global external @declare_target_enter_any() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter), automap = false>} : i32
  llvm.mlir.global external @declare_target_enter_host() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (enter), automap = false>} : i32
  llvm.mlir.global external @declare_target_enter_nohost() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (enter), automap = false>} : i32

  llvm.mlir.global external @declare_target_link_any() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (link), automap = false>} : i32
  llvm.mlir.global external @declare_target_link_host() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (link), automap = false>} : i32
  llvm.mlir.global external @declare_target_link_nohost() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (link), automap = false>} : i32

  llvm.func @LangRTPlaceholderFunc(!llvm.ptr {llvm.nocapture}, !llvm.ptr {llvm.nocapture}, !llvm.ptr, i8 {llvm.signext}, i32) attributes {sym_visibility = "private"}
}
"#,
            custom: r#"module attributes {omp.is_target_device = true} {
  llvm.func @external() attributes {sym_visibility = "private"}
  llvm.func @basic_checks(%arg0: !llvm.ptr) -> !llvm.struct<(i32, f32)> {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = llvm.mlir.constant(10 : i32) : i32
    %3 = llvm.mlir.constant(2.500000e+00 : f32) : f32
    llvm.call @foo() : () -> ()
    %4 = llvm.mlir.addressof @global_scalar : !llvm.ptr
    %5 = llvm.mlir.constant(1 : i64) : i64
    %6 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %7 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %8 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %9 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) has_device_addr(%8 -> %arg1 : !llvm.ptr) map_entries(%6 -> %arg2, %7 -> %arg3, %9 -> %arg4 : !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    omp.parallel {
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    %10 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %11 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %12 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %13 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%10, %11, %12, %13 : !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    %14 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target_enter_data map_entries(%14 : !llvm.ptr)
    %15 = omp.map.info var_ptr(%4 : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr
    omp.target_exit_data map_entries(%15 : !llvm.ptr)
    %16 = omp.map.info var_ptr(%1 : !llvm.ptr, !llvm.ptr) map_clauses(to) capture(ByRef) -> !llvm.ptr
    omp.target_update map_entries(%16 : !llvm.ptr)
    llvm.call @foo() : () -> ()
    %17 = llvm.mlir.poison : !llvm.struct<(i32, f32)>
    %18 = llvm.insertvalue %2, %17[0] : !llvm.struct<(i32, f32)> 
    %19 = llvm.insertvalue %3, %18[1] : !llvm.struct<(i32, f32)> 
    llvm.return %19 : !llvm.struct<(i32, f32)>
  }
  llvm.func @member_map_complex_init(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> : (i64) -> !llvm.ptr
    %4 = llvm.mlir.constant(1 : i64) : i64
    %5 = llvm.alloca %4 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)> : (i64) -> !llvm.ptr
    %6 = llvm.mlir.constant(1 : i32) : i32
    %7 = llvm.mlir.constant(0 : i8) : i8
    %8 = llvm.mlir.constant(1 : i64) : i64
    %9 = llvm.mlir.constant(1 : i64) : i64
    %10 = llvm.mlir.zero : !llvm.ptr
    llvm.call @LangRTPlaceholderFunc(%5, %arg0, %10, %7, %6) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i8, i32) -> ()
    %11 = llvm.mlir.constant(384 : i32) : i32
    "llvm.intr.memcpy"(%1, %5, %11) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %12 = llvm.mlir.constant(24 : i32) : i32
    %13 = llvm.getelementptr %1[0, 3] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>
    %14 = llvm.load %13 : !llvm.ptr -> i8
    %15 = llvm.sext %14 : i8 to i32
    %16 = llvm.mlir.constant(24 : i32) : i32
    %17 = llvm.mul %16, %15 : i32
    %18 = llvm.add %12, %17 : i32
    "llvm.intr.memcpy"(%3, %1, %18) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %19 = llvm.getelementptr %3[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>
    %20 = omp.map.info var_ptr(%3 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>) map_clauses(tofrom) capture(ByRef) var_ptr_ptr(%19 : !llvm.ptr, f32) -> !llvm.ptr
    %21 = omp.map.info var_ptr(%3 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>) map_clauses(to) capture(ByRef) members(%20 : [0] : !llvm.ptr) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%21 -> %arg1, %20 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
  llvm.func @target_data(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    %1 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(return_param) capture(ByRef) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%arg2 : !llvm.ptr, !llvm.struct<"MyStruct", (i64)>) map_clauses(return_param) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%0 : !llvm.ptr) use_device_addr(%1 -> %arg3 : !llvm.ptr) use_device_ptr(%2 -> %arg4 : !llvm.ptr) {
      %3 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %4 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %5 = omp.map.info var_ptr(%arg4 : !llvm.ptr, !llvm.struct<"MyStruct", (i64)>) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      llvm.call @foo() : () -> ()
      omp.target kernel_type(generic) map_entries(%3 -> %arg5, %4 -> %arg6, %5 -> %arg7 : !llvm.ptr, !llvm.ptr, !llvm.ptr) {
        omp.terminator
      }
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.return
  }
  llvm.func @no_target(%arg0: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%0 : !llvm.ptr) {
      %1 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target_data map_entries(%1 : !llvm.ptr) {
        llvm.call @foo() : () -> ()
        omp.terminator
      }
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.return
  }
  llvm.func @map_info_members(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)> {alignment = 8 : i64} : (i32) -> !llvm.ptr
    %2 = llvm.mlir.constant(0 : index) : i64
    %3 = llvm.mlir.constant(1 : index) : i64
    %4 = llvm.mlir.constant(9 : index) : i64
    %5 = llvm.mlir.constant(48 : i32) : i32
    "llvm.intr.memcpy"(%1, %arg0, %5) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %6 = llvm.getelementptr %1[0, 7, %2, 0] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %7 = llvm.load %6 : !llvm.ptr -> i64
    %8 = llvm.getelementptr %1[0, 7, %2, 1] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %9 = llvm.load %8 : !llvm.ptr -> i64
    %10 = llvm.getelementptr %1[0, 7, %2, 2] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %11 = llvm.load %10 : !llvm.ptr -> i64
    %12 = llvm.sub %3, %7 : i64
    %13 = llvm.sub %4, %7 : i64
    %14 = omp.map.bounds lower_bound(%12 : i64) upper_bound(%13 : i64) extent(%9 : i64) stride(%11 : i64) start_idx(%7 : i64) {stride_in_bytes = true}
    %15 = llvm.getelementptr %arg0[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>
    %16 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>) map_clauses(tofrom) capture(ByRef) var_ptr_ptr(%15 : !llvm.ptr, f32) bounds(%14) -> !llvm.ptr
    %17 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>) map_clauses(to) capture(ByRef) members(%16 : [0] : !llvm.ptr) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%17 -> %arg1, %16 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
  llvm.func @control_flow(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = llvm.load %arg1 : !llvm.ptr -> i32
    %1 = llvm.mlir.constant(0 : i32) : i32
    %2 = llvm.icmp "ne" %0, %1 : i32
    llvm.cond_br %2, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    llvm.call @foo() : () -> ()
    %3 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%3 -> %arg2 : !llvm.ptr) {
      omp.terminator
    }
    llvm.call @foo() : () -> ()
    llvm.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    llvm.call @foo() : () -> ()
    %4 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%4 : !llvm.ptr) {
      llvm.call @foo() : () -> ()
      %5 = llvm.load %arg1 : !llvm.ptr -> i32
      %6 = llvm.mlir.constant(0 : i32) : i32
      %7 = llvm.icmp "ne" %5, %6 : i32
      llvm.cond_br %7, ^bb1, ^bb2
    ^bb1:  // pred: ^bb0
      llvm.call @foo() : () -> ()
      %8 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target kernel_type(generic) map_entries(%8 -> %arg2 : !llvm.ptr) {
        omp.terminator
      }
      llvm.call @foo() : () -> ()
      llvm.br ^bb2
    ^bb2:  // 2 preds: ^bb0, ^bb1
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.call @foo() : () -> ()
    llvm.return
  }
  llvm.func @block_args(%arg0: !llvm.ptr) {
    omp.parallel private(@privatizer %arg0 -> %arg1 : !llvm.ptr) {
      %0 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target kernel_type(generic) map_entries(%0 -> %arg2 : !llvm.ptr) {
        omp.terminator
      }
      omp.terminator
    }
    omp.parallel private(@privatizer %arg0 -> %arg1 : !llvm.ptr) {
      %0 = omp.map.info var_ptr(%arg1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target_data map_entries(%0 : !llvm.ptr) {
        omp.parallel private(@privatizer %arg1 -> %arg2 : !llvm.ptr) {
          %1 = omp.map.info var_ptr(%arg2 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
          omp.target kernel_type(generic) map_entries(%1 -> %arg3 : !llvm.ptr) {
            omp.terminator
          }
          omp.terminator
        }
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
  llvm.func @reuse_tests() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.addressof @global_scalar : !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data map_entries(%2 : !llvm.ptr) {
      %5 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      %6 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
      omp.target kernel_type(generic) map_entries(%5 -> %arg0, %6 -> %arg1 : !llvm.ptr, !llvm.ptr) {
        omp.terminator
      }
      omp.terminator
    }
    %3 = llvm.load %1 : !llvm.ptr -> i32
    %4 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) thread_limit(%3 : i32) map_entries(%4 -> %arg0 : !llvm.ptr) {
      omp.terminator
    }
    omp.target kernel_type(generic) thread_limit(%0 : i32) {
      omp.terminator
    }
    omp.target kernel_type(generic) thread_limit(%0 : i32) {
      omp.terminator
    }
    llvm.return
  }
  llvm.func @all_non_map_clauses(%arg0: !llvm.ptr, %arg1: i32, %arg2: i1) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target_data device(%arg1 : i32) if(%arg2) map_entries(%0 : !llvm.ptr) {
      omp.terminator
    }
    omp.target kernel_type(generic) allocate(%arg0 : !llvm.ptr -> %arg0 : !llvm.ptr) depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2) thread_limit(%arg1 : i32) in_reduction(@reduction %arg0 -> %arg3 : !llvm.ptr) private(@privatizer %arg0 -> %arg4 : !llvm.ptr) {
      omp.terminator
    }
    omp.target_enter_data depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)
    omp.target_exit_data depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)
    omp.target_update depend(taskdependin -> %arg0 : !llvm.ptr) device(%arg1 : i32) if(%arg2)
    llvm.return
  }
  llvm.func @private_with_map_idx(%arg0: !llvm.ptr, %arg1: i64) {
    %0 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, i64)> 
    %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, i64)> 
    %3 = llvm.extractvalue %2[0] : !llvm.struct<(ptr, i64)> 
    %4 = llvm.extractvalue %2[1] : !llvm.struct<(ptr, i64)> 
    %5 = llvm.mlir.undef : !llvm.struct<(ptr, i64)>
    %6 = llvm.insertvalue %3, %5[0] : !llvm.struct<(ptr, i64)> 
    %7 = llvm.insertvalue %4, %6[1] : !llvm.struct<(ptr, i64)> 
    omp.target kernel_type(generic) private(@struct_firstprivatizer %7 -> %arg2 [map_idx=0] : !llvm.struct<(ptr, i64)>) {
      omp.terminator
    }
    llvm.return
  }
  omp.private {type = firstprivate} @struct_firstprivatizer : !llvm.struct<(ptr, i64)> copy {
  ^bb0(%arg0: !llvm.struct<(ptr, i64)>, %arg1: !llvm.struct<(ptr, i64)>):
    omp.yield(%arg0 : !llvm.struct<(ptr, i64)>)
  }
  llvm.func @map_from_global_gep(%arg0: i64) {
    %0 = llvm.mlir.addressof @global_array : !llvm.ptr
    %1 = llvm.getelementptr %0[%arg0] : (!llvm.ptr, i64) -> !llvm.ptr, i8
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%2 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
  llvm.func @reciprocal_a() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%2 -> %arg0 : !llvm.ptr) {
      omp.terminator
    }
    llvm.call @reciprocal_b(%0) : (i64) -> ()
    llvm.return
  }
  llvm.func @reciprocal_b(%arg0: i64) {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%2 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.call @reciprocal_a() : () -> ()
    llvm.return
  }
  llvm.func @foo() attributes {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter)>, sym_visibility = "private"}
  omp.private {type = firstprivate} @privatizer : i32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> i32
    llvm.store %0, %arg1 : i32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  }
  omp.declare_reduction @reduction : i32 init {
  ^bb0(%arg0: i32):
    %0 = llvm.mlir.constant(0 : i32) : i32
    omp.yield(%0 : i32)
  } combiner {
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = llvm.add %arg0, %arg1 : i32
    omp.yield(%0 : i32)
  }
  llvm.mlir.global external constant @global_scalar() {addr_space = 0 : i32} : i32
  llvm.mlir.global external @global_array() {addr_space = 0 : i32} : !llvm.array<8 x i8>
  llvm.mlir.global external @declare_target_enter_any() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter), automap = false>} : i32
  llvm.mlir.global external @declare_target_enter_host() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (enter), automap = false>} : i32
  llvm.mlir.global external @declare_target_enter_nohost() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (enter), automap = false>} : i32
  llvm.mlir.global external @declare_target_link_any() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (link), automap = false>} : i32
  llvm.mlir.global external @declare_target_link_host() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (link), automap = false>} : i32
  llvm.mlir.global external @declare_target_link_nohost() {addr_space = 0 : i32, omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (link), automap = false>} : i32
  llvm.func @LangRTPlaceholderFunc(!llvm.ptr {llvm.nocapture}, !llvm.ptr {llvm.nocapture}, !llvm.ptr, i8 {llvm.signext}, i32) attributes {sym_visibility = "private"}
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "external", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i32, f32)> (ptr)>, linkage = #llvm.linkage<external>, sym_name = "basic_checks", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg48: !llvm.ptr):
    %88 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %89 = "llvm.alloca"(%88) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %90 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
    %91 = "llvm.mlir.constant"() <{value = 2.500000e+00 : f32}> : () -> f32
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %92 = "llvm.mlir.addressof"() <{global_name = @global_scalar}> : () -> !llvm.ptr
    %93 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %94 = "omp.map.info"(%arg48) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %95 = "omp.map.info"(%92) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %96 = "omp.map.info"(%89) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %97 = "omp.map.info"(%89) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%96, %94, %95, %97) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 3, 0, 0, 0>}> ({
    ^bb0(%arg49: !llvm.ptr, %arg50: !llvm.ptr, %arg51: !llvm.ptr, %arg52: !llvm.ptr):
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    %98 = "omp.map.info"(%arg48) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %99 = "omp.map.info"(%92) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %100 = "omp.map.info"(%89) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %101 = "omp.map.info"(%89) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%98, %99, %100, %101) <{operandSegmentSizes = array<i32: 0, 0, 4, 0, 0, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    %102 = "omp.map.info"(%arg48) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_enter_data"(%102) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>}> : (!llvm.ptr) -> ()
    %103 = "omp.map.info"(%92) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_exit_data"(%103) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>}> : (!llvm.ptr) -> ()
    %104 = "omp.map.info"(%89) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_update"(%104) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>}> : (!llvm.ptr) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %105 = "llvm.mlir.poison"() : () -> !llvm.struct<(i32, f32)>
    %106 = "llvm.insertvalue"(%105, %90) <{position = array<i64: 0>}> : (!llvm.struct<(i32, f32)>, i32) -> !llvm.struct<(i32, f32)>
    %107 = "llvm.insertvalue"(%106, %91) <{position = array<i64: 1>}> : (!llvm.struct<(i32, f32)>, f32) -> !llvm.struct<(i32, f32)>
    "llvm.return"(%107) : (!llvm.struct<(i32, f32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "member_map_complex_init", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg45: !llvm.ptr):
    %66 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %67 = "llvm.alloca"(%66) <{alignment = 8 : i64, elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>}> : (i32) -> !llvm.ptr
    %68 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %69 = "llvm.alloca"(%68) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>}> : (i64) -> !llvm.ptr
    %70 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %71 = "llvm.alloca"(%70) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>}> : (i64) -> !llvm.ptr
    %72 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %73 = "llvm.mlir.constant"() <{value = 0 : i8}> : () -> i8
    %74 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %75 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %76 = "llvm.mlir.zero"() : () -> !llvm.ptr
    "llvm.call"(%71, %arg45, %76, %73, %72) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @LangRTPlaceholderFunc, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 5, 0>}> : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i8, i32) -> ()
    %77 = "llvm.mlir.constant"() <{value = 384 : i32}> : () -> i32
    "llvm.intr.memcpy"(%67, %71, %77) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %78 = "llvm.mlir.constant"() <{value = 24 : i32}> : () -> i32
    %79 = "llvm.getelementptr"(%67) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 3>}> : (!llvm.ptr) -> !llvm.ptr
    %80 = "llvm.load"(%79) <{ordering = 0 : i64}> : (!llvm.ptr) -> i8
    %81 = "llvm.sext"(%80) : (i8) -> i32
    %82 = "llvm.mlir.constant"() <{value = 24 : i32}> : () -> i32
    %83 = "llvm.mul"(%82, %81) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    %84 = "llvm.add"(%78, %83) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.intr.memcpy"(%69, %67, %84) <{isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %85 = "llvm.getelementptr"(%69) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 0>}> : (!llvm.ptr) -> !llvm.ptr
    %86 = "omp.map.info"(%69, %85) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, partial_map = false, var_ptr_ptr_type = f32, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    %87 = "omp.map.info"(%69, %86) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, members_index = [[0]], operandSegmentSizes = array<i32: 1, 0, 1, 0>, partial_map = false, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<15 x array<3 x i64>>)>}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "omp.target"(%87, %86) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0>}> ({
    ^bb0(%arg46: !llvm.ptr, %arg47: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "target_data", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg37: !llvm.ptr, %arg38: !llvm.ptr, %arg39: !llvm.ptr):
    %60 = "omp.map.info"(%arg37) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %61 = "omp.map.info"(%arg38) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags return_param>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %62 = "omp.map.info"(%arg39) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags return_param>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.struct<"MyStruct", (i64)>}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%60, %61, %62) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 1, 1>}> ({
    ^bb0(%arg40: !llvm.ptr, %arg41: !llvm.ptr):
      %63 = "omp.map.info"(%arg37) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      %64 = "omp.map.info"(%arg40) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      %65 = "omp.map.info"(%arg41) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.struct<"MyStruct", (i64)>}> : (!llvm.ptr) -> !llvm.ptr
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.target"(%63, %64, %65) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0>}> ({
      ^bb0(%arg42: !llvm.ptr, %arg43: !llvm.ptr, %arg44: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "no_target", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg36: !llvm.ptr):
    %58 = "omp.map.info"(%arg36) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%58) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      %59 = "omp.map.info"(%arg36) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.target_data"(%59) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
        "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "map_info_members", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg33: !llvm.ptr):
    %40 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %41 = "llvm.alloca"(%40) <{alignment = 8 : i64, elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>}> : (i32) -> !llvm.ptr
    %42 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %43 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %44 = "llvm.mlir.constant"() <{value = 9 : index}> : () -> i64
    %45 = "llvm.mlir.constant"() <{value = 48 : i32}> : () -> i32
    "llvm.intr.memcpy"(%41, %arg33, %45) <{arg_attrs = [{llvm.align = 8 : i64}, {llvm.align = 8 : i64}, {}], isVolatile = false}> : (!llvm.ptr, !llvm.ptr, i32) -> ()
    %46 = "llvm.getelementptr"(%41, %42) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 7, -2147483648, 0>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %47 = "llvm.load"(%46) <{ordering = 0 : i64}> : (!llvm.ptr) -> i64
    %48 = "llvm.getelementptr"(%41, %42) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 7, -2147483648, 1>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %49 = "llvm.load"(%48) <{ordering = 0 : i64}> : (!llvm.ptr) -> i64
    %50 = "llvm.getelementptr"(%41, %42) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 7, -2147483648, 2>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %51 = "llvm.load"(%50) <{ordering = 0 : i64}> : (!llvm.ptr) -> i64
    %52 = "llvm.sub"(%43, %47) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    %53 = "llvm.sub"(%44, %47) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    %54 = "omp.map.bounds"(%52, %53, %49, %51, %47) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>, stride_in_bytes = true}> : (i64, i64, i64, i64, i64) -> !omp.map_bounds_ty
    %55 = "llvm.getelementptr"(%arg33) <{elem_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 0>}> : (!llvm.ptr) -> !llvm.ptr
    %56 = "omp.map.info"(%arg33, %55, %54) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 1, 0, 1>, partial_map = false, var_ptr_ptr_type = f32, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>}> : (!llvm.ptr, !llvm.ptr, !omp.map_bounds_ty) -> !llvm.ptr
    %57 = "omp.map.info"(%arg33, %56) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, members_index = [[0]], operandSegmentSizes = array<i32: 1, 0, 1, 0>, partial_map = false, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8, array<1 x array<3 x i64>>)>}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "omp.target"(%57, %56) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0>}> ({
    ^bb0(%arg34: !llvm.ptr, %arg35: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "control_flow", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg29: !llvm.ptr, %arg30: !llvm.ptr):
    %31 = "llvm.load"(%arg30) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    %32 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %33 = "llvm.icmp"(%31, %32) <{predicate = 1 : i64}> : (i32, i32) -> i1
    "llvm.cond_br"(%33)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %34 = "omp.map.info"(%arg29) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%34) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg32: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    %35 = "omp.map.info"(%arg29) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%35) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      %36 = "llvm.load"(%arg30) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %37 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
      %38 = "llvm.icmp"(%36, %37) <{predicate = 1 : i64}> : (i32, i32) -> i1
      "llvm.cond_br"(%38)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb1:  // pred: ^bb0
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      %39 = "omp.map.info"(%arg29) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.target"(%39) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
      ^bb0(%arg31: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "llvm.br"()[^bb2] : () -> ()
    ^bb2:  // 2 preds: ^bb0, ^bb1
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "block_args", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg23: !llvm.ptr):
    "omp.parallel"(%arg23) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>, private_syms = [@privatizer]}> ({
    ^bb0(%arg27: !llvm.ptr):
      %30 = "omp.map.info"(%arg27) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.target"(%30) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
      ^bb0(%arg28: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "omp.parallel"(%arg23) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>, private_syms = [@privatizer]}> ({
    ^bb0(%arg24: !llvm.ptr):
      %28 = "omp.map.info"(%arg24) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.target_data"(%28) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
        "omp.parallel"(%arg24) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>, private_syms = [@privatizer]}> ({
        ^bb0(%arg25: !llvm.ptr):
          %29 = "omp.map.info"(%arg25) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
          "omp.target"(%29) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
          ^bb0(%arg26: !llvm.ptr):
            "omp.terminator"() : () -> ()
          }) : (!llvm.ptr) -> ()
          "omp.terminator"() : () -> ()
        }) : (!llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "reuse_tests", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %21 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %22 = "llvm.mlir.addressof"() <{global_name = @global_scalar}> : () -> !llvm.ptr
    %23 = "omp.map.info"(%22) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%23) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      %26 = "omp.map.info"(%22) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      %27 = "omp.map.info"(%22) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.target"(%26, %27) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0>}> ({
      ^bb0(%arg21: !llvm.ptr, %arg22: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    %24 = "llvm.load"(%22) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    %25 = "omp.map.info"(%22) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%25, %24) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 1>}> ({
    ^bb0(%arg20: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, i32) -> ()
    "omp.target"(%21) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "omp.target"(%21) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "all_non_map_clauses", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg15: !llvm.ptr, %arg16: i32, %arg17: i1):
    %20 = "omp.map.info"(%arg15) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%arg16, %arg17, %20) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32, i1, !llvm.ptr) -> ()
    "omp.target"(%arg15, %arg15, %arg15, %arg16, %arg17, %arg15, %arg15, %arg16) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependin)>], in_reduction_byref = array<i1: false>, in_reduction_syms = [@reduction], kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 1, 1>, private_maps = array<i64: -1>, private_syms = [@privatizer]}> ({
    ^bb0(%arg18: !llvm.ptr, %arg19: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr, i32, i1, !llvm.ptr, !llvm.ptr, i32) -> ()
    "omp.target_enter_data"(%arg15, %arg16, %arg17) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependin)>], operandSegmentSizes = array<i32: 1, 0, 1, 1, 0, 0>}> : (!llvm.ptr, i32, i1) -> ()
    "omp.target_exit_data"(%arg15, %arg16, %arg17) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependin)>], operandSegmentSizes = array<i32: 1, 0, 1, 1, 0, 0>}> : (!llvm.ptr, i32, i1) -> ()
    "omp.target_update"(%arg15, %arg16, %arg17) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependin)>], operandSegmentSizes = array<i32: 1, 0, 1, 1, 0, 0>}> : (!llvm.ptr, i32, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i64)>, linkage = #llvm.linkage<external>, sym_name = "private_with_map_idx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg12: !llvm.ptr, %arg13: i64):
    %12 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, i64)>
    %13 = "llvm.insertvalue"(%12, %arg12) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> !llvm.struct<(ptr, i64)>
    %14 = "llvm.insertvalue"(%13, %arg13) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>, i64) -> !llvm.struct<(ptr, i64)>
    %15 = "llvm.extractvalue"(%14) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>) -> !llvm.ptr
    %16 = "llvm.extractvalue"(%14) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>) -> i64
    %17 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, i64)>
    %18 = "llvm.insertvalue"(%17, %15) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, i64)>, !llvm.ptr) -> !llvm.struct<(ptr, i64)>
    %19 = "llvm.insertvalue"(%18, %16) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, i64)>, i64) -> !llvm.struct<(ptr, i64)>
    "omp.target"(%19) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>, private_maps = array<i64: 0>, private_syms = [@struct_firstprivatizer]}> ({
    ^bb0(%arg14: !llvm.struct<(ptr, i64)>):
      "omp.terminator"() : () -> ()
    }) : (!llvm.struct<(ptr, i64)>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "struct_firstprivatizer", type = !llvm.struct<(ptr, i64)>}> ({
  }, {
  ^bb0(%arg10: !llvm.struct<(ptr, i64)>, %arg11: !llvm.struct<(ptr, i64)>):
    "omp.yield"(%arg10) : (!llvm.struct<(ptr, i64)>) -> ()
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64)>, linkage = #llvm.linkage<external>, sym_name = "map_from_global_gep", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: i64):
    %9 = "llvm.mlir.addressof"() <{global_name = @global_array}> : () -> !llvm.ptr
    %10 = "llvm.getelementptr"(%9, %arg8) <{elem_type = i8, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %11 = "omp.map.info"(%10) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%11) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg9: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "reciprocal_a", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %6 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %7 = "llvm.alloca"(%6) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %8 = "omp.map.info"(%7) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%8) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg7: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.call"(%6) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @reciprocal_b, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64)>, linkage = #llvm.linkage<external>, sym_name = "reciprocal_b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: i64):
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %5 = "omp.map.info"(%4) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%5) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg6: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @reciprocal_a, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter)>} : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "privatizer", type = i32}> ({
  }, {
  ^bb0(%arg3: !llvm.ptr, %arg4: !llvm.ptr):
    %2 = "llvm.load"(%arg3) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%2, %arg4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.yield"(%arg4) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "omp.declare_reduction"() <{sym_name = "reduction", type = i32}> ({
  }, {
  ^bb0(%arg2: i32):
    %1 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.yield"(%1) : (i32) -> ()
  }, {
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "llvm.add"(%arg0, %arg1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "omp.yield"(%0) : (i32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "global_scalar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = !llvm.array<8 x i8>, linkage = #llvm.linkage<external>, sym_name = "global_array", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_enter_any", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (enter), automap = false>} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_enter_host", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (enter), automap = false>} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_enter_nohost", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (enter), automap = false>} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_link_any", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (any), capture_clause = (link), automap = false>} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_link_host", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (link), automap = false>} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "declare_target_link_nohost", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) {omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (link), automap = false>} : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{llvm.nocapture}, {llvm.nocapture}, {}, {llvm.signext}, {}], function_type = !llvm.func<void (ptr, ptr, ptr, i8, i32)>, linkage = #llvm.linkage<external>, sym_name = "LangRTPlaceholderFunc", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) {omp.is_target_device = true} : () -> ()

"#,
        }
        accept omp_dialect_cover_2 {
            input: r#"omp.private {type = private} @_QFtestEi_private_i32 : i32
omp.private {type = firstprivate} @_QFtestEarg_firstprivate_i32 : i32 init {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  llvm.call @_init(%arg0, %arg1) : (!llvm.ptr, !llvm.ptr) -> ()
  omp.yield(%arg1 : !llvm.ptr)
} copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  llvm.call @_copy(%arg0, %arg1) : (!llvm.ptr, !llvm.ptr) -> ()
  omp.yield(%arg1 : !llvm.ptr)
} dealloc {
^bb0(%arg0: !llvm.ptr):
  llvm.call @_dealloc(%arg0) : (!llvm.ptr) -> ()
  omp.yield
}

// Test cancelling implicit taskgroup created by taskloop
llvm.func @_QPtest(%arg0: !llvm.ptr {fir.bindc_name = "arg", llvm.noalias, llvm.nocapture}) {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(100 : i32) : i32
  %2 = llvm.mlir.constant(1 : i64) : i64
  %3 = llvm.alloca %2 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
  omp.taskloop.context private(@_QFtestEarg_firstprivate_i32 %arg0 -> %arg1, @_QFtestEi_private_i32 %3 -> %arg2 : !llvm.ptr, !llvm.ptr) {
    omp.taskloop.wrapper {
      omp.loop_nest (%arg3) : i32 = (%0) to (%1) inclusive step (%0) {
        llvm.store %arg3, %arg2 : i32, !llvm.ptr
        llvm.call @_QPbefore(%arg1) : (!llvm.ptr) -> ()
        omp.cancellation_point cancellation_construct_type(taskgroup)
        llvm.call @_QPafter(%arg1) : (!llvm.ptr) -> ()
        omp.yield
      }
    }
    omp.terminator
  } {omp.combined}
  llvm.return
}


// Tesk cancelling explicit taskgroup enclosing taskloop
llvm.func @_QPtest2(%arg0: !llvm.ptr {fir.bindc_name = "arg", llvm.noalias, llvm.nocapture}) {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(100 : i32) : i32
  %2 = llvm.mlir.constant(1 : i64) : i64
  %3 = llvm.alloca %2 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
  omp.taskgroup {
    omp.taskloop.context nogroup private(@_QFtestEarg_firstprivate_i32 %arg0 -> %arg1, @_QFtestEi_private_i32 %3 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      omp.taskloop.wrapper {
        omp.loop_nest (%arg3) : i32 = (%0) to (%1) inclusive step (%0) {
          llvm.store %arg3, %arg2 : i32, !llvm.ptr
          llvm.call @_QPbefore(%arg1) : (!llvm.ptr) -> ()
          omp.cancellation_point cancellation_construct_type(taskgroup)
          llvm.call @_QPafter(%arg1) : (!llvm.ptr) -> ()
          omp.yield
        }
      }
      omp.terminator
    } {omp.combined}
    omp.terminator
  }
  llvm.return
}


llvm.func @_QPbefore(!llvm.ptr) attributes {sym_visibility = "private"}
llvm.func @_QPafter(!llvm.ptr) attributes {sym_visibility = "private"}
llvm.func @_init(!llvm.ptr, !llvm.ptr) attributes {sym_visibility = "private"}
llvm.func @_copy(!llvm.ptr, !llvm.ptr) attributes {sym_visibility = "private"}
llvm.func @_dealloc(!llvm.ptr) attributes {sym_visibility = "private"}
"#,
            custom: r#"module {
  omp.private {type = private} @_QFtestEi_private_i32 : i32
  omp.private {type = firstprivate} @_QFtestEarg_firstprivate_i32 : i32 init {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    llvm.call @_init(%arg0, %arg1) : (!llvm.ptr, !llvm.ptr) -> ()
    omp.yield(%arg1 : !llvm.ptr)
  } copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    llvm.call @_copy(%arg0, %arg1) : (!llvm.ptr, !llvm.ptr) -> ()
    omp.yield(%arg1 : !llvm.ptr)
  } dealloc {
  ^bb0(%arg0: !llvm.ptr):
    llvm.call @_dealloc(%arg0) : (!llvm.ptr) -> ()
    omp.yield
  }
  llvm.func @_QPtest(%arg0: !llvm.ptr {fir.bindc_name = "arg", llvm.noalias, llvm.nocapture}) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(100 : i32) : i32
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    omp.taskloop.context private(@_QFtestEarg_firstprivate_i32 %arg0 -> %arg1, @_QFtestEi_private_i32 %3 -> %arg2 : !llvm.ptr, !llvm.ptr) {
      omp.taskloop.wrapper {
        omp.loop_nest (%arg3) : i32 = (%0) to (%1) inclusive step (%0) {
          llvm.store %arg3, %arg2 : i32, !llvm.ptr
          llvm.call @_QPbefore(%arg1) : (!llvm.ptr) -> ()
          omp.cancellation_point cancellation_construct_type(taskgroup)
          llvm.call @_QPafter(%arg1) : (!llvm.ptr) -> ()
          omp.yield
        }
      }
      omp.terminator
    } {omp.combined}
    llvm.return
  }
  llvm.func @_QPtest2(%arg0: !llvm.ptr {fir.bindc_name = "arg", llvm.noalias, llvm.nocapture}) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(100 : i32) : i32
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    omp.taskgroup {
      omp.taskloop.context nogroup private(@_QFtestEarg_firstprivate_i32 %arg0 -> %arg1, @_QFtestEi_private_i32 %3 -> %arg2 : !llvm.ptr, !llvm.ptr) {
        omp.taskloop.wrapper {
          omp.loop_nest (%arg3) : i32 = (%0) to (%1) inclusive step (%0) {
            llvm.store %arg3, %arg2 : i32, !llvm.ptr
            llvm.call @_QPbefore(%arg1) : (!llvm.ptr) -> ()
            omp.cancellation_point cancellation_construct_type(taskgroup)
            llvm.call @_QPafter(%arg1) : (!llvm.ptr) -> ()
            omp.yield
          }
        }
        omp.terminator
      } {omp.combined}
      omp.terminator
    }
    llvm.return
  }
  llvm.func @_QPbefore(!llvm.ptr) attributes {sym_visibility = "private"}
  llvm.func @_QPafter(!llvm.ptr) attributes {sym_visibility = "private"}
  llvm.func @_init(!llvm.ptr, !llvm.ptr) attributes {sym_visibility = "private"}
  llvm.func @_copy(!llvm.ptr, !llvm.ptr) attributes {sym_visibility = "private"}
  llvm.func @_dealloc(!llvm.ptr) attributes {sym_visibility = "private"}
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFtestEi_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "_QFtestEarg_firstprivate_i32", type = i32}> ({
  ^bb0(%arg11: !llvm.ptr, %arg12: !llvm.ptr):
    "llvm.call"(%arg11, %arg12) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_init, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 2, 0>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "omp.yield"(%arg12) : (!llvm.ptr) -> ()
  }, {
  ^bb0(%arg9: !llvm.ptr, %arg10: !llvm.ptr):
    "llvm.call"(%arg9, %arg10) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_copy, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 2, 0>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "omp.yield"(%arg10) : (!llvm.ptr) -> ()
  }, {
  ^bb0(%arg8: !llvm.ptr):
    "llvm.call"(%arg8) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_dealloc, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "omp.yield"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "arg", llvm.noalias, llvm.nocapture}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPtest", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr):
    %4 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %5 = "llvm.mlir.constant"() <{value = 100 : i32}> : () -> i32
    %6 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %7 = "llvm.alloca"(%6) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    "omp.taskloop.context"(%arg4, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 2, 0>, private_syms = [@_QFtestEarg_firstprivate_i32, @_QFtestEi_private_i32]}> ({
    ^bb0(%arg5: !llvm.ptr, %arg6: !llvm.ptr):
      "omp.taskloop.wrapper"() ({
        "omp.loop_nest"(%4, %5, %4) <{loop_inclusive}> ({
        ^bb0(%arg7: i32):
          "llvm.store"(%arg7, %arg6) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
          "llvm.call"(%arg5) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QPbefore, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
          "omp.cancellation_point"() <{cancel_directive = #omp<cancellationconstructtype taskgroup>}> : () -> ()
          "llvm.call"(%arg5) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QPafter, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
          "omp.yield"() : () -> ()
        }) : (i32, i32, i32) -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) {omp.combined} : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "arg", llvm.noalias, llvm.nocapture}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPtest2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 100 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %3 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      "omp.taskloop.context"(%arg0, %3) <{nogroup, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 2, 0>, private_syms = [@_QFtestEarg_firstprivate_i32, @_QFtestEi_private_i32]}> ({
      ^bb0(%arg1: !llvm.ptr, %arg2: !llvm.ptr):
        "omp.taskloop.wrapper"() ({
          "omp.loop_nest"(%0, %1, %0) <{loop_inclusive}> ({
          ^bb0(%arg3: i32):
            "llvm.store"(%arg3, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
            "llvm.call"(%arg1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QPbefore, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
            "omp.cancellation_point"() <{cancel_directive = #omp<cancellationconstructtype taskgroup>}> : () -> ()
            "llvm.call"(%arg1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QPafter, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
            "omp.yield"() : () -> ()
          }) : (i32, i32, i32) -> ()
        }) : () -> ()
        "omp.terminator"() : () -> ()
      }) {omp.combined} : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPbefore", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPafter", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "_init", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "_copy", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_dealloc", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_3 {
            input: r#"// Test that linear variables in worksharing+SIMD loops with ordered regions
// are correctly rewritten to use .linear_result in:
// 1. The ordered region (omp.ordered.region)
// 2. Code after the ordered region (omp_region.finalize)
//
// This tests "omp ordered simd" nested in  "omp do simd ordered" case
// !$omp do simd ordered
// do i = 1, n
//     a(i) = b(i) * 10
//         !$omp ordered simd
//             print *, a(i)
//         !$omp end ordered
//     c(i) = a(i) * 2
// end do
// !$omp end do simd

module {
  omp.private {type = private} @i_private_i32 : i32

  llvm.func @wsloop_simd_ordered_linear() {
    %c0_i64 = llvm.mlir.constant(0 : i64) : i64
    %c1_i64 = llvm.mlir.constant(1 : i64) : i64
    %c1_i32 = llvm.mlir.constant(1 : i32) : i32
    %c100_i32 = llvm.mlir.constant(100 : i32) : i32
    %c10_val = llvm.mlir.constant(10 : i32) : i32
    %c2 = llvm.mlir.constant(2 : i32) : i32

    // Allocate arrays and loop variable
    %c100_i64 = llvm.mlir.constant(100 : i64) : i64
    %a = llvm.alloca %c100_i64 x i32 : (i64) -> !llvm.ptr
    %b = llvm.alloca %c100_i64 x i32 : (i64) -> !llvm.ptr
    %c = llvm.alloca %c100_i64 x i32 : (i64) -> !llvm.ptr
    %i = llvm.alloca %c1_i64 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr


    omp.wsloop ordered(0) {
      omp.simd linear(%i : !llvm.ptr = %c1_i32 : i32) private(@i_private_i32 %i -> %arg0 : !llvm.ptr) {
        omp.loop_nest (%iv) : i32 = (%c1_i32) to (%c100_i32) inclusive step (%c1_i32) {
          llvm.store %iv, %arg0 : i32, !llvm.ptr

          // Compute a[i] = b[i] * 10
          %i_val = llvm.load %arg0 : !llvm.ptr -> i32
          %i_idx = llvm.sext %i_val : i32 to i64
          %i_off = llvm.sub %i_idx, %c1_i64 : i64
          %b_ptr = llvm.getelementptr %b[%i_off] : (!llvm.ptr, i64) -> !llvm.ptr, i32
          %b_val = llvm.load %b_ptr : !llvm.ptr -> i32
          %a_val = llvm.mul %b_val, %c10_val : i32
          %a_ptr = llvm.getelementptr %a[%i_off] : (!llvm.ptr, i64) -> !llvm.ptr, i32
          llvm.store %a_val, %a_ptr : i32, !llvm.ptr

          // Ordered region
          omp.ordered.region par_level_simd {
            %i_ord = llvm.load %arg0 : !llvm.ptr -> i32
            %i_ord_idx = llvm.sext %i_ord : i32 to i64
            %i_ord_off = llvm.sub %i_ord_idx, %c1_i64 : i64
            %a_ord_ptr = llvm.getelementptr %a[%i_ord_off] : (!llvm.ptr, i64) -> !llvm.ptr, i32
            %a_ord_val = llvm.load %a_ord_ptr : !llvm.ptr -> i32

            omp.terminator
          }

          // Compute c[i] = a[i] * 2 (code after ordered region)
          %i_post = llvm.load %arg0 : !llvm.ptr -> i32
          %i_post_idx = llvm.sext %i_post : i32 to i64
          %i_post_off = llvm.sub %i_post_idx, %c1_i64 : i64
          %a_post_ptr = llvm.getelementptr %a[%i_post_off] : (!llvm.ptr, i64) -> !llvm.ptr, i32
          %a_post_val = llvm.load %a_post_ptr : !llvm.ptr -> i32
          %c_val = llvm.mul %a_post_val, %c2 : i32
          %c_ptr = llvm.getelementptr %c[%i_post_off] : (!llvm.ptr, i64) -> !llvm.ptr, i32
          llvm.store %c_val, %c_ptr : i32, !llvm.ptr

          omp.yield
        }
      } {linear_var_types = [i32], omp.composite}
    } {omp.composite}
    llvm.return
  }
}
"#,
            custom: r#"module {
  omp.private {type = private} @i_private_i32 : i32
  llvm.func @wsloop_simd_ordered_linear() {
    %0 = llvm.mlir.constant(0 : i64) : i64
    %1 = llvm.mlir.constant(1 : i64) : i64
    %2 = llvm.mlir.constant(1 : i32) : i32
    %3 = llvm.mlir.constant(100 : i32) : i32
    %4 = llvm.mlir.constant(10 : i32) : i32
    %5 = llvm.mlir.constant(2 : i32) : i32
    %6 = llvm.mlir.constant(100 : i64) : i64
    %7 = llvm.alloca %6 x i32 : (i64) -> !llvm.ptr
    %8 = llvm.alloca %6 x i32 : (i64) -> !llvm.ptr
    %9 = llvm.alloca %6 x i32 : (i64) -> !llvm.ptr
    %10 = llvm.alloca %1 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    omp.wsloop ordered(0) {
      omp.simd linear(%10 : !llvm.ptr = %2 : i32) private(@i_private_i32 %10 -> %arg0 : !llvm.ptr) {
        omp.loop_nest (%arg1) : i32 = (%2) to (%3) inclusive step (%2) {
          llvm.store %arg1, %arg0 : i32, !llvm.ptr
          %11 = llvm.load %arg0 : !llvm.ptr -> i32
          %12 = llvm.sext %11 : i32 to i64
          %13 = llvm.sub %12, %1 : i64
          %14 = llvm.getelementptr %8[%13] : (!llvm.ptr, i64) -> !llvm.ptr, i32
          %15 = llvm.load %14 : !llvm.ptr -> i32
          %16 = llvm.mul %15, %4 : i32
          %17 = llvm.getelementptr %7[%13] : (!llvm.ptr, i64) -> !llvm.ptr, i32
          llvm.store %16, %17 : i32, !llvm.ptr
          omp.ordered.region par_level_simd {
            %25 = llvm.load %arg0 : !llvm.ptr -> i32
            %26 = llvm.sext %25 : i32 to i64
            %27 = llvm.sub %26, %1 : i64
            %28 = llvm.getelementptr %7[%27] : (!llvm.ptr, i64) -> !llvm.ptr, i32
            %29 = llvm.load %28 : !llvm.ptr -> i32
            omp.terminator
          }
          %18 = llvm.load %arg0 : !llvm.ptr -> i32
          %19 = llvm.sext %18 : i32 to i64
          %20 = llvm.sub %19, %1 : i64
          %21 = llvm.getelementptr %7[%20] : (!llvm.ptr, i64) -> !llvm.ptr, i32
          %22 = llvm.load %21 : !llvm.ptr -> i32
          %23 = llvm.mul %22, %5 : i32
          %24 = llvm.getelementptr %9[%20] : (!llvm.ptr, i64) -> !llvm.ptr, i32
          llvm.store %23, %24 : i32, !llvm.ptr
          omp.yield
        }
      } {linear_var_types = [i32], omp.composite}
    } {omp.composite}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "i_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "wsloop_simd_ordered_linear", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "llvm.mlir.constant"() <{value = 100 : i32}> : () -> i32
    %4 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
    %5 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    %6 = "llvm.mlir.constant"() <{value = 100 : i64}> : () -> i64
    %7 = "llvm.alloca"(%6) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %8 = "llvm.alloca"(%6) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %9 = "llvm.alloca"(%6) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %10 = "llvm.alloca"(%1) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 0 : i64}> ({
      "omp.simd"(%10, %2, %10) <{linear_modifiers = [unit], linear_var_types = [i32], operandSegmentSizes = array<i32: 0, 0, 1, 1, 0, 1, 0>, private_syms = [@i_private_i32]}> ({
      ^bb0(%arg0: !llvm.ptr):
        "omp.loop_nest"(%2, %3, %2) <{loop_inclusive}> ({
        ^bb0(%arg1: i32):
          "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
          %11 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
          %12 = "llvm.sext"(%11) : (i32) -> i64
          %13 = "llvm.sub"(%12, %1) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
          %14 = "llvm.getelementptr"(%8, %13) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
          %15 = "llvm.load"(%14) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
          %16 = "llvm.mul"(%15, %4) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
          %17 = "llvm.getelementptr"(%7, %13) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
          "llvm.store"(%16, %17) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
          "omp.ordered.region"() <{par_level_simd}> ({
            %25 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
            %26 = "llvm.sext"(%25) : (i32) -> i64
            %27 = "llvm.sub"(%26, %1) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
            %28 = "llvm.getelementptr"(%7, %27) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
            %29 = "llvm.load"(%28) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
            "omp.terminator"() : () -> ()
          }) : () -> ()
          %18 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
          %19 = "llvm.sext"(%18) : (i32) -> i64
          %20 = "llvm.sub"(%19, %1) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
          %21 = "llvm.getelementptr"(%7, %20) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
          %22 = "llvm.load"(%21) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
          %23 = "llvm.mul"(%22, %5) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
          %24 = "llvm.getelementptr"(%9, %20) <{elem_type = i32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
          "llvm.store"(%23, %24) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
          "omp.yield"() : () -> ()
        }) : (i32, i32, i32) -> ()
      }) {omp.composite} : (!llvm.ptr, i32, !llvm.ptr) -> ()
    }) {omp.composite} : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_4 {
            input: r#"omp.declare_mapper @my_mapper : !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)> {
^bb0(%arg0: !llvm.ptr):
  %0 = llvm.mlir.constant(0 : i32) : i32
  %1 = llvm.getelementptr %arg0[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)>
  %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = "var%data"}
  %3 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)>) map_clauses(tofrom) capture(ByRef) members(%2 : [0] : !llvm.ptr) -> !llvm.ptr {name = "var", partial_map = true}
  omp.declare_mapper.info map_entries(%3, %2 : !llvm.ptr, !llvm.ptr)
}

func.func @omp_dist_schedule(%arg0: i32) {
  %c1_i32 = arith.constant 1 : i32
  %c1024_i32 = arith.constant 1024 : i32
  %c16_i32 = arith.constant 16 : i32
  %c8_i32 = arith.constant 8 : i32
  omp.teams num_teams( to %c8_i32 : i32) thread_limit(%c16_i32 : i32) {
    omp.distribute dist_schedule_static dist_schedule_chunk_size(%c1024_i32 : i32) {
      omp.loop_nest (%arg1) : i32 = (%c1_i32) to (%arg0) inclusive step (%c1_i32) {
        omp.terminator
      }
    }
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  omp.declare_mapper @my_mapper : !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)> {
  ^bb0(%arg0: !llvm.ptr):
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = llvm.getelementptr %arg0[0, 0] : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)>
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = "var%data"}
    %3 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)>) map_clauses(tofrom) capture(ByRef) members(%2 : [0] : !llvm.ptr) -> !llvm.ptr {name = "var", partial_map = true}
    omp.declare_mapper.info map_entries(%3, %2 : !llvm.ptr, !llvm.ptr)
  }
  func.func @omp_dist_schedule(%arg0: i32) {
    %c1_i32 = arith.constant 1 : i32
    %c1024_i32 = arith.constant 1024 : i32
    %c16_i32 = arith.constant 16 : i32
    %c8_i32 = arith.constant 8 : i32
    omp.teams num_teams( to %c8_i32 : i32) thread_limit(%c16_i32 : i32) {
      omp.distribute dist_schedule_static dist_schedule_chunk_size(%c1024_i32 : i32) {
        omp.loop_nest (%arg1) : i32 = (%c1_i32) to (%arg0) inclusive step (%c1_i32) {
          omp.terminator
        }
      }
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_mapper"() <{sym_name = "my_mapper", type = !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)>}> ({
  ^bb0(%arg2: !llvm.ptr):
    %4 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %5 = "llvm.getelementptr"(%arg2) <{elem_type = !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 0>}> : (!llvm.ptr) -> !llvm.ptr
    %6 = "omp.map.info"(%5) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "var%data", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %7 = "omp.map.info"(%arg2, %6) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, members_index = [[0]], name = "var", operandSegmentSizes = array<i32: 1, 0, 1, 0>, partial_map = true, var_ptr_type = !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)>}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "omp.declare_mapper.info"(%7, %6) <{operandSegmentSizes = array<i32: 2, 0>}> : (!llvm.ptr, !llvm.ptr) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_dist_schedule"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1024 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 16 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 8 : i32}> : () -> i32
    "omp.teams"(%3, %2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 1>}> ({
      "omp.distribute"(%1) <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 1, 0>}> ({
        "omp.loop_nest"(%0, %arg0, %0) <{loop_inclusive}> ({
        ^bb0(%arg1: i32):
          "omp.terminator"() : () -> ()
        }) : (i32, i32, i32) -> ()
      }) : (i32) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_5 {
            input: r#"// Tests that no privatization barrier is added for operations inside of SINGLE.
// The specific combination here (wsloop inside of single) may not be valid
// OpenMP. This combination was chosen so that this patch did not have to wait
// for taskloop support. If it ever becomes a problem having a wsloop inside
// of single, this can be updated to use taskloop.

omp.private {type = private} @_QFwsloop_privateEi_private_ref_i32 : i32

llvm.func @foo_free(!llvm.ptr)

omp.private {type = firstprivate} @_QFwsloop_privateEc_firstprivate_ref_c8 : !llvm.array<1 x i8> copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  %0 = llvm.load %arg0 : !llvm.ptr -> !llvm.array<1 x i8>
  llvm.store %0, %arg1 : !llvm.array<1 x i8>, !llvm.ptr
  omp.yield(%arg1 : !llvm.ptr)
} dealloc {
^bb0(%arg0: !llvm.ptr):
  llvm.call @foo_free(%arg0) : (!llvm.ptr) -> ()
  omp.yield
}

llvm.func @wsloop_private_(%arg0: !llvm.ptr {fir.bindc_name = "y"}) attributes {fir.internal_name = "_QPwsloop_private", frame_pointer = #llvm.framePointerKind<all>, target_cpu = "x86-64"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x f32 {bindc_name = "x"} : (i64) -> !llvm.ptr
  %3 = llvm.alloca %0 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
  %5 = llvm.alloca %0 x !llvm.array<1 x i8> {bindc_name = "c"} : (i64) -> !llvm.ptr
  %6 = llvm.mlir.constant(1 : i32) : i32
  %7 = llvm.mlir.constant(10 : i32) : i32
  %8 = llvm.mlir.constant(0 : i32) : i32
  omp.parallel {
    omp.single {
      omp.wsloop private(@_QFwsloop_privateEc_firstprivate_ref_c8 %5 -> %arg1, @_QFwsloop_privateEi_private_ref_i32 %3 -> %arg2 : !llvm.ptr, !llvm.ptr) private_barrier {
        omp.loop_nest (%arg4) : i32 = (%8) to (%7) inclusive step (%6) {
          omp.yield
        }
      }
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}


// Check for a case where  the barrier should be applied. Regression check for
// infinite loop.
omp.private {type = private} @_QFsubEi_private_i32 : i32
omp.private {type = firstprivate} @_QFsubEp_firstprivate_i32 : i32 copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  %0 = llvm.load %arg0 : !llvm.ptr -> i32
  llvm.store %0, %arg1 : i32, !llvm.ptr
  omp.yield(%arg1 : !llvm.ptr)
}

llvm.func @_QPsub() {
  %0 = llvm.mlir.constant(100 : i32) : i32
  %1 = llvm.mlir.constant(1 : i32) : i32
  %2 = llvm.mlir.constant(1 : i64) : i64
  %3 = llvm.alloca %2 x i32 {bindc_name = "p"} : (i64) -> !llvm.ptr
  %4 = llvm.alloca %2 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
  llvm.store %0, %3 : i32, !llvm.ptr
  omp.wsloop private(@_QFsubEp_firstprivate_i32 %3 -> %arg0, @_QFsubEi_private_i32 %4 -> %arg1 : !llvm.ptr, !llvm.ptr) private_barrier {
    omp.loop_nest (%arg2) : i32 = (%1) to (%1) inclusive step (%1) {
      llvm.store %arg2, %arg1 : i32, !llvm.ptr
      %5 = llvm.add %arg2, %1 : i32
      %6 = llvm.icmp "sgt" %5, %1 : i32
      llvm.cond_br %6, ^bb1, ^bb2
    ^bb1:  // pred: ^bb0
      llvm.store %5, %arg1 : i32, !llvm.ptr
      %7 = llvm.load %arg0 : !llvm.ptr -> i32
      llvm.store %7, %3 : i32, !llvm.ptr
      llvm.br ^bb2
    ^bb2:  // 2 preds: ^bb0, ^bb1
      omp.yield
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = private} @_QFwsloop_privateEi_private_ref_i32 : i32
  llvm.func @foo_free(!llvm.ptr)
  omp.private {type = firstprivate} @_QFwsloop_privateEc_firstprivate_ref_c8 : !llvm.array<1 x i8> copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> !llvm.array<1 x i8>
    llvm.store %0, %arg1 : !llvm.array<1 x i8>, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  } dealloc {
  ^bb0(%arg0: !llvm.ptr):
    llvm.call @foo_free(%arg0) : (!llvm.ptr) -> ()
    omp.yield
  }
  llvm.func @wsloop_private_(%arg0: !llvm.ptr {fir.bindc_name = "y"}) attributes {fir.internal_name = "_QPwsloop_private", frame_pointer = #llvm.framePointerKind<all>, target_cpu = "x86-64"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x f32 {bindc_name = "x"} : (i64) -> !llvm.ptr
    %2 = llvm.alloca %0 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    %3 = llvm.alloca %0 x !llvm.array<1 x i8> {bindc_name = "c"} : (i64) -> !llvm.ptr
    %4 = llvm.mlir.constant(1 : i32) : i32
    %5 = llvm.mlir.constant(10 : i32) : i32
    %6 = llvm.mlir.constant(0 : i32) : i32
    omp.parallel {
      omp.single {
        omp.wsloop private(@_QFwsloop_privateEc_firstprivate_ref_c8 %3 -> %arg1, @_QFwsloop_privateEi_private_ref_i32 %2 -> %arg2 : !llvm.ptr, !llvm.ptr) private_barrier {
          omp.loop_nest (%arg3) : i32 = (%6) to (%5) inclusive step (%4) {
            omp.yield
          }
        }
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
  omp.private {type = private} @_QFsubEi_private_i32 : i32
  omp.private {type = firstprivate} @_QFsubEp_firstprivate_i32 : i32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> i32
    llvm.store %0, %arg1 : i32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  }
  llvm.func @_QPsub() {
    %0 = llvm.mlir.constant(100 : i32) : i32
    %1 = llvm.mlir.constant(1 : i32) : i32
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x i32 {bindc_name = "p"} : (i64) -> !llvm.ptr
    %4 = llvm.alloca %2 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    llvm.store %0, %3 : i32, !llvm.ptr
    omp.wsloop private(@_QFsubEp_firstprivate_i32 %3 -> %arg0, @_QFsubEi_private_i32 %4 -> %arg1 : !llvm.ptr, !llvm.ptr) private_barrier {
      omp.loop_nest (%arg2) : i32 = (%1) to (%1) inclusive step (%1) {
        llvm.store %arg2, %arg1 : i32, !llvm.ptr
        %5 = llvm.add %arg2, %1 : i32
        %6 = llvm.icmp "sgt" %5, %1 : i32
        llvm.cond_br %6, ^bb1, ^bb2
      ^bb1:  // pred: ^bb0
        llvm.store %5, %arg1 : i32, !llvm.ptr
        %7 = llvm.load %arg0 : !llvm.ptr -> i32
        llvm.store %7, %3 : i32, !llvm.ptr
        llvm.br ^bb2
      ^bb2:  // 2 preds: ^bb0, ^bb1
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFwsloop_privateEi_private_ref_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "foo_free", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "_QFwsloop_privateEc_firstprivate_ref_c8", type = !llvm.array<1 x i8>}> ({
  }, {
  ^bb0(%arg10: !llvm.ptr, %arg11: !llvm.ptr):
    %16 = "llvm.load"(%arg10) <{ordering = 0 : i64}> : (!llvm.ptr) -> !llvm.array<1 x i8>
    "llvm.store"(%16, %arg11) <{ordering = 0 : i64}> : (!llvm.array<1 x i8>, !llvm.ptr) -> ()
    "omp.yield"(%arg11) : (!llvm.ptr) -> ()
  }, {
  ^bb0(%arg9: !llvm.ptr):
    "llvm.call"(%arg9) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo_free, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "omp.yield"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "y"}], frame_pointer = #llvm.framePointerKind<all>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "wsloop_private_", target_cpu = "x86-64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: !llvm.ptr):
    %9 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %10 = "llvm.alloca"(%9) <{elem_type = f32}> {bindc_name = "x"} : (i64) -> !llvm.ptr
    %11 = "llvm.alloca"(%9) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    %12 = "llvm.alloca"(%9) <{elem_type = !llvm.array<1 x i8>}> {bindc_name = "c"} : (i64) -> !llvm.ptr
    %13 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %14 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
    %15 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.single"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
        "omp.wsloop"(%12, %11) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 2, 0, 0>, private_needs_barrier, private_syms = [@_QFwsloop_privateEc_firstprivate_ref_c8, @_QFwsloop_privateEi_private_ref_i32]}> ({
        ^bb0(%arg6: !llvm.ptr, %arg7: !llvm.ptr):
          "omp.loop_nest"(%15, %14, %13) <{loop_inclusive}> ({
          ^bb0(%arg8: i32):
            "omp.yield"() : () -> ()
          }) : (i32, i32, i32) -> ()
        }) : (!llvm.ptr, !llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPwsloop_private"} : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFsubEi_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "_QFsubEp_firstprivate_i32", type = i32}> ({
  }, {
  ^bb0(%arg3: !llvm.ptr, %arg4: !llvm.ptr):
    %8 = "llvm.load"(%arg3) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%8, %arg4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.yield"(%arg4) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QPsub", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 100 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %3 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "p"} : (i64) -> !llvm.ptr
    %4 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    "llvm.store"(%0, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.wsloop"(%3, %4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 2, 0, 0>, private_needs_barrier, private_syms = [@_QFsubEp_firstprivate_i32, @_QFsubEi_private_i32]}> ({
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
      "omp.loop_nest"(%1, %1, %1) <{loop_inclusive}> ({
      ^bb0(%arg2: i32):
        "llvm.store"(%arg2, %arg1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
        %5 = "llvm.add"(%arg2, %1) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        %6 = "llvm.icmp"(%5, %1) <{predicate = 4 : i64}> : (i32, i32) -> i1
        "llvm.cond_br"(%6)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb1:  // pred: ^bb0
        "llvm.store"(%5, %arg1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
        %7 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
        "llvm.store"(%7, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
        "llvm.br"()[^bb2] : () -> ()
      ^bb2:  // 2 preds: ^bb0, ^bb1
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_6 {
            input: r#"module attributes {dlti.dl_spec = #dlti.dl_spec<!llvm.ptr = dense<64> : vector<4xi64>, !llvm.ptr<1> = dense<64> : vector<4xi64>, !llvm.ptr<2> = dense<32> : vector<4xi64>, !llvm.ptr<3> = dense<32> : vector<4xi64>, !llvm.ptr<4> = dense<64> : vector<4xi64>, !llvm.ptr<5> = dense<32> : vector<4xi64>, !llvm.ptr<6> = dense<32> : vector<4xi64>, !llvm.ptr<7> = dense<[160, 256, 256, 32]> : vector<4xi64>, !llvm.ptr<8> = dense<[128, 128, 128, 48]> : vector<4xi64>, !llvm.ptr<9> = dense<[192, 256, 256, 32]> : vector<4xi64>, i64 = dense<64> : vector<2xi64>, i1 = dense<8> : vector<2xi64>, i8 = dense<8> : vector<2xi64>, i16 = dense<16> : vector<2xi64>, i32 = dense<32> : vector<2xi64>, f16 = dense<16> : vector<2xi64>, f64 = dense<64> : vector<2xi64>, f128 = dense<128> : vector<2xi64>, "dlti.endianness" = "little", "dlti.legal_int_widths" = array<i32: 32, 64>, "dlti.stack_alignment" = 32 : i64, "dlti.alloca_memory_space" = 5 : ui64, "dlti.global_memory_space" = 1 : ui64>, fir.atomic_fine_grained_memory, fir.defaultkind = "a1c4d8i4l4r4", fir.kindmap = "", fir.target_cpu = "generic-hsa", llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-p9:192:256:256:32-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9", llvm.target_triple = "amdgcn-amd-amdhsa", omp.flags = #omp.flags<openmp_device_version = 31>, omp.is_gpu = true, omp.is_target_device = true, omp.requires = #omp<clause_requires none>, omp.target_triples = [], omp.version = #omp.version<version = 31>} {
  llvm.func @_QQmain() attributes {fir.bindc_name = "TEST", omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (to)>, target_cpu = "generic-hsa"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "threads"} : (i64) -> !llvm.ptr<5>
    %2 = llvm.addrspacecast %1 : !llvm.ptr<5> to !llvm.ptr
    %3 = llvm.mlir.constant(1 : i64) : i64
    %4 = llvm.alloca %3 x i32 {bindc_name = "capture"} : (i64) -> !llvm.ptr<5>
    %5 = llvm.addrspacecast %4 : !llvm.ptr<5> to !llvm.ptr
    %6 = llvm.mlir.constant(1 : i64) : i64
    %7 = llvm.alloca %6 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr<5>
    %8 = llvm.addrspacecast %7 : !llvm.ptr<5> to !llvm.ptr
    %9 = llvm.mlir.constant(0 : i32) : i32
    %10 = llvm.mlir.constant(128 : i32) : i32
    %11 = llvm.mlir.constant(1 : i64) : i64
    %12 = llvm.mlir.constant(1 : i64) : i64
    %13 = llvm.mlir.constant(1 : i64) : i64
    llvm.store %10, %2 : i32, !llvm.ptr
    llvm.store %9, %8 : i32, !llvm.ptr
    %14 = omp.map.info var_ptr(%2 : !llvm.ptr, i32) map_clauses(implicit, exit_release_or_enter_alloc) capture(ByCopy) -> !llvm.ptr {name = "threads"}
    %15 = omp.map.info var_ptr(%5 : !llvm.ptr, i32) map_clauses(implicit, exit_release_or_enter_alloc) capture(ByCopy) -> !llvm.ptr {name = "capture"}
    %16 = omp.map.info var_ptr(%8 : !llvm.ptr, i32) map_clauses(implicit, exit_release_or_enter_alloc) capture(ByCopy) -> !llvm.ptr {name = "a"}
    omp.target kernel_type(generic) map_entries(%14 -> %arg0, %15 -> %arg1, %16 -> %arg2 : !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      %17 = llvm.mlir.constant(1 : i32) : i32
      %18 = llvm.load %arg0 : !llvm.ptr -> i32
      omp.parallel num_threads(%18 : i32) {
        omp.atomic.capture {
          omp.atomic.read %arg1 = %arg2 : !llvm.ptr, !llvm.ptr, i32
          omp.atomic.update %arg2 : !llvm.ptr {
          ^bb0(%arg3: i32):
            %19 = llvm.add %arg3, %17 : i32
            omp.yield(%19 : i32)
          } {atomic_control = #omp.atomic_control<fine_grained_memory = true>}
        }
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {dlti.dl_spec = #dlti.dl_spec<!llvm.ptr = dense<64> : vector<4xi64>, !llvm.ptr<1> = dense<64> : vector<4xi64>, !llvm.ptr<2> = dense<32> : vector<4xi64>, !llvm.ptr<3> = dense<32> : vector<4xi64>, !llvm.ptr<4> = dense<64> : vector<4xi64>, !llvm.ptr<5> = dense<32> : vector<4xi64>, !llvm.ptr<6> = dense<32> : vector<4xi64>, !llvm.ptr<7> = dense<[160, 256, 256, 32]> : vector<4xi64>, !llvm.ptr<8> = dense<[128, 128, 128, 48]> : vector<4xi64>, !llvm.ptr<9> = dense<[192, 256, 256, 32]> : vector<4xi64>, i64 = dense<64> : vector<2xi64>, i1 = dense<8> : vector<2xi64>, i8 = dense<8> : vector<2xi64>, i16 = dense<16> : vector<2xi64>, i32 = dense<32> : vector<2xi64>, f16 = dense<16> : vector<2xi64>, f64 = dense<64> : vector<2xi64>, f128 = dense<128> : vector<2xi64>, "dlti.endianness" = "little", "dlti.legal_int_widths" = array<i32: 32, 64>, "dlti.stack_alignment" = 32 : i64, "dlti.alloca_memory_space" = 5 : ui64, "dlti.global_memory_space" = 1 : ui64>, fir.atomic_fine_grained_memory, fir.defaultkind = "a1c4d8i4l4r4", fir.kindmap = "", fir.target_cpu = "generic-hsa", llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-p9:192:256:256:32-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9", llvm.target_triple = "amdgcn-amd-amdhsa", omp.flags = #omp.flags<openmp_device_version = 31>, omp.is_gpu = true, omp.is_target_device = true, omp.requires = #omp<clause_requires none>, omp.target_triples = [], omp.version = #omp.version<version = 31>} {
  llvm.func @_QQmain() attributes {fir.bindc_name = "TEST", omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (to)>, target_cpu = "generic-hsa"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "threads"} : (i64) -> !llvm.ptr<5>
    %2 = llvm.addrspacecast %1 : !llvm.ptr<5> to !llvm.ptr
    %3 = llvm.mlir.constant(1 : i64) : i64
    %4 = llvm.alloca %3 x i32 {bindc_name = "capture"} : (i64) -> !llvm.ptr<5>
    %5 = llvm.addrspacecast %4 : !llvm.ptr<5> to !llvm.ptr
    %6 = llvm.mlir.constant(1 : i64) : i64
    %7 = llvm.alloca %6 x i32 {bindc_name = "a"} : (i64) -> !llvm.ptr<5>
    %8 = llvm.addrspacecast %7 : !llvm.ptr<5> to !llvm.ptr
    %9 = llvm.mlir.constant(0 : i32) : i32
    %10 = llvm.mlir.constant(128 : i32) : i32
    %11 = llvm.mlir.constant(1 : i64) : i64
    %12 = llvm.mlir.constant(1 : i64) : i64
    %13 = llvm.mlir.constant(1 : i64) : i64
    llvm.store %10, %2 : i32, !llvm.ptr
    llvm.store %9, %8 : i32, !llvm.ptr
    %14 = omp.map.info var_ptr(%2 : !llvm.ptr, i32) map_clauses(implicit) capture(ByCopy) -> !llvm.ptr {name = "threads"}
    %15 = omp.map.info var_ptr(%5 : !llvm.ptr, i32) map_clauses(implicit) capture(ByCopy) -> !llvm.ptr {name = "capture"}
    %16 = omp.map.info var_ptr(%8 : !llvm.ptr, i32) map_clauses(implicit) capture(ByCopy) -> !llvm.ptr {name = "a"}
    omp.target kernel_type(generic) map_entries(%14 -> %arg0, %15 -> %arg1, %16 -> %arg2 : !llvm.ptr, !llvm.ptr, !llvm.ptr) {
      %17 = llvm.mlir.constant(1 : i32) : i32
      %18 = llvm.load %arg0 : !llvm.ptr -> i32
      omp.parallel num_threads(%18 : i32) {
        omp.atomic.capture {
          omp.atomic.read %arg1 = %arg2 : !llvm.ptr, !llvm.ptr, i32
          omp.atomic.update %arg2 : !llvm.ptr {
          ^bb0(%arg3: i32):
            %19 = llvm.add %arg3, %17 : i32
            omp.yield(%19 : i32)
          } {atomic_control = #omp.atomic_control<fine_grained_memory = true>}
        }
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", target_cpu = "generic-hsa", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "threads"} : (i64) -> !llvm.ptr<5>
    %2 = "llvm.addrspacecast"(%1) : (!llvm.ptr<5>) -> !llvm.ptr
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> {bindc_name = "capture"} : (i64) -> !llvm.ptr<5>
    %5 = "llvm.addrspacecast"(%4) : (!llvm.ptr<5>) -> !llvm.ptr
    %6 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %7 = "llvm.alloca"(%6) <{elem_type = i32}> {bindc_name = "a"} : (i64) -> !llvm.ptr<5>
    %8 = "llvm.addrspacecast"(%7) : (!llvm.ptr<5>) -> !llvm.ptr
    %9 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %10 = "llvm.mlir.constant"() <{value = 128 : i32}> : () -> i32
    %11 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %12 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %13 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    "llvm.store"(%10, %2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.store"(%9, %8) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %14 = "omp.map.info"(%2) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags implicit>, name = "threads", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %15 = "omp.map.info"(%5) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags implicit>, name = "capture", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %16 = "omp.map.info"(%8) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags implicit>, name = "a", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%14, %15, %16) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0>}> ({
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr):
      %17 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
      %18 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      "omp.parallel"(%18) <{operandSegmentSizes = array<i32: 0, 0, 0, 1, 0, 0>}> ({
        "omp.atomic.capture"() ({
          "omp.atomic.read"(%arg2, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
          "omp.atomic.update"(%arg2) <{atomic_control = #omp.atomic_control<fine_grained_memory = true>}> ({
          ^bb0(%arg3: i32):
            %19 = "llvm.add"(%arg3, %17) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
            "omp.yield"(%19) : (i32) -> ()
          }) : (!llvm.ptr) -> ()
          "omp.terminator"() : () -> ()
        }) : () -> ()
        "omp.terminator"() : () -> ()
      }) : (i32) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.bindc_name = "TEST", omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (to)>} : () -> ()
}) {dlti.dl_spec = #dlti.dl_spec<!llvm.ptr = dense<64> : vector<4xi64>, !llvm.ptr<1> = dense<64> : vector<4xi64>, !llvm.ptr<2> = dense<32> : vector<4xi64>, !llvm.ptr<3> = dense<32> : vector<4xi64>, !llvm.ptr<4> = dense<64> : vector<4xi64>, !llvm.ptr<5> = dense<32> : vector<4xi64>, !llvm.ptr<6> = dense<32> : vector<4xi64>, !llvm.ptr<7> = dense<[160, 256, 256, 32]> : vector<4xi64>, !llvm.ptr<8> = dense<[128, 128, 128, 48]> : vector<4xi64>, !llvm.ptr<9> = dense<[192, 256, 256, 32]> : vector<4xi64>, i64 = dense<64> : vector<2xi64>, i1 = dense<8> : vector<2xi64>, i8 = dense<8> : vector<2xi64>, i16 = dense<16> : vector<2xi64>, i32 = dense<32> : vector<2xi64>, f16 = dense<16> : vector<2xi64>, f64 = dense<64> : vector<2xi64>, f128 = dense<128> : vector<2xi64>, "dlti.endianness" = "little", "dlti.legal_int_widths" = array<i32: 32, 64>, "dlti.stack_alignment" = 32 : i64, "dlti.alloca_memory_space" = 5 : ui64, "dlti.global_memory_space" = 1 : ui64>, fir.atomic_fine_grained_memory, fir.defaultkind = "a1c4d8i4l4r4", fir.kindmap = "", fir.target_cpu = "generic-hsa", llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-p9:192:256:256:32-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9", llvm.target_triple = "amdgcn-amd-amdhsa", omp.flags = #omp.flags<openmp_device_version = 31>, omp.is_gpu = true, omp.is_target_device = true, omp.requires = #omp<clause_requires none>, omp.target_triples = [], omp.version = #omp.version<version = 31>} : () -> ()

"#,
        }
        accept omp_dialect_cover_7 {
            input: r#"func.func @branch_loop() {
  %start = arith.constant 0 : index
  %end = arith.constant 0 : index
  omp.parallel {
    cf.br ^bb1(%start, %end : index, index)
  ^bb1(%0: index, %1: index):
    %2 = arith.cmpi slt, %0, %1 : index
    cf.cond_br %2, ^bb2(%end, %end : index, index), ^bb3
  ^bb2(%3: index, %4: index):
    cf.br ^bb1(%3, %4 : index, index)
  ^bb3:
    omp.flush
    omp.barrier
    omp.taskwait
    omp.taskyield
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @branch_loop() {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    omp.parallel {
      cf.br ^bb1(%c0, %c0_0 : index, index)
    ^bb1(%0: index, %1: index):  // 2 preds: ^bb0, ^bb2
      %2 = arith.cmpi slt, %0, %1 : index
      cf.cond_br %2, ^bb2(%c0_0, %c0_0 : index, index), ^bb3
    ^bb2(%3: index, %4: index):  // pred: ^bb1
      cf.br ^bb1(%3, %4 : index, index)
    ^bb3:  // pred: ^bb1
      omp.flush
      omp.barrier
      omp.taskwait
      omp.taskyield
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "branch_loop"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "cf.br"(%0, %1)[^bb1] : (index, index) -> ()
    ^bb1(%2: index, %3: index):  // 2 preds: ^bb0, ^bb2
      %4 = "arith.cmpi"(%2, %3) <{predicate = 2 : i64}> : (index, index) -> i1
      "cf.cond_br"(%4, %1, %1)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, index, index) -> ()
    ^bb2(%5: index, %6: index):  // pred: ^bb1
      "cf.br"(%5, %6)[^bb1] : (index, index) -> ()
    ^bb3:  // pred: ^bb1
      "omp.flush"() : () -> ()
      "omp.barrier"() : () -> ()
      "omp.taskwait"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.taskyield"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_8 {
            input: r#"llvm.func @omp_ordered(%arg0 : i32, %arg1 : i32, %arg2 : i32, %arg3 : i64,
    %arg4: i64, %arg5: i64, %arg6: i64) -> () {

  omp.ordered.region {
    omp.terminator
  }

  omp.wsloop ordered(0) {
    omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
      omp.ordered.region  {
        omp.terminator
      }
      omp.yield
    }
  }

  omp.wsloop ordered(1) {
    omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
      omp.ordered depend_type(dependsink) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}

      omp.ordered depend_type(dependsource) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}

      omp.yield
    }
  }

  omp.wsloop ordered(2) {
    omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
      omp.ordered depend_type(dependsink) depend_vec(%arg3, %arg4, %arg5, %arg6 : i64, i64, i64, i64) {doacross_num_loops = 2 : i64}

      omp.ordered depend_type(dependsource) depend_vec(%arg3, %arg4 : i64, i64) {doacross_num_loops = 2 : i64}

      omp.yield
    }
  }

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_ordered(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i64, %arg4: i64, %arg5: i64, %arg6: i64) {
    omp.ordered.region {
      omp.terminator
    }
    omp.wsloop ordered(0) {
      omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.ordered.region {
          omp.terminator
        }
        omp.yield
      }
    }
    omp.wsloop ordered(1) {
      omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.ordered depend_type(dependsink) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}
        omp.ordered depend_type(dependsource) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    omp.wsloop ordered(2) {
      omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.ordered depend_type(dependsink) depend_vec(%arg3, %arg4, %arg5, %arg6 : i64, i64, i64, i64) {doacross_num_loops = 2 : i64}
        omp.ordered depend_type(dependsource) depend_vec(%arg3, %arg4 : i64, i64) {doacross_num_loops = 2 : i64}
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i64, i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "omp_ordered", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i64, %arg4: i64, %arg5: i64, %arg6: i64):
    "omp.ordered.region"() ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 0 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg9: i32):
        "omp.ordered.region"() ({
          "omp.terminator"() : () -> ()
        }) : () -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg8: i32):
        "omp.ordered"(%arg3) <{doacross_depend_type = #omp<clause_depend(dependsink)>, doacross_num_loops = 1 : i64}> : (i64) -> ()
        "omp.ordered"(%arg3) <{doacross_depend_type = #omp<clause_depend(dependsource)>, doacross_num_loops = 1 : i64}> : (i64) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 2 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg7: i32):
        "omp.ordered"(%arg3, %arg4, %arg5, %arg6) <{doacross_depend_type = #omp<clause_depend(dependsink)>, doacross_num_loops = 2 : i64}> : (i64, i64, i64, i64) -> ()
        "omp.ordered"(%arg3, %arg4) <{doacross_depend_type = #omp<clause_depend(dependsource)>, doacross_num_loops = 2 : i64}> : (i64, i64) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_9 {
            input: r#"omp.private {type = private} @_QFEx_private_i32 : i32
llvm.func @nested_task_with_deps() {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x i32 {bindc_name = "x"} : (i64) -> !llvm.ptr
  %2 = llvm.mlir.constant(1 : i64) : i64
  omp.parallel private(@_QFEx_private_i32 %1 -> %arg0 : !llvm.ptr) {
    omp.task depend(taskdependout -> %arg0 : !llvm.ptr) {
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}







llvm.func @task_affinity_plain(%arr: !llvm.ptr {llvm.nocapture}) {
  %len = llvm.mlir.constant(4 : i64) : i64

  omp.parallel {
    omp.single {
      %ae = omp.affinity_entry %arr, %len
        : (!llvm.ptr, i64) -> !omp.affinity_entry_ty<!llvm.ptr, i64>

      omp.task affinity(%ae : !omp.affinity_entry_ty<!llvm.ptr, i64>) {
        omp.terminator
      }
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}

// addr
// len
// flags is always 0
"#,
            custom: r#"module {
  omp.private {type = private} @_QFEx_private_i32 : i32
  llvm.func @nested_task_with_deps() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "x"} : (i64) -> !llvm.ptr
    %2 = llvm.mlir.constant(1 : i64) : i64
    omp.parallel private(@_QFEx_private_i32 %1 -> %arg0 : !llvm.ptr) {
      omp.task depend(taskdependout -> %arg0 : !llvm.ptr) {
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
  llvm.func @task_affinity_plain(%arg0: !llvm.ptr {llvm.nocapture}) {
    %0 = llvm.mlir.constant(4 : i64) : i64
    omp.parallel {
      omp.single {
        %1 = omp.affinity_entry %arg0, %0 : (!llvm.ptr, i64) -> !omp.affinity_entry_ty<!llvm.ptr, i64>
        omp.task affinity(%1 : !omp.affinity_entry_ty<!llvm.ptr, i64>) {
          omp.terminator
        }
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFEx_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nested_task_with_deps", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %3 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "x"} : (i64) -> !llvm.ptr
    %4 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    "omp.parallel"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>, private_syms = [@_QFEx_private_i32]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.task"(%arg1) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependout)>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0>}> ({
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{llvm.nocapture}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "task_affinity_plain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 4 : i64}> : () -> i64
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.single"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
        %1 = "omp.affinity_entry"(%arg0, %0) : (!llvm.ptr, i64) -> !omp.affinity_entry_ty<!llvm.ptr, i64>
        "omp.task"(%1) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
          "omp.terminator"() : () -> ()
        }) : (!omp.affinity_entry_ty<!llvm.ptr, i64>) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_10 {
            input: r#"func.func @omp_target_exit_data_map_iterated(%lb : index, %ub : index, %step : index,
                                              %addr : !llvm.ptr) -> () {
  %it = omp.iterator(%iv: index) = (%lb to %ub step %step) {
    %m = omp.map.info var_ptr(%addr : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.yield(%m : !llvm.ptr)
  } -> !omp.iterated<!llvm.ptr>

  omp.target_exit_data map_iterated(%it : !omp.iterated<!llvm.ptr>) {}
  return
}
"#,
            custom: r#"module {
  func.func @omp_target_exit_data_map_iterated(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    %0 = omp.iterator(%arg4: index) = (%arg0 to %arg1 step %arg2) {
      %1 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr {name = ""}
      omp.yield(%1 : !llvm.ptr)
    } -> !omp.iterated<!llvm.ptr>
    omp.target_exit_data map_iterated(%0 : !omp.iterated<!llvm.ptr>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, !llvm.ptr) -> (), sym_name = "omp_target_exit_data_map_iterated"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr):
    %0 = "omp.iterator"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1>}> ({
    ^bb0(%arg4: index):
      %1 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.yield"(%1) : (!llvm.ptr) -> ()
    }) : (index, index, index) -> !omp.iterated<!llvm.ptr>
    "omp.target_exit_data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1>}> : (!omp.iterated<!llvm.ptr>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_11 {
            input: r#"llvm.func @atomic_hint(%v : !llvm.ptr, %x : !llvm.ptr, %expr : i32) {
  omp.atomic.capture hint(uncontended) {
    omp.atomic.read %x = %v : !llvm.ptr, !llvm.ptr, i32
    omp.atomic.write %v = %expr : !llvm.ptr, i32
  }

  omp.atomic.read %x = %v hint(contended) : !llvm.ptr, !llvm.ptr, i32

  omp.atomic.write %v = %expr hint(nonspeculative) : !llvm.ptr, i32

  omp.atomic.update hint(speculative) %x : !llvm.ptr {
  ^bb0(%arg0: i32):
    %result = llvm.add %arg0, %expr : i32
    omp.yield(%result : i32)
  }

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @atomic_hint(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i32) {
    omp.atomic.capture hint(uncontended) {
      omp.atomic.read %arg1 = %arg0 : !llvm.ptr, !llvm.ptr, i32
      omp.atomic.write %arg0 = %arg2 : !llvm.ptr, i32
    }
    omp.atomic.read %arg1 = %arg0 hint(contended) : !llvm.ptr, !llvm.ptr, i32
    omp.atomic.write %arg0 = %arg2 hint(nonspeculative) : !llvm.ptr, i32
    omp.atomic.update hint(speculative) %arg1 : !llvm.ptr {
    ^bb0(%arg3: i32):
      %0 = llvm.add %arg3, %arg2 : i32
      omp.yield(%0 : i32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "atomic_hint", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i32):
    "omp.atomic.capture"() <{hint = 1 : i64}> ({
      "omp.atomic.read"(%arg0, %arg1) <{element_type = i32}> : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.atomic.write"(%arg0, %arg2) : (!llvm.ptr, i32) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.atomic.read"(%arg0, %arg1) <{element_type = i32, hint = 2 : i64}> : (!llvm.ptr, !llvm.ptr) -> ()
    "omp.atomic.write"(%arg0, %arg2) <{hint = 4 : i64}> : (!llvm.ptr, i32) -> ()
    "omp.atomic.update"(%arg1) <{hint = 8 : i64}> ({
    ^bb0(%arg3: i32):
      %0 = "llvm.add"(%arg3, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.yield"(%0) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_12 {
            input: r#"// Scope with firstprivate: per-thread alloca created, original value copied in
// before the body, barrier emitted after.

omp.private {type = firstprivate} @x_firstprivate_i32 : i32 copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  %0 = llvm.load %arg0 : !llvm.ptr -> i32
  llvm.store %0, %arg1 : i32, !llvm.ptr
  omp.yield(%arg1 : !llvm.ptr)
}

llvm.func @scope_firstprivate(%x_ptr: !llvm.ptr) {
  %c1 = llvm.mlir.constant(1 : i32) : i32
  omp.parallel {
    omp.scope private(@x_firstprivate_i32 %x_ptr -> %arg0 : !llvm.ptr) {
      %v = llvm.load %arg0 : !llvm.ptr -> i32
      %r = llvm.add %v, %c1 : i32
      llvm.store %r, %arg0 : i32, !llvm.ptr
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = firstprivate} @x_firstprivate_i32 : i32 copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = llvm.load %arg0 : !llvm.ptr -> i32
    llvm.store %0, %arg1 : i32, !llvm.ptr
    omp.yield(%arg1 : !llvm.ptr)
  }
  llvm.func @scope_firstprivate(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    omp.parallel {
      omp.scope private(@x_firstprivate_i32 %arg0 -> %arg1 : !llvm.ptr) {
        %1 = llvm.load %arg1 : !llvm.ptr -> i32
        %2 = llvm.add %1, %0 : i32
        llvm.store %2, %arg1 : i32, !llvm.ptr
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "x_firstprivate_i32", type = i32}> ({
  }, {
  ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
    %3 = "llvm.load"(%arg2) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%3, %arg3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.yield"(%arg3) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "scope_firstprivate", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.scope"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1, 0>, private_syms = [@x_firstprivate_i32]}> ({
      ^bb0(%arg1: !llvm.ptr):
        %1 = "llvm.load"(%arg1) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
        %2 = "llvm.add"(%1, %0) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        "llvm.store"(%2, %arg1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_13 {
            input: r#"func.func @omp_canonloop_raw(%tc : i32) -> () {
  "omp.canonical_loop" (%tc) ({
    ^bb0(%iv: i32):
      %newval = llvm.add %iv, %iv : i32
      omp.terminator
  }) : (i32) -> ()
  return
}


func.func @omp_canonloop_sequential_raw(%tc : i32) -> () {
  %canonloop_s0 = "omp.new_cli" () : () -> (!omp.cli)
  "omp.canonical_loop" (%tc, %canonloop_s0) ({
    ^bb_first(%iv_first: i32):
      %newval = llvm.add %iv_first, %iv_first : i32
    omp.terminator
  }) : (i32, !omp.cli) -> ()

  %canonloop_s1 = "omp.new_cli" () : () -> (!omp.cli)
  "omp.canonical_loop" (%tc, %canonloop_s1) ({
    ^bb_second(%iv_second: i32):
    omp.terminator
  }) : (i32, !omp.cli) -> ()

  return
}


func.func @omp_nested_canonloop_raw(%tc_outer : i32, %tc_inner : i32) -> () {
  %outer = "omp.new_cli" () : () -> (!omp.cli)
  %inner = "omp.new_cli" () : () -> (!omp.cli)
  "omp.canonical_loop" (%tc_outer, %outer) ({
    ^bb_outer(%iv_outer: i32):
      "omp.canonical_loop" (%tc_inner, %inner) ({
        ^bb_inner(%iv_inner: i32):
          %newval = llvm.add %iv_outer, %iv_inner: i32
          omp.terminator
      }) : (i32, !omp.cli) -> ()
      omp.terminator
  }) : (i32, !omp.cli) -> ()
  return
}


func.func @omp_canonloop_pretty(%tc : i32) -> () {
  omp.canonical_loop %iv : i32 in range(%tc) {
    %newval = llvm.add %iv, %iv: i32
    omp.terminator
  }
  return
}


func.func @omp_canonloop_constant_pretty() -> () {
  %tc = llvm.mlir.constant(4 : i32) : i32
  omp.canonical_loop %iv : i32 in range(%tc) {
    %newval = llvm.add %iv, %iv: i32
    omp.terminator
  }
  return
}


func.func @omp_canonloop_sequential_pretty(%tc : i32) -> () {
  %canonloop_s0 = omp.new_cli
  omp.canonical_loop(%canonloop_s0) %iv_s0 : i32 in range(%tc) {
    omp.terminator
  }

  %canonloop_s1 = omp.new_cli
  omp.canonical_loop(%canonloop_s1) %iv_s1 : i32 in range(%tc) {
    omp.terminator
  }

  %canonloop_s2 = omp.new_cli
  omp.canonical_loop(%canonloop_s2) %iv_s2 : i32 in range(%tc) {
    omp.terminator
  }

  return
}


func.func @omp_canonloop_2d_nested_pretty(%tc : i32) -> () {
  %canonloop = omp.new_cli
  %canonloop_d1 = omp.new_cli
  omp.canonical_loop(%canonloop) %iv : i32 in range(%tc) {
    omp.canonical_loop(%canonloop_d1) %iv_d1 : i32 in range(%tc) {
      omp.terminator
    }
    omp.terminator
  }
  return
}


func.func @omp_canonloop_3d_nested_pretty(%tc : i32) -> () {
  %canonloop = omp.new_cli
  %canonloop_d1 = omp.new_cli
  %canonloop_d2 = omp.new_cli
  omp.canonical_loop(%canonloop) %iv : i32 in range(%tc) {
    omp.canonical_loop(%canonloop_d1) %iv_1d : i32 in range(%tc) {
      omp.canonical_loop(%canonloop_d2) %iv_d2 : i32 in range(%tc) {
        omp.terminator
      }
      omp.terminator
    }
    omp.terminator
  }

  return
}


func.func @omp_canonloop_sequential_nested_pretty(%tc : i32) -> () {
  %canonloop_s0 = omp.new_cli
  %canonloop_s0_d1 = omp.new_cli
  omp.canonical_loop(%canonloop_s0) %iv_s0 : i32 in range(%tc) {
    omp.canonical_loop(%canonloop_s0_d1) %iv_s0_d1 : i32 in range(%tc) {
      omp.terminator
    }
    omp.terminator
  }

  %canonloop_s1 = omp.new_cli
  %canonloop_s1_d1 = omp.new_cli
  omp.canonical_loop(%canonloop_s1) %iv_s1 : i32 in range(%tc) {
    omp.canonical_loop(%canonloop_s1_d1) %iv_s1d1 : i32 in range(%tc) {
      omp.terminator
    }
    omp.terminator
  }

  return
}


func.func @omp_newcli_unused() -> () {
  %cli = omp.new_cli
  return
}


func.func @omp_canonloop_multiregion_isolatedfromabove() -> () {
  omp.private {type = firstprivate} @x.privatizer : !llvm.ptr init {
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
      %c42_i32 = arith.constant 42: i32
      omp.canonical_loop %iv1 : i32 in range(%c42_i32) {
        omp.terminator
      }
      omp.yield(%arg0 : !llvm.ptr)
  } copy {
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
      %c42_i32 = arith.constant 42: i32
      omp.canonical_loop %iv : i32 in range(%c42_i32) {
        omp.canonical_loop %iv_d1 : i32 in range(%c42_i32) {
          omp.terminator
        }
        omp.terminator
      }
      omp.yield(%arg0 : !llvm.ptr)
  } dealloc {
    ^bb0(%arg0: !llvm.ptr):
      %c42_i32 = arith.constant 42: i32
      omp.canonical_loop %iv_s0 : i32 in range(%c42_i32) {
        omp.terminator
      }
      omp.canonical_loop %iv_s1 : i32 in range(%c42_i32) {
        omp.terminator
      }
      omp.yield
  }

  return
}


func.func @omp_canonloop_multiregion(%c : i1) -> () {
  %c42_i32 = arith.constant 42: i32
  %canonloop1 = omp.new_cli
  %canonloop2 = omp.new_cli
  %canonloop3 = omp.new_cli
  scf.if %c {
    omp.canonical_loop(%canonloop1) %iv1 : i32 in range(%c42_i32) {
      omp.terminator
    }
  } else {
    omp.canonical_loop(%canonloop2)  %iv2 : i32 in range(%c42_i32) {
      omp.terminator
    }
    omp.canonical_loop(%canonloop3)  %iv3 : i32 in range(%c42_i32) {
      omp.terminator
    }
  }

  return
}
"#,
            custom: r#"module {
  func.func @omp_canonloop_raw(%arg0: i32) {
    omp.canonical_loop %iv : i32 in range(%arg0) {
      %0 = llvm.add %iv, %iv : i32
      omp.terminator
    }
    return
  }
  func.func @omp_canonloop_sequential_raw(%arg0: i32) {
    %canonloop_s0 = omp.new_cli
    omp.canonical_loop(%canonloop_s0) %iv_s0 : i32 in range(%arg0) {
      %0 = llvm.add %iv_s0, %iv_s0 : i32
      omp.terminator
    }
    %canonloop_s1 = omp.new_cli
    omp.canonical_loop(%canonloop_s1) %iv_s1 : i32 in range(%arg0) {
      omp.terminator
    }
    return
  }
  func.func @omp_nested_canonloop_raw(%arg0: i32, %arg1: i32) {
    %canonloop = omp.new_cli
    %canonloop_d1 = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg0) {
      omp.canonical_loop(%canonloop_d1) %iv_d1 : i32 in range(%arg1) {
        %0 = llvm.add %iv, %iv_d1 : i32
        omp.terminator
      }
      omp.terminator
    }
    return
  }
  func.func @omp_canonloop_pretty(%arg0: i32) {
    omp.canonical_loop %iv : i32 in range(%arg0) {
      %0 = llvm.add %iv, %iv : i32
      omp.terminator
    }
    return
  }
  func.func @omp_canonloop_constant_pretty() {
    %0 = llvm.mlir.constant(4 : i32) : i32
    omp.canonical_loop %iv : i32 in range(%0) {
      %1 = llvm.add %iv, %iv : i32
      omp.terminator
    }
    return
  }
  func.func @omp_canonloop_sequential_pretty(%arg0: i32) {
    %canonloop_s0 = omp.new_cli
    omp.canonical_loop(%canonloop_s0) %iv_s0 : i32 in range(%arg0) {
      omp.terminator
    }
    %canonloop_s1 = omp.new_cli
    omp.canonical_loop(%canonloop_s1) %iv_s1 : i32 in range(%arg0) {
      omp.terminator
    }
    %canonloop_s2 = omp.new_cli
    omp.canonical_loop(%canonloop_s2) %iv_s2 : i32 in range(%arg0) {
      omp.terminator
    }
    return
  }
  func.func @omp_canonloop_2d_nested_pretty(%arg0: i32) {
    %canonloop = omp.new_cli
    %canonloop_d1 = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg0) {
      omp.canonical_loop(%canonloop_d1) %iv_d1 : i32 in range(%arg0) {
        omp.terminator
      }
      omp.terminator
    }
    return
  }
  func.func @omp_canonloop_3d_nested_pretty(%arg0: i32) {
    %canonloop = omp.new_cli
    %canonloop_d1 = omp.new_cli
    %canonloop_d2 = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg0) {
      omp.canonical_loop(%canonloop_d1) %iv_d1 : i32 in range(%arg0) {
        omp.canonical_loop(%canonloop_d2) %iv_d2 : i32 in range(%arg0) {
          omp.terminator
        }
        omp.terminator
      }
      omp.terminator
    }
    return
  }
  func.func @omp_canonloop_sequential_nested_pretty(%arg0: i32) {
    %canonloop_s0 = omp.new_cli
    %canonloop_s0_d1 = omp.new_cli
    omp.canonical_loop(%canonloop_s0) %iv_s0 : i32 in range(%arg0) {
      omp.canonical_loop(%canonloop_s0_d1) %iv_s0_d1 : i32 in range(%arg0) {
        omp.terminator
      }
      omp.terminator
    }
    %canonloop_s1 = omp.new_cli
    %canonloop_s1_d1 = omp.new_cli
    omp.canonical_loop(%canonloop_s1) %iv_s1 : i32 in range(%arg0) {
      omp.canonical_loop(%canonloop_s1_d1) %iv_s1_d1 : i32 in range(%arg0) {
        omp.terminator
      }
      omp.terminator
    }
    return
  }
  func.func @omp_newcli_unused() {
    %cli = omp.new_cli
    return
  }
  func.func @omp_canonloop_multiregion_isolatedfromabove() {
    omp.private {type = firstprivate} @x.privatizer : !llvm.ptr init {
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
      %c42_i32 = arith.constant 42 : i32
      omp.canonical_loop %iv : i32 in range(%c42_i32) {
        omp.terminator
      }
      omp.yield(%arg0 : !llvm.ptr)
    } copy {
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
      %c42_i32 = arith.constant 42 : i32
      omp.canonical_loop %iv : i32 in range(%c42_i32) {
        omp.canonical_loop %iv_d1 : i32 in range(%c42_i32) {
          omp.terminator
        }
        omp.terminator
      }
      omp.yield(%arg0 : !llvm.ptr)
    } dealloc {
    ^bb0(%arg0: !llvm.ptr):
      %c42_i32 = arith.constant 42 : i32
      omp.canonical_loop %iv_s0 : i32 in range(%c42_i32) {
        omp.terminator
      }
      omp.canonical_loop %iv_s1 : i32 in range(%c42_i32) {
        omp.terminator
      }
      omp.yield
    }
    return
  }
  func.func @omp_canonloop_multiregion(%arg0: i1) {
    %c42_i32 = arith.constant 42 : i32
    %canonloop_r0 = omp.new_cli
    %canonloop_r1_s0 = omp.new_cli
    %canonloop_r1_s1 = omp.new_cli
    scf.if %arg0 {
      omp.canonical_loop(%canonloop_r0) %iv_r0 : i32 in range(%c42_i32) {
        omp.terminator
      }
    } else {
      omp.canonical_loop(%canonloop_r1_s0) %iv_r1_s0 : i32 in range(%c42_i32) {
        omp.terminator
      }
      omp.canonical_loop(%canonloop_r1_s1) %iv_r1_s1 : i32 in range(%c42_i32) {
        omp.terminator
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_canonloop_raw"}> ({
  ^bb0(%arg40: i32):
    "omp.canonical_loop"(%arg40) ({
    ^bb0(%arg41: i32):
      %29 = "llvm.add"(%arg41, %arg41) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_canonloop_sequential_raw"}> ({
  ^bb0(%arg37: i32):
    %26 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg37, %26) ({
    ^bb0(%arg39: i32):
      %28 = "llvm.add"(%arg39, %arg39) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    %27 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg37, %27) ({
    ^bb0(%arg38: i32):
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "omp_nested_canonloop_raw"}> ({
  ^bb0(%arg33: i32, %arg34: i32):
    %23 = "omp.new_cli"() : () -> !omp.cli
    %24 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg33, %23) ({
    ^bb0(%arg35: i32):
      "omp.canonical_loop"(%arg34, %24) ({
      ^bb0(%arg36: i32):
        %25 = "llvm.add"(%arg35, %arg36) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
        "omp.terminator"() : () -> ()
      }) : (i32, !omp.cli) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_canonloop_pretty"}> ({
  ^bb0(%arg31: i32):
    "omp.canonical_loop"(%arg31) ({
    ^bb0(%arg32: i32):
      %22 = "llvm.add"(%arg32, %arg32) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "omp_canonloop_constant_pretty"}> ({
    %20 = "llvm.mlir.constant"() <{value = 4 : i32}> : () -> i32
    "omp.canonical_loop"(%20) ({
    ^bb0(%arg30: i32):
      %21 = "llvm.add"(%arg30, %arg30) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_canonloop_sequential_pretty"}> ({
  ^bb0(%arg26: i32):
    %17 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg26, %17) ({
    ^bb0(%arg29: i32):
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    %18 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg26, %18) ({
    ^bb0(%arg28: i32):
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    %19 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg26, %19) ({
    ^bb0(%arg27: i32):
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_canonloop_2d_nested_pretty"}> ({
  ^bb0(%arg23: i32):
    %15 = "omp.new_cli"() : () -> !omp.cli
    %16 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg23, %15) ({
    ^bb0(%arg24: i32):
      "omp.canonical_loop"(%arg23, %16) ({
      ^bb0(%arg25: i32):
        "omp.terminator"() : () -> ()
      }) : (i32, !omp.cli) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_canonloop_3d_nested_pretty"}> ({
  ^bb0(%arg19: i32):
    %12 = "omp.new_cli"() : () -> !omp.cli
    %13 = "omp.new_cli"() : () -> !omp.cli
    %14 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg19, %12) ({
    ^bb0(%arg20: i32):
      "omp.canonical_loop"(%arg19, %13) ({
      ^bb0(%arg21: i32):
        "omp.canonical_loop"(%arg19, %14) ({
        ^bb0(%arg22: i32):
          "omp.terminator"() : () -> ()
        }) : (i32, !omp.cli) -> ()
        "omp.terminator"() : () -> ()
      }) : (i32, !omp.cli) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_canonloop_sequential_nested_pretty"}> ({
  ^bb0(%arg14: i32):
    %8 = "omp.new_cli"() : () -> !omp.cli
    %9 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg14, %8) ({
    ^bb0(%arg17: i32):
      "omp.canonical_loop"(%arg14, %9) ({
      ^bb0(%arg18: i32):
        "omp.terminator"() : () -> ()
      }) : (i32, !omp.cli) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    %10 = "omp.new_cli"() : () -> !omp.cli
    %11 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg14, %10) ({
    ^bb0(%arg15: i32):
      "omp.canonical_loop"(%arg14, %11) ({
      ^bb0(%arg16: i32):
        "omp.terminator"() : () -> ()
      }) : (i32, !omp.cli) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "omp_newcli_unused"}> ({
    %7 = "omp.new_cli"() : () -> !omp.cli
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "omp_canonloop_multiregion_isolatedfromabove"}> ({
    "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "x.privatizer", type = !llvm.ptr}> ({
    ^bb0(%arg11: !llvm.ptr, %arg12: !llvm.ptr):
      %6 = "arith.constant"() <{value = 42 : i32}> : () -> i32
      "omp.canonical_loop"(%6) ({
      ^bb0(%arg13: i32):
        "omp.terminator"() : () -> ()
      }) : (i32) -> ()
      "omp.yield"(%arg11) : (!llvm.ptr) -> ()
    }, {
    ^bb0(%arg7: !llvm.ptr, %arg8: !llvm.ptr):
      %5 = "arith.constant"() <{value = 42 : i32}> : () -> i32
      "omp.canonical_loop"(%5) ({
      ^bb0(%arg9: i32):
        "omp.canonical_loop"(%5) ({
        ^bb0(%arg10: i32):
          "omp.terminator"() : () -> ()
        }) : (i32) -> ()
        "omp.terminator"() : () -> ()
      }) : (i32) -> ()
      "omp.yield"(%arg7) : (!llvm.ptr) -> ()
    }, {
    ^bb0(%arg4: !llvm.ptr):
      %4 = "arith.constant"() <{value = 42 : i32}> : () -> i32
      "omp.canonical_loop"(%4) ({
      ^bb0(%arg6: i32):
        "omp.terminator"() : () -> ()
      }) : (i32) -> ()
      "omp.canonical_loop"(%4) ({
      ^bb0(%arg5: i32):
        "omp.terminator"() : () -> ()
      }) : (i32) -> ()
      "omp.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> (), sym_name = "omp_canonloop_multiregion"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    %1 = "omp.new_cli"() : () -> !omp.cli
    %2 = "omp.new_cli"() : () -> !omp.cli
    %3 = "omp.new_cli"() : () -> !omp.cli
    "scf.if"(%arg0) ({
      "omp.canonical_loop"(%0, %1) ({
      ^bb0(%arg3: i32):
        "omp.terminator"() : () -> ()
      }) : (i32, !omp.cli) -> ()
      "scf.yield"() : () -> ()
    }, {
      "omp.canonical_loop"(%0, %2) ({
      ^bb0(%arg2: i32):
        "omp.terminator"() : () -> ()
      }) : (i32, !omp.cli) -> ()
      "omp.canonical_loop"(%0, %3) ({
      ^bb0(%arg1: i32):
        "omp.terminator"() : () -> ()
      }) : (i32, !omp.cli) -> ()
      "scf.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_14 {
            input: r#"// Test lowering of the omp.unroll_heuristic


llvm.func @unroll_heuristic_trivial_loop(%ptr: !llvm.ptr, %tc: i32) -> () {
  %literal_cli = omp.new_cli
  omp.canonical_loop(%literal_cli) %iv : i32 in range(%tc) {
    %val = llvm.mlir.constant(42.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  omp.unroll_heuristic(%literal_cli)
  llvm.return
}


// Start of metadata
"#,
            custom: r#"module {
  llvm.func @unroll_heuristic_trivial_loop(%arg0: !llvm.ptr, %arg1: i32) {
    %canonloop = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg1) {
      %0 = llvm.mlir.constant(4.200000e+01 : f32) : f32
      llvm.store %0, %arg0 : f32, !llvm.ptr
      omp.terminator
    }
    omp.unroll_heuristic(%canonloop)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "unroll_heuristic_trivial_loop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg1, %0) ({
    ^bb0(%arg2: i32):
      %1 = "llvm.mlir.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "llvm.store"(%1, %arg0) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.unroll_heuristic"(%0) : (!omp.cli) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_15 {
            input: r#"llvm.func @tile_trivial_loop(%baseptr: !llvm.ptr, %tc: i32, %ts: i32) -> () {
  %literal_cli = omp.new_cli
  omp.canonical_loop(%literal_cli) %iv : i32 in range(%tc) {
    %ptr = llvm.getelementptr inbounds %baseptr[%iv] : (!llvm.ptr, i32) -> !llvm.ptr, f32
    %val = llvm.mlir.constant(42.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  omp.tile <- (%literal_cli) sizes(%ts : i32)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tile_trivial_loop(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    %canonloop = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg1) {
      %0 = llvm.getelementptr inbounds %arg0[%iv] : (!llvm.ptr, i32) -> !llvm.ptr, f32
      %1 = llvm.mlir.constant(4.200000e+01 : f32) : f32
      llvm.store %1, %0 : f32, !llvm.ptr
      omp.terminator
    }
    omp.tile  <- (%canonloop) sizes(%arg2 : i32)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "tile_trivial_loop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg1, %0) ({
    ^bb0(%arg3: i32):
      %1 = "llvm.getelementptr"(%arg0, %arg3) <{elem_type = f32, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
      %2 = "llvm.mlir.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "llvm.store"(%2, %1) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.tile"(%0, %arg2) <{operandSegmentSizes = array<i32: 0, 1, 1>}> : (!omp.cli, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_16 {
            input: r#"// Test lowering of the omp.unroll_partial (single loop)


llvm.func @unroll_partial_trivial_loop(%ptr: !llvm.ptr, %tc: i32) -> () {
  %literal_cli = omp.new_cli
  omp.canonical_loop(%literal_cli) %iv : i32 in range(%tc) {
    %val = llvm.mlir.constant(42.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  omp.unroll_partial(%literal_cli) {unroll_factor = 4 : i64}
  llvm.return
}


// Start of metadata
"#,
            custom: r#"module {
  llvm.func @unroll_partial_trivial_loop(%arg0: !llvm.ptr, %arg1: i32) {
    %canonloop = omp.new_cli
    omp.canonical_loop(%canonloop) %iv : i32 in range(%arg1) {
      %0 = llvm.mlir.constant(4.200000e+01 : f32) : f32
      llvm.store %0, %arg0 : f32, !llvm.ptr
      omp.terminator
    }
    omp.unroll_partial(%canonloop) {unroll_factor = 4 : i64}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "unroll_partial_trivial_loop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg1, %0) ({
    ^bb0(%arg2: i32):
      %1 = "llvm.mlir.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "llvm.store"(%1, %arg0) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.unroll_partial"(%0) <{unroll_factor = 4 : i64}> : (!omp.cli) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_17 {
            input: r#"llvm.func @fuse_trivial_loops(%baseptr: !llvm.ptr, %tc1: i32, %tc2: i32) -> () {
  %literal_cli1 = omp.new_cli
  omp.canonical_loop(%literal_cli1) %iv1 : i32 in range(%tc1) {
    %ptr = llvm.getelementptr inbounds %baseptr[%iv1] : (!llvm.ptr, i32) -> !llvm.ptr, f32
    %val = llvm.mlir.constant(42.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  %literal_cli2 = omp.new_cli
  omp.canonical_loop(%literal_cli2) %iv2 : i32 in range(%tc2) {
    %ptr = llvm.getelementptr inbounds %baseptr[%iv2] : (!llvm.ptr, i32) -> !llvm.ptr, f32
    %val = llvm.mlir.constant(21.0 : f32) : f32
    llvm.store %val, %ptr : f32, !llvm.ptr
    omp.terminator
  }
  omp.fuse <- (%literal_cli1, %literal_cli2)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @fuse_trivial_loops(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    %canonloop_s0 = omp.new_cli
    omp.canonical_loop(%canonloop_s0) %iv_s0 : i32 in range(%arg1) {
      %0 = llvm.getelementptr inbounds %arg0[%iv_s0] : (!llvm.ptr, i32) -> !llvm.ptr, f32
      %1 = llvm.mlir.constant(4.200000e+01 : f32) : f32
      llvm.store %1, %0 : f32, !llvm.ptr
      omp.terminator
    }
    %canonloop_s1 = omp.new_cli
    omp.canonical_loop(%canonloop_s1) %iv_s1 : i32 in range(%arg2) {
      %0 = llvm.getelementptr inbounds %arg0[%iv_s1] : (!llvm.ptr, i32) -> !llvm.ptr, f32
      %1 = llvm.mlir.constant(2.100000e+01 : f32) : f32
      llvm.store %1, %0 : f32, !llvm.ptr
      omp.terminator
    }
    omp.fuse  <- (%canonloop_s0, %canonloop_s1)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "fuse_trivial_loops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    %0 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg1, %0) ({
    ^bb0(%arg4: i32):
      %4 = "llvm.getelementptr"(%arg0, %arg4) <{elem_type = f32, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
      %5 = "llvm.mlir.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      "llvm.store"(%5, %4) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    %1 = "omp.new_cli"() : () -> !omp.cli
    "omp.canonical_loop"(%arg2, %1) ({
    ^bb0(%arg3: i32):
      %2 = "llvm.getelementptr"(%arg0, %arg3) <{elem_type = f32, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
      %3 = "llvm.mlir.constant"() <{value = 2.100000e+01 : f32}> : () -> f32
      "llvm.store"(%3, %2) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, !omp.cli) -> ()
    "omp.fuse"(%0, %1) <{operandSegmentSizes = array<i32: 0, 2>}> : (!omp.cli, !omp.cli) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_18 {
            input: r#"llvm.func @test_omp_parallel_3() -> () {
  omp.parallel proc_bind(master) {
    omp.barrier
    omp.terminator
  }
  omp.parallel proc_bind(close) {
    omp.barrier
    omp.terminator
  }
  omp.parallel proc_bind(spread) {
    omp.barrier
    omp.terminator
  }

  llvm.return
}


llvm.func @test_omp_parallel_4() -> () {
  omp.parallel {
    omp.barrier

    omp.parallel {
      omp.barrier
      omp.terminator
    }

    omp.barrier
    omp.terminator
  }
  llvm.return
}

llvm.func @test_omp_parallel_5() -> () {
  omp.parallel {
    omp.barrier

    omp.parallel {
      omp.parallel {
        omp.barrier
        omp.terminator
      }
      omp.terminator
    }

    omp.barrier
    omp.terminator
  }
  llvm.return
}

llvm.func @test_omp_master() -> () {
  omp.parallel {
    omp.master {
      omp.terminator
    }
    omp.terminator
  }
  omp.parallel {
    omp.parallel {
      omp.master {
        omp.terminator
      }
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_omp_parallel_3() {
    omp.parallel proc_bind(master) {
      omp.barrier
      omp.terminator
    }
    omp.parallel proc_bind(close) {
      omp.barrier
      omp.terminator
    }
    omp.parallel proc_bind(spread) {
      omp.barrier
      omp.terminator
    }
    llvm.return
  }
  llvm.func @test_omp_parallel_4() {
    omp.parallel {
      omp.barrier
      omp.parallel {
        omp.barrier
        omp.terminator
      }
      omp.barrier
      omp.terminator
    }
    llvm.return
  }
  llvm.func @test_omp_parallel_5() {
    omp.parallel {
      omp.barrier
      omp.parallel {
        omp.parallel {
          omp.barrier
          omp.terminator
        }
        omp.terminator
      }
      omp.barrier
      omp.terminator
    }
    llvm.return
  }
  llvm.func @test_omp_master() {
    omp.parallel {
      omp.master {
        omp.terminator
      }
      omp.terminator
    }
    omp.parallel {
      omp.parallel {
        omp.master {
          omp.terminator
        }
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_omp_parallel_3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, proc_bind_kind = #omp<procbindkind master>}> ({
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, proc_bind_kind = #omp<procbindkind close>}> ({
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, proc_bind_kind = #omp<procbindkind spread>}> ({
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_omp_parallel_4", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.barrier"() : () -> ()
      "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
        "omp.barrier"() : () -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_omp_parallel_5", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.barrier"() : () -> ()
      "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
        "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
          "omp.barrier"() : () -> ()
          "omp.terminator"() : () -> ()
        }) : () -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_omp_master", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.master"() ({
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
        "omp.master"() ({
          "omp.terminator"() : () -> ()
        }) : () -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_19 {
            input: r#"module attributes {omp.is_target_device = true, llvm.target_triple = "amdgcn-amd-amdhsa",
                    dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.alloca_memory_space", 5 : ui32>>} {
  llvm.func @_QQmain() attributes {fir.bindc_name = "main"} {

    %ga = llvm.mlir.addressof @global_a : !llvm.ptr
    %map_a = omp.map.info var_ptr(%ga : !llvm.ptr, i32) map_clauses(tofrom) capture(ByCopy) -> !llvm.ptr {name = "i"}
    omp.target kernel_type(generic) map_entries(%map_a -> %arg1 : !llvm.ptr) {
      %loaded = llvm.load %arg1 : !llvm.ptr -> i32

      %any_gp = omp.groupprivate @global_any device_type(any) : !llvm.ptr
      llvm.store %loaded, %any_gp : i32, !llvm.ptr

      %host_gp = omp.groupprivate @global_host device_type(host) : !llvm.ptr
      llvm.store %loaded, %host_gp : i32, !llvm.ptr

      %nohost_gp = omp.groupprivate @global_nohost device_type(nohost) : !llvm.ptr
      llvm.store %loaded, %nohost_gp : i32, !llvm.ptr

      omp.terminator
    }
    llvm.return
  }
  llvm.mlir.global internal @global_a() : i32
  llvm.mlir.global internal @global_any() : i32
  llvm.mlir.global internal @global_host() : i32
  llvm.mlir.global internal @global_nohost() : i32
}
"#,
            custom: r#"module attributes {dlti.dl_spec = #dlti.dl_spec<"dlti.alloca_memory_space" = 5 : ui32>, llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_target_device = true} {
  llvm.func @_QQmain() attributes {fir.bindc_name = "main"} {
    %0 = llvm.mlir.addressof @global_a : !llvm.ptr
    %1 = omp.map.info var_ptr(%0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByCopy) -> !llvm.ptr {name = "i"}
    omp.target kernel_type(generic) map_entries(%1 -> %arg0 : !llvm.ptr) {
      %2 = llvm.load %arg0 : !llvm.ptr -> i32
      %3 = omp.groupprivate @global_any device_type (any) : !llvm.ptr
      llvm.store %2, %3 : i32, !llvm.ptr
      %4 = omp.groupprivate @global_host device_type (host) : !llvm.ptr
      llvm.store %2, %4 : i32, !llvm.ptr
      %5 = omp.groupprivate @global_nohost device_type (nohost) : !llvm.ptr
      llvm.store %2, %5 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
  llvm.mlir.global internal @global_a() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @global_any() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @global_host() {addr_space = 0 : i32} : i32
  llvm.mlir.global internal @global_nohost() {addr_space = 0 : i32} : i32
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @global_a}> : () -> !llvm.ptr
    %1 = "omp.map.info"(%0) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags to|from>, name = "i", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%1) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg0: !llvm.ptr):
      %2 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %3 = "omp.groupprivate"() <{device_type = #omp<device_type(any)>, sym_name = @global_any}> : () -> !llvm.ptr
      "llvm.store"(%2, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %4 = "omp.groupprivate"() <{device_type = #omp<device_type(host)>, sym_name = @global_host}> : () -> !llvm.ptr
      "llvm.store"(%2, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %5 = "omp.groupprivate"() <{device_type = #omp<device_type(nohost)>, sym_name = @global_nohost}> : () -> !llvm.ptr
      "llvm.store"(%2, %5) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.bindc_name = "main"} : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global_a", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global_any", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global_host", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "global_nohost", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) {dlti.dl_spec = #dlti.dl_spec<"dlti.alloca_memory_space" = 5 : ui32>, llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_target_device = true} : () -> ()

"#,
        }
        accept omp_dialect_cover_20 {
            input: r#"omp.critical.declare @mutex hint(contended, speculative)

func.func @critical_declare() {
  omp.critical(@mutex) {
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  omp.critical.declare @mutex hint(contended, speculative)
  func.func @critical_declare() {
    omp.critical(@mutex) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.critical.declare"() <{hint = 10 : i64, sym_name = "mutex"}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "critical_declare"}> ({
    "omp.critical"() <{name = @mutex}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_21 {
            input: r#"llvm.func @test_omp_masked(%arg0: i32)-> () {
  omp.parallel {
    omp.masked filter(%arg0: i32) {
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_omp_masked(%arg0: i32) {
    omp.parallel {
      omp.masked filter(%arg0 : i32) {
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "test_omp_masked", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.masked"(%arg0) ({
        "omp.terminator"() : () -> ()
      }) : (i32) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_22 {
            input: r#"llvm.func @omp_threadprivate() {


  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(2 : i32) : i32
  %2 = llvm.mlir.constant(3 : i32) : i32

  %3 = llvm.mlir.addressof @_QFsubEx : !llvm.ptr
  %4 = omp.threadprivate %3 : !llvm.ptr -> !llvm.ptr

  llvm.store %0, %4 : i32, !llvm.ptr

  omp.parallel  {
    %5 = omp.threadprivate %3 : !llvm.ptr -> !llvm.ptr
    llvm.store %1, %5 : i32, !llvm.ptr
    omp.terminator
  }

  llvm.store %2, %4 : i32, !llvm.ptr
  llvm.return
}

llvm.mlir.global internal @_QFsubEx() : i32
"#,
            custom: r#"module {
  llvm.func @omp_threadprivate() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(2 : i32) : i32
    %2 = llvm.mlir.constant(3 : i32) : i32
    %3 = llvm.mlir.addressof @_QFsubEx : !llvm.ptr
    %4 = omp.threadprivate %3 : !llvm.ptr -> !llvm.ptr
    llvm.store %0, %4 : i32, !llvm.ptr
    omp.parallel {
      %5 = omp.threadprivate %3 : !llvm.ptr -> !llvm.ptr
      llvm.store %1, %5 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.store %2, %4 : i32, !llvm.ptr
    llvm.return
  }
  llvm.mlir.global internal @_QFsubEx() {addr_space = 0 : i32} : i32
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_threadprivate", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 3 : i32}> : () -> i32
    %3 = "llvm.mlir.addressof"() <{global_name = @_QFsubEx}> : () -> !llvm.ptr
    %4 = "omp.threadprivate"(%3) : (!llvm.ptr) -> !llvm.ptr
    "llvm.store"(%0, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      %5 = "omp.threadprivate"(%3) : (!llvm.ptr) -> !llvm.ptr
      "llvm.store"(%1, %5) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.store"(%2, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "_QFsubEx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_23 {
            input: r#"// This file contains MLIR test cases for omp.target_allocmem and omp.target_freemem

llvm.func @test_alloc_free_i64() -> () {
  %device = llvm.mlir.constant(0 : i32) : i32
  %1 = omp.target_allocmem %device : i32, i64
  omp.target_freemem %device, %1 : i32, i64
  llvm.return
}

llvm.func @test_alloc_free_vector_1d_f32() -> () {
  %device = llvm.mlir.constant(0 : i32) : i32
  %1 = omp.target_allocmem %device : i32, vector<16xf32>
  omp.target_freemem %device, %1 : i32, i64
  llvm.return
}

llvm.func @test_alloc_free_vector_2d_f32() -> () {
  %device = llvm.mlir.constant(0 : i32) : i32
  %1 = omp.target_allocmem %device : i32, vector<16x16xf32>
  omp.target_freemem %device, %1 : i32, i64
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_alloc_free_i64() {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = omp.target_allocmem %0 : i32, i64
    omp.target_freemem %0, %1 : i32, i64
    llvm.return
  }
  llvm.func @test_alloc_free_vector_1d_f32() {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = omp.target_allocmem %0 : i32, vector<16xf32>
    omp.target_freemem %0, %1 : i32, i64
    llvm.return
  }
  llvm.func @test_alloc_free_vector_2d_f32() {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = omp.target_allocmem %0 : i32, vector<16x16xf32>
    omp.target_freemem %0, %1 : i32, i64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_alloc_free_i64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %4 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %5 = "omp.target_allocmem"(%4) <{in_type = i64, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> i64
    "omp.target_freemem"(%4, %5) : (i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_alloc_free_vector_1d_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %2 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %3 = "omp.target_allocmem"(%2) <{in_type = vector<16xf32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> i64
    "omp.target_freemem"(%2, %3) : (i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_alloc_free_vector_2d_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "omp.target_allocmem"(%0) <{in_type = vector<16x16xf32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> i64
    "omp.target_freemem"(%0, %1) : (i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_24 {
            input: r#"llvm.func @test_allocate_default(%arg0: !llvm.ptr) {
  omp.allocate_dir (%arg0 : !llvm.ptr)
  omp.allocate_free (%arg0 : !llvm.ptr)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_allocate_default(%arg0: !llvm.ptr) {
    omp.allocate_dir(%arg0 : !llvm.ptr)
    omp.allocate_free(%arg0 : !llvm.ptr)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "test_allocate_default", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.allocate_dir"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "omp.allocate_free"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_25 {
            input: r#"llvm.func @omp_atomic_compare_weak(%x : !llvm.ptr, %e : i32, %d : i32) {
  // Integer equality with weak  →  cmpxchg weak
  omp.atomic.compare %x : !llvm.ptr {
  ^bb0(%xval : i32):
    %cmp = llvm.icmp "eq" %xval, %e : i32
    %sel = llvm.select %cmp, %d, %xval : i1, i32
    omp.yield(%sel : i32)
  } {weak}

  // Integer equality with weak + seq_cst  →  cmpxchg weak + flush
  omp.atomic.compare memory_order(seq_cst) %x : !llvm.ptr {
  ^bb0(%xval : i32):
    %cmp = llvm.icmp "eq" %xval, %e : i32
    %sel = llvm.select %cmp, %d, %xval : i1, i32
    omp.yield(%sel : i32)
  } {weak}

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_compare_weak(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    omp.atomic.compare %arg0 : !llvm.ptr {
    ^bb0(%arg3: i32):
      %0 = llvm.icmp "eq" %arg3, %arg1 : i32
      %1 = llvm.select %0, %arg2, %arg3 : i1, i32
      omp.yield(%1 : i32)
    } {weak}
    omp.atomic.compare memory_order(seq_cst) %arg0 : !llvm.ptr {
    ^bb0(%arg3: i32):
      %0 = llvm.icmp "eq" %arg3, %arg1 : i32
      %1 = llvm.select %0, %arg2, %arg3 : i1, i32
      omp.yield(%1 : i32)
    } {weak}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_compare_weak", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    "omp.atomic.compare"(%arg0) <{weak}> ({
    ^bb0(%arg4: i32):
      %2 = "llvm.icmp"(%arg4, %arg1) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %3 = "llvm.select"(%2, %arg2, %arg4) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
      "omp.yield"(%3) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "omp.atomic.compare"(%arg0) <{memory_order = #omp<memoryorderkind seq_cst>, weak}> ({
    ^bb0(%arg3: i32):
      %0 = "llvm.icmp"(%arg3, %arg1) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %1 = "llvm.select"(%0, %arg2, %arg3) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, i32, i32) -> i32
      "omp.yield"(%1) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_26 {
            input: r#"module attributes {dlti.dl_spec = #dlti.dl_spec<#dlti.dl_entry<"dlti.alloca_memory_space", 5 : ui32>>, llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9", llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_gpu = true, omp.is_target_device = true} {
  llvm.func @device_shared_mem(%n0: i32, %n1: i64) attributes {omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (to)>} {
    %0 = omp.alloc_shared_mem %n0 x i64 : (i32) -> !llvm.ptr

    %1 = omp.alloc_shared_mem %n1 x i64 : (i64) -> !llvm.ptr

    %2 = omp.alloc_shared_mem %n1 x vector<16xf32> : (i64) -> !llvm.ptr

    %3 = omp.alloc_shared_mem %n1 x vector<16xf32> : (i64) align(128) -> !llvm.ptr

    omp.free_shared_mem [%n0 x i64 : (i32)] %0 : !llvm.ptr

    omp.free_shared_mem [%n1 x i64 : (i64)] %1 : !llvm.ptr

    omp.free_shared_mem [%n1 x vector<16xf32> : (i64)] %2 : !llvm.ptr

    omp.free_shared_mem [%n1 x vector<16xf32> : (i64) align(128)] %3 : !llvm.ptr
    llvm.return
  }
}
"#,
            custom: r#"module attributes {dlti.dl_spec = #dlti.dl_spec<"dlti.alloca_memory_space" = 5 : ui32>, llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9", llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_gpu = true, omp.is_target_device = true} {
  llvm.func @device_shared_mem(%arg0: i32, %arg1: i64) attributes {omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (to)>} {
    %0 = omp.alloc_shared_mem %arg0 x i64 : (i32) -> !llvm.ptr
    %1 = omp.alloc_shared_mem %arg1 x i64 : (i64) -> !llvm.ptr
    %2 = omp.alloc_shared_mem %arg1 x vector<16xf32> : (i64) -> !llvm.ptr
    %3 = omp.alloc_shared_mem %arg1 x vector<16xf32> : (i64) align(128) -> !llvm.ptr
    omp.free_shared_mem [%arg0 x i64 : (i32)] %0 : !llvm.ptr
    omp.free_shared_mem [%arg1 x i64 : (i64)] %1 : !llvm.ptr
    omp.free_shared_mem [%arg1 x vector<16xf32> : (i64)] %2 : !llvm.ptr
    omp.free_shared_mem [%arg1 x vector<16xf32> : (i64) align(128)] %3 : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "device_shared_mem", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i64):
    %0 = "omp.alloc_shared_mem"(%arg0) <{mem_elem_type = i64}> : (i32) -> !llvm.ptr
    %1 = "omp.alloc_shared_mem"(%arg1) <{mem_elem_type = i64}> : (i64) -> !llvm.ptr
    %2 = "omp.alloc_shared_mem"(%arg1) <{mem_elem_type = vector<16xf32>}> : (i64) -> !llvm.ptr
    %3 = "omp.alloc_shared_mem"(%arg1) <{mem_alignment = 128 : i64, mem_elem_type = vector<16xf32>}> : (i64) -> !llvm.ptr
    "omp.free_shared_mem"(%arg0, %0) <{mem_elem_type = i64}> : (i32, !llvm.ptr) -> ()
    "omp.free_shared_mem"(%arg1, %1) <{mem_elem_type = i64}> : (i64, !llvm.ptr) -> ()
    "omp.free_shared_mem"(%arg1, %2) <{mem_elem_type = vector<16xf32>}> : (i64, !llvm.ptr) -> ()
    "omp.free_shared_mem"(%arg1, %3) <{mem_alignment = 128 : i64, mem_elem_type = vector<16xf32>}> : (i64, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {omp.declare_target = #omp.declaretarget<device_type = (nohost), capture_clause = (to)>} : () -> ()
}) {dlti.dl_spec = #dlti.dl_spec<"dlti.alloca_memory_space" = 5 : ui32>, llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8:9", llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_gpu = true, omp.is_target_device = true} : () -> ()

"#,
        }
        accept omp_dialect_cover_27 {
            input: r#"func.func @omp_target_host_eval(%x : i32) {
  omp.target kernel_type(generic) host_eval(%x -> %arg0 : i32) {
    omp.teams num_teams(to %arg0 : i32) thread_limit(%arg0 : i32) {
      omp.terminator
    }
    omp.terminator
  }

  omp.target kernel_type(spmd) host_eval(%x -> %arg0 : i32) {
    omp.teams {
      omp.parallel num_threads(%arg0 : i32) {
        omp.distribute {
          omp.wsloop {
            omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
              omp.yield
            }
          } {omp.composite}
        } {omp.composite}
        omp.terminator
      } {omp.composite}
      omp.terminator
    } {omp.combined}
    omp.terminator
  } {omp.combined}

  omp.target kernel_type(spmd) host_eval(%x -> %arg0 : i32) {
    omp.parallel num_threads(%arg0 : i32) {
      omp.wsloop {
        omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
          omp.yield
        }
      }
      omp.terminator
    } {omp.combined}
    omp.terminator
  } {omp.combined}

  omp.target kernel_type(generic) host_eval(%x -> %arg0 : i32) {
    omp.parallel num_threads(%arg0 : i32) {
      omp.terminator
    }
    omp.terminator
  }

  omp.target kernel_type(generic) host_eval(%x -> %arg0 : i32) {
    omp.teams {
      omp.distribute {
        omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
          omp.yield
        }
      }
      omp.terminator
    } {omp.combined}
    omp.terminator
  } {omp.combined}

  omp.target kernel_type(spmd) host_eval(%x -> %arg0 : i32) {
    omp.teams {
      omp.loop {
        omp.loop_nest (%iv) : i32 = (%arg0) to (%arg0) step (%arg0) {
          omp.yield
        }
      }
      omp.terminator
    } {omp.combined}
    omp.terminator
  } {omp.combined}
  return
}

func.func @omp_workshare_loop_wrapper(%idx : index) {
  omp.workshare {
    omp.workshare.loop_wrapper {
      omp.loop_nest (%iv) : index = (%idx) to (%idx) step (%idx) {
        omp.yield
      }
    }
    omp.terminator
  }
  return
}

func.func @omp_workdistribute() {
  omp.teams {
  omp.workdistribute {
    omp.terminator
  }
  omp.terminator
  }
  return
}

func.func @omp_declare_simd() -> () {
  omp.declare_simd
  return
}
"#,
            custom: r#"module {
  func.func @omp_target_host_eval(%arg0: i32) {
    omp.target kernel_type(generic) host_eval(%arg0 -> %arg1 : i32) {
      omp.teams num_teams( to %arg1 : i32) thread_limit(%arg1 : i32) {
        omp.terminator
      }
      omp.terminator
    }
    omp.target kernel_type(spmd) host_eval(%arg0 -> %arg1 : i32) {
      omp.teams {
        omp.parallel num_threads(%arg1 : i32) {
          omp.distribute {
            omp.wsloop {
              omp.loop_nest (%arg2) : i32 = (%arg1) to (%arg1) step (%arg1) {
                omp.yield
              }
            } {omp.composite}
          } {omp.composite}
          omp.terminator
        } {omp.composite}
        omp.terminator
      } {omp.combined}
      omp.terminator
    } {omp.combined}
    omp.target kernel_type(spmd) host_eval(%arg0 -> %arg1 : i32) {
      omp.parallel num_threads(%arg1 : i32) {
        omp.wsloop {
          omp.loop_nest (%arg2) : i32 = (%arg1) to (%arg1) step (%arg1) {
            omp.yield
          }
        }
        omp.terminator
      } {omp.combined}
      omp.terminator
    } {omp.combined}
    omp.target kernel_type(generic) host_eval(%arg0 -> %arg1 : i32) {
      omp.parallel num_threads(%arg1 : i32) {
        omp.terminator
      }
      omp.terminator
    }
    omp.target kernel_type(generic) host_eval(%arg0 -> %arg1 : i32) {
      omp.teams {
        omp.distribute {
          omp.loop_nest (%arg2) : i32 = (%arg1) to (%arg1) step (%arg1) {
            omp.yield
          }
        }
        omp.terminator
      } {omp.combined}
      omp.terminator
    } {omp.combined}
    omp.target kernel_type(spmd) host_eval(%arg0 -> %arg1 : i32) {
      omp.teams {
        omp.loop {
          omp.loop_nest (%arg2) : i32 = (%arg1) to (%arg1) step (%arg1) {
            omp.yield
          }
        }
        omp.terminator
      } {omp.combined}
      omp.terminator
    } {omp.combined}
    return
  }
  func.func @omp_workshare_loop_wrapper(%arg0: index) {
    omp.workshare {
      omp.workshare.loop_wrapper {
        omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
          omp.yield
        }
      }
      omp.terminator
    }
    return
  }
  func.func @omp_workdistribute() {
    omp.teams {
      omp.workdistribute {
        omp.terminator
      }
      omp.terminator
    }
    return
  }
  func.func @omp_declare_simd() {
    omp.declare_simd
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_target_host_eval"}> ({
  ^bb0(%arg2: i32):
    "omp.target"(%arg2) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    ^bb0(%arg12: i32):
      "omp.teams"(%arg12, %arg12) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 1>}> ({
        "omp.terminator"() : () -> ()
      }) : (i32, i32) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "omp.target"(%arg2) <{kernel_type = #omp<kernel_type(spmd)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    ^bb0(%arg10: i32):
      "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        "omp.parallel"(%arg10) <{operandSegmentSizes = array<i32: 0, 0, 0, 1, 0, 0>}> ({
          "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
            "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
              "omp.loop_nest"(%arg10, %arg10, %arg10) ({
              ^bb0(%arg11: i32):
                "omp.yield"() : () -> ()
              }) : (i32, i32, i32) -> ()
            }) {omp.composite} : () -> ()
          }) {omp.composite} : () -> ()
          "omp.terminator"() : () -> ()
        }) {omp.composite} : (i32) -> ()
        "omp.terminator"() : () -> ()
      }) {omp.combined} : () -> ()
      "omp.terminator"() : () -> ()
    }) {omp.combined} : (i32) -> ()
    "omp.target"(%arg2) <{kernel_type = #omp<kernel_type(spmd)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    ^bb0(%arg8: i32):
      "omp.parallel"(%arg8) <{operandSegmentSizes = array<i32: 0, 0, 0, 1, 0, 0>}> ({
        "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
          "omp.loop_nest"(%arg8, %arg8, %arg8) ({
          ^bb0(%arg9: i32):
            "omp.yield"() : () -> ()
          }) : (i32, i32, i32) -> ()
        }) : () -> ()
        "omp.terminator"() : () -> ()
      }) {omp.combined} : (i32) -> ()
      "omp.terminator"() : () -> ()
    }) {omp.combined} : (i32) -> ()
    "omp.target"(%arg2) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    ^bb0(%arg7: i32):
      "omp.parallel"(%arg7) <{operandSegmentSizes = array<i32: 0, 0, 0, 1, 0, 0>}> ({
        "omp.terminator"() : () -> ()
      }) : (i32) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "omp.target"(%arg2) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    ^bb0(%arg5: i32):
      "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
          "omp.loop_nest"(%arg5, %arg5, %arg5) ({
          ^bb0(%arg6: i32):
            "omp.yield"() : () -> ()
          }) : (i32, i32, i32) -> ()
        }) : () -> ()
        "omp.terminator"() : () -> ()
      }) {omp.combined} : () -> ()
      "omp.terminator"() : () -> ()
    }) {omp.combined} : (i32) -> ()
    "omp.target"(%arg2) <{kernel_type = #omp<kernel_type(spmd)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0>}> ({
    ^bb0(%arg3: i32):
      "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
        "omp.loop"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
          "omp.loop_nest"(%arg3, %arg3, %arg3) ({
          ^bb0(%arg4: i32):
            "omp.yield"() : () -> ()
          }) : (i32, i32, i32) -> ()
        }) : () -> ()
        "omp.terminator"() : () -> ()
      }) {omp.combined} : () -> ()
      "omp.terminator"() : () -> ()
    }) {omp.combined} : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_workshare_loop_wrapper"}> ({
  ^bb0(%arg0: index):
    "omp.workshare"() ({
      "omp.workshare.loop_wrapper"() ({
        "omp.loop_nest"(%arg0, %arg0, %arg0) ({
        ^bb0(%arg1: index):
          "omp.yield"() : () -> ()
        }) : (index, index, index) -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "omp_workdistribute"}> ({
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.workdistribute"() ({
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "omp_declare_simd"}> ({
    "omp.declare_simd"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify omp_rule_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "cancel_parallel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype parallel>}> : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_parallel_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg10: i1):
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancel"(%arg10) <{cancel_directive = #omp<cancellationconstructtype parallel>}> : (i1) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_sections_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: i1):
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.section"() ({
        "omp.cancel"(%arg9) <{cancel_directive = #omp<cancellationconstructtype sections>}> : (i1) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_wsloop_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: i32, %arg5: i32, %arg6: i32, %arg7: i1):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg4, %arg5, %arg6) ({
      ^bb0(%arg8: i32):
        "omp.cancel"(%arg7) <{cancel_directive = #omp<cancellationconstructtype loop>}> : (i1) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "i32_priv", type = i32}> ({
  }, {
  ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
    %0 = "llvm.load"(%arg2) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%0, %arg3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.yield"(%arg3) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "do_something", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "cancel_taskgroup", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      "omp.task"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>, private_syms = [@i32_priv]}> ({
      ^bb0(%arg1: !llvm.ptr):
        "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype taskgroup>}> : () -> ()
        "llvm.call"(%arg1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @do_something, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype parallel>}> : () -> ()"#,
        }
        reject_verify omp_rule_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "cancel_parallel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype parallel>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_parallel_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg10: i1):
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancel"(%arg10) <{cancel_directive = #omp<cancellationconstructtype parallel>}> : (i1) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_sections_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: i1):
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.section"() ({
        "omp.cancel"(%arg9) <{cancel_directive = #omp<cancellationconstructtype sections>}> : (i1) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_wsloop_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: i32, %arg5: i32, %arg6: i32, %arg7: i1):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg4, %arg5, %arg6) ({
      ^bb0(%arg8: i32):
        "omp.cancel"(%arg7) <{cancel_directive = #omp<cancellationconstructtype loop>}> : (i1) -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "i32_priv", type = i32}> ({
  }, {
  ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
    %0 = "llvm.load"(%arg2) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%0, %arg3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.yield"(%arg3) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "do_something", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "cancel_taskgroup", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      "omp.task"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>, private_syms = [@i32_priv]}> ({
      ^bb0(%arg1: !llvm.ptr):
        "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype taskgroup>}> : () -> ()
        "llvm.call"(%arg1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @do_something, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has "omp.cancel"(%arg3) <{cancel_directive = #omp<cancellationconstructtype loop>}> : (i1) -> ()"#,
        }
        reject_verify omp_rule_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "cancel_parallel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype parallel>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_parallel_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg10: i1):
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.cancel"(%arg10) <{cancel_directive = #omp<cancellationconstructtype parallel>}> : (i1) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_sections_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: i1):
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.section"() ({
        "omp.cancel"(%arg9) <{cancel_directive = #omp<cancellationconstructtype sections>}> : (i1) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "cancel_wsloop_if", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: i32, %arg5: i32, %arg6: i32, %arg7: i1):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.yield"() : () -> ()
      "omp.loop_nest"(%arg4, %arg5, %arg6) ({
      ^bb0(%arg8: i32):
        "omp.cancel"(%arg7) <{cancel_directive = #omp<cancellationconstructtype loop>}> : (i1) -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "i32_priv", type = i32}> ({
  }, {
  ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
    %0 = "llvm.load"(%arg2) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.store"(%0, %arg3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.yield"(%arg3) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "do_something", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "cancel_taskgroup", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      "omp.task"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0>, private_syms = [@i32_priv]}> ({
      ^bb0(%arg1: !llvm.ptr):
        "omp.cancel"() <{cancel_directive = #omp<cancellationconstructtype taskgroup>}> : () -> ()
        "llvm.call"(%arg1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @do_something, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.yield' op expects parent op to be one of 'omp.atomic.update, omp.atomic.compare, omp.declare_reduction, omp.loop_nest, omp.private, omp.iterator'"#,
        }
        reject_verify omp_rule_cover_3 {
            input: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFEj_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "omp.declare_reduction"() <{sym_name = "add_reduction_f32", type = f32}> ({
  }, {
  ^bb0(%arg24: f32):
    %50 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "omp.yield"(%50) : (f32) -> ()
  }, {
  ^bb0(%arg22: f32, %arg23: f32):
    %49 = "llvm.fadd"(%arg22, %arg23) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
    "omp.yield"(%49) : (f32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "omp.declare_reduction"() <{sym_name = "add_reduction_f64", type = f64}> ({
  }, {
  ^bb0(%arg21: f64):
    %48 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    "omp.yield"(%48) : (f64) -> ()
  }, {
  ^bb0(%arg19: f64, %arg20: f64):
    %47 = "llvm.fadd"(%arg19, %arg20) <{fastmathFlags = #llvm.fastmath<contract>}> : (f64, f64) -> f64
    "omp.yield"(%47) : (f64) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, frame_pointer = #llvm.framePointerKind<all>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QQmain", target_cpu = "gfx1030", target_features = #llvm.target_features<["+16-bit-insts", "+ci-insts", "+dl-insts", "+dot1-insts", "+dot10-insts", "+dot2-insts", "+dot5-insts", "+dot6-insts", "+dot7-insts", "+dpp", "+gfx10-3-insts", "+gfx10-insts", "+gfx8-insts", "+gfx9-insts", "+gws", "+image-insts", "+s-memrealtime", "+s-memtime-inst", "+vmem-to-lds-load-insts", "+wavefrontsize32"]>, unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "k"} : (i64) -> !llvm.ptr<5>
    %2 = "llvm.addrspacecast"(%1) : (!llvm.ptr<5>) -> !llvm.ptr
    %3 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %4 = "llvm.alloca"(%3) <{elem_type = i32}> {bindc_name = "j"} : (i64) -> !llvm.ptr<5>
    %5 = "llvm.addrspacecast"(%4) : (!llvm.ptr<5>) -> !llvm.ptr
    %6 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %7 = "llvm.alloca"(%6) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr<5>
    %8 = "llvm.addrspacecast"(%7) : (!llvm.ptr<5>) -> !llvm.ptr
    %9 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %10 = "llvm.alloca"(%9) <{elem_type = f32}> {bindc_name = "ce4"} : (i64) -> !llvm.ptr<5>
    %11 = "llvm.addrspacecast"(%10) : (!llvm.ptr<5>) -> !llvm.ptr
    %12 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %13 = "llvm.alloca"(%12) <{elem_type = f32}> {bindc_name = "ce3"} : (i64) -> !llvm.ptr<5>
    %14 = "llvm.addrspacecast"(%13) : (!llvm.ptr<5>) -> !llvm.ptr
    %15 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %16 = "llvm.alloca"(%15) <{elem_type = f64}> {bindc_name = "ce2"} : (i64) -> !llvm.ptr<5>
    %17 = "llvm.addrspacecast"(%16) : (!llvm.ptr<5>) -> !llvm.ptr
    %18 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %19 = "llvm.alloca"(%18) <{elem_type = f64}> {bindc_name = "ce1"} : (i64) -> !llvm.ptr<5>
    %20 = "llvm.addrspacecast"(%19) : (!llvm.ptr<5>) -> !llvm.ptr
    %21 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %22 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %23 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %24 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %25 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %26 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %27 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %28 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %29 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    "llvm.store"(%22, %20) <{ordering = 0 : i64}> : (f64, !llvm.ptr) -> ()
    "llvm.store"(%22, %17) <{ordering = 0 : i64}> : (f64, !llvm.ptr) -> ()
    "llvm.store"(%21, %14) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
    "llvm.store"(%21, %11) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
    %30 = "omp.map.info"(%20) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "ce1", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = f64}> : (!llvm.ptr) -> !llvm.ptr
    %31 = "omp.map.info"(%17) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "ce2", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = f64}> : (!llvm.ptr) -> !llvm.ptr
    %32 = "omp.map.info"(%14) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "ce3", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = f32}> : (!llvm.ptr) -> !llvm.ptr
    %33 = "omp.map.info"(%11) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "ce4", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = f32}> : (!llvm.ptr) -> !llvm.ptr
    %34 = "omp.map.info"(%5) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags implicit>, name = "j", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "omp.target"(%30, %31, %32, %33, %34) <{kernel_type = #omp<kernel_type(spmd)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0>}> ({
    ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: !llvm.ptr, %arg4: !llvm.ptr):
      %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %35 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %36 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f64}> : () -> f64
      %37 = "llvm.mlir.constant"() <{value = 1000 : i32}> : () -> i32
      %38 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
      "omp.teams"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 4, 0>, reduction_byref = array<i1: false, false, false, false>, reduction_syms = [@add_reduction_f64, @add_reduction_f64, @add_reduction_f32, @add_reduction_f32]}> ({
      ^bb0(%arg5: !llvm.ptr, %arg6: !llvm.ptr, %arg7: !llvm.ptr, %arg8: !llvm.ptr):
        "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
          "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
            "omp.wsloop"(%arg5, %arg6, %arg7, %arg8) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 4, 0>, reduction_byref = array<i1: false, false, false, false>, reduction_syms = [@add_reduction_f64, @add_reduction_f64, @add_reduction_f32, @add_reduction_f32]}> ({
            ^bb0(%arg9: !llvm.ptr, %arg10: !llvm.ptr, %arg11: !llvm.ptr, %arg12: !llvm.ptr):
              "omp.simd"(%arg4, %arg9, %arg10, %arg11, %arg12) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 4>, private_syms = [@_QFEj_private_i32], reduction_byref = array<i1: false, false, false, false>, reduction_syms = [@add_reduction_f64, @add_reduction_f64, @add_reduction_f32, @add_reduction_f32]}> ({
              ^bb0(%arg13: !llvm.ptr, %arg14: !llvm.ptr, %arg15: !llvm.ptr, %arg16: !llvm.ptr, %arg17: !llvm.ptr):
                "omp.loop_nest"(%38, %37, %38) <{loop_inclusive}> ({
                ^bb0(%arg18: i32):
                  "llvm.store"(%arg18, %arg13) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
                  %39 = "llvm.load"(%arg14) <{ordering = 0 : i64}> : (!llvm.ptr) -> f64
                  %40 = "llvm.fadd"(%39, %36) <{fastmathFlags = #llvm.fastmath<contract>}> : (f64, f64) -> f64
                  "llvm.store"(%40, %arg14) <{ordering = 0 : i64}> : (f64, !llvm.ptr) -> ()
                  %41 = "llvm.load"(%arg15) <{ordering = 0 : i64}> : (!llvm.ptr) -> f64
                  %42 = "llvm.fadd"(%41, %36) <{fastmathFlags = #llvm.fastmath<contract>}> : (f64, f64) -> f64
                  "llvm.store"(%42, %arg15) <{ordering = 0 : i64}> : (f64, !llvm.ptr) -> ()
                  %43 = "llvm.load"(%arg16) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
                  %44 = "llvm.fadd"(%43, %35) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
                  "llvm.store"(%44, %arg16) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
                  %45 = "llvm.load"(%arg17) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
                  %46 = "llvm.fadd"(%45, %35) <{fastmathFlags = #llvm.fastmath<contract>}> : (f32, f32) -> f32
                  "llvm.store"(%46, %arg17) <{ordering = 0 : i64}> : (f32, !llvm.ptr) -> ()
                  "omp.yield"() : () -> ()
                }) : (i32, i32, i32) -> ()
              }) {omp.composite} : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
            }) {omp.composite} : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
          }) {omp.composite} : () -> ()
          "omp.terminator"() : () -> ()
        }) {omp.composite} : () -> ()
        "omp.terminator"() : () -> ()
      }) {omp.combined} : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) {omp.combined} : (!llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.bindc_name = "reduction", omp.declare_target = #omp.declaretarget<device_type = (host), capture_clause = (to)>} : () -> ()
}) {dlti.dl_spec = #dlti.dl_spec<"dlti.alloca_memory_space" = 5 : ui32>, llvm.data_layout = "e-p:64:64-p1:64:64-p2:32:32-p3:32:32-p4:64:64-p5:32:32-p6:32:32-p7:160:256:256:32-p8:128:128:128:48-i64:64-v16:16-v24:32-v32:32-v48:64-v96:128-v192:256-v256:256-v512:512-v1024:1024-v2048:2048-n32:64-S32-A5-G1-ni:7:8", llvm.target_triple = "amdgcn-amd-amdhsa", omp.is_gpu = true, omp.is_target_device = true} : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify omp_rule_cover_4 {
            input: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFtestEi_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "_QFtestEarg_firstprivate_i32", type = i32}> ({
  ^bb0(%arg11: !llvm.ptr, %arg12: !llvm.ptr):
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "llvm.call"(%arg11, %arg12) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_init, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 2, 0>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "omp.yield"(%arg12) : (!llvm.ptr) -> ()
  }, {
  ^bb0(%arg9: !llvm.ptr, %arg10: !llvm.ptr):
    "llvm.call"(%arg9, %arg10) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_copy, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 2, 0>}> : (!llvm.ptr, !llvm.ptr) -> ()
    "omp.yield"(%arg10) : (!llvm.ptr) -> ()
  }, {
  ^bb0(%arg8: !llvm.ptr):
    "llvm.call"(%arg8) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_dealloc, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
    "omp.yield"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "arg", llvm.noalias, llvm.nocapture}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPtest", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr):
    %4 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %5 = "llvm.mlir.constant"() <{value = 100 : i32}> : () -> i32
    %6 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %7 = "llvm.alloca"(%6) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    "omp.taskloop.context"(%arg4, %7) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 2, 0>, private_syms = [@_QFtestEarg_firstprivate_i32, @_QFtestEi_private_i32]}> ({
    ^bb0(%arg5: !llvm.ptr, %arg6: !llvm.ptr):
      "omp.taskloop.wrapper"() ({
        "omp.loop_nest"(%4, %5, %4) <{loop_inclusive}> ({
        ^bb0(%arg7: i32):
          "llvm.store"(%arg7, %arg6) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
          "llvm.call"(%arg5) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QPbefore, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
          "omp.cancellation_point"() <{cancel_directive = #omp<cancellationconstructtype taskgroup>}> : () -> ()
          "llvm.call"(%arg5) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QPafter, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
          "omp.yield"() : () -> ()
        }) : (i32, i32, i32) -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) {omp.combined} : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{fir.bindc_name = "arg", llvm.noalias, llvm.nocapture}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPtest2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 100 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %3 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      "omp.taskloop.context"(%arg0, %3) <{nogroup, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 2, 0>, private_syms = [@_QFtestEarg_firstprivate_i32, @_QFtestEi_private_i32]}> ({
      ^bb0(%arg1: !llvm.ptr, %arg2: !llvm.ptr):
        "omp.taskloop.wrapper"() ({
          "omp.loop_nest"(%0, %1, %0) <{loop_inclusive}> ({
          ^bb0(%arg3: i32):
            "llvm.store"(%arg3, %arg2) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
            "llvm.call"(%arg1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QPbefore, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
            "omp.cancellation_point"() <{cancel_directive = #omp<cancellationconstructtype taskgroup>}> : () -> ()
            "llvm.call"(%arg1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @_QPafter, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
            "omp.yield"() : () -> ()
          }) : (i32, i32, i32) -> ()
        }) : () -> ()
        "omp.terminator"() : () -> ()
      }) {omp.combined} : (!llvm.ptr, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPbefore", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPafter", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "_init", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "_copy", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_dealloc", sym_visibility = "private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify omp_rule_cover_5 {
            input: r#""builtin.module"() ({
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "omp.declare_mapper"() <{sym_name = "my_mapper", type = !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)>}> ({
  ^bb0(%arg2: !llvm.ptr):
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %4 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %5 = "llvm.getelementptr"(%arg2) <{elem_type = !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, 0>}> : (!llvm.ptr) -> !llvm.ptr
    %6 = "omp.map.info"(%5) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "var%data", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %7 = "omp.map.info"(%arg2, %6) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, members_index = [[0]], name = "var", operandSegmentSizes = array<i32: 1, 0, 1, 0>, partial_map = true, var_ptr_type = !llvm.struct<"_QFdeclare_mapperTmy_type", (i32)>}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "omp.declare_mapper.info"(%7, %6) <{operandSegmentSizes = array<i32: 2, 0>}> : (!llvm.ptr, !llvm.ptr) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "omp_dist_schedule"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1024 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 16 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 8 : i32}> : () -> i32
    "omp.teams"(%3, %2) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 1>}> ({
      "omp.distribute"(%1) <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 1, 0>}> ({
        "omp.loop_nest"(%0, %arg0, %0) <{loop_inclusive}> ({
        ^bb0(%arg1: i32):
          "omp.terminator"() : () -> ()
        }) : (i32, i32, i32) -> ()
      }) : (i32) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        accept omp_rule_cover_6 {
            input: r#"llvm.func @omp_ordered(%arg0 : i32, %arg1 : i32, %arg2 : i32, %arg3 : i64,
    %arg4: i64, %arg5: i64, %arg6: i64) -> () {

  omp.ordered.region {
  }

  omp.wsloop ordered(0) {
    omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
      omp.ordered.region  {
        omp.terminator
      }
      omp.yield
    }
  }

  omp.wsloop ordered(1) {
    omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
      omp.ordered depend_type(dependsink) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}

      omp.ordered depend_type(dependsource) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}

      omp.yield
    }
  }

  omp.wsloop ordered(2) {
    omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
      omp.ordered depend_type(dependsink) depend_vec(%arg3, %arg4, %arg5, %arg6 : i64, i64, i64, i64) {doacross_num_loops = 2 : i64}

      omp.ordered depend_type(dependsource) depend_vec(%arg3, %arg4 : i64, i64) {doacross_num_loops = 2 : i64}

      omp.yield
    }
  }

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_ordered(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i64, %arg4: i64, %arg5: i64, %arg6: i64) {
    omp.ordered.region {
    }
    omp.wsloop ordered(0) {
      omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.ordered.region {
          omp.terminator
        }
        omp.yield
      }
    }
    omp.wsloop ordered(1) {
      omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.ordered depend_type(dependsink) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}
        omp.ordered depend_type(dependsource) depend_vec(%arg3 : i64) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    omp.wsloop ordered(2) {
      omp.loop_nest (%arg7) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.ordered depend_type(dependsink) depend_vec(%arg3, %arg4, %arg5, %arg6 : i64, i64, i64, i64) {doacross_num_loops = 2 : i64}
        omp.ordered depend_type(dependsource) depend_vec(%arg3, %arg4 : i64, i64) {doacross_num_loops = 2 : i64}
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i64, i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "omp_ordered", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i64, %arg4: i64, %arg5: i64, %arg6: i64):
    "omp.ordered.region"() ({
    }) : () -> ()
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 0 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg9: i32):
        "omp.ordered.region"() ({
          "omp.terminator"() : () -> ()
        }) : () -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg8: i32):
        "omp.ordered"(%arg3) <{doacross_depend_type = #omp<clause_depend(dependsink)>, doacross_num_loops = 1 : i64}> : (i64) -> ()
        "omp.ordered"(%arg3) <{doacross_depend_type = #omp<clause_depend(dependsource)>, doacross_num_loops = 1 : i64}> : (i64) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 2 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg7: i32):
        "omp.ordered"(%arg3, %arg4, %arg5, %arg6) <{doacross_depend_type = #omp<clause_depend(dependsink)>, doacross_num_loops = 2 : i64}> : (i64, i64, i64, i64) -> ()
        "omp.ordered"(%arg3, %arg4) <{doacross_depend_type = #omp<clause_depend(dependsource)>, doacross_num_loops = 2 : i64}> : (i64, i64) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept omp_dialect_cover_28 {
            input: r#"omp.declare_reduction @add_f32 : f32 init {
^bb0(%arg: f32):
  %0 = llvm.mlir.constant(0.0 : f32) : f32
  omp.yield (%0 : f32)
} combiner {
^bb1(%arg0: f32, %arg1: f32):
  %1 = llvm.fadd %arg0, %arg1 : f32
  omp.yield (%1 : f32)
}

func.func @f(%lb: index, %ub: index, %step: index, %p: !llvm.ptr) {
  omp.wsloop reduction(mod: inscan, @add_f32 %p -> %prv : !llvm.ptr) {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.scan inclusive(%prv : !llvm.ptr)
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  omp.declare_reduction @add_f32 : f32 init {
  ^bb0(%arg0: f32):
    %0 = llvm.mlir.constant(0.000000e+00 : f32) : f32
    omp.yield(%0 : f32)
  } combiner {
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = llvm.fadd %arg0, %arg1 : f32
    omp.yield(%0 : f32)
  }
  func.func @f(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    omp.wsloop reduction(mod: inscan, @add_f32 %arg3 -> %arg4 : !llvm.ptr) {
      omp.loop_nest (%arg5) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.scan inclusive(%arg4 : !llvm.ptr)
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_f32", type = f32}> ({
  }, {
  ^bb0(%arg8: f32):
    %1 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "omp.yield"(%1) : (f32) -> ()
  }, {
  ^bb0(%arg6: f32, %arg7: f32):
    %0 = "llvm.fadd"(%arg6, %arg7) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    "omp.yield"(%0) : (f32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index, !llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr):
    "omp.wsloop"(%arg3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0>, reduction_byref = array<i1: false>, reduction_mod = #omp<reduction_modifier(inscan)>, reduction_syms = [@add_f32]}> ({
    ^bb0(%arg4: !llvm.ptr):
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.scan"(%arg4) <{operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
