//! The `scf` dialect, as upstream's `SCFOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::FunctionType;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::Type;
use crate::RegionId;
use crate::ValueId;
use crate::print::Printer;
use crate::Sep;
use crate::Signature;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::Str;

mod _syntax;
pub use _syntax::*;
mod condition;
pub use condition::*;
mod execute_region;
pub use execute_region::*;
mod r#for;
pub use r#for::*;
mod forall;
pub use forall::*;
mod forall_in_parallel;
pub use forall_in_parallel::*;
mod r#if;
pub use r#if::*;
mod index_switch;
pub use index_switch::*;
mod parallel;
pub use parallel::*;
mod reduce;
pub use reduce::*;
mod reduce_return;
pub use reduce_return::*;
mod r#while;
pub use r#while::*;
mod r#yield;
pub use r#yield::*;

/// The `scf` dialect.
#[mlir::dialect(
    "scf",
    ops = [
        ConditionOp<'a>,
        crate::dialects::scf::ExecuteRegion<'a>,
        crate::dialects::scf::For<'a>,
        ForallOp<'a>,
        crate::dialects::scf::If<'a>,
        InParallelOp<'a>,
        crate::dialects::scf::IndexSwitch<'a>,
        ParallelOp<'a>,
        ReduceOp<'a>,
        ReduceReturnOp<'a>,
        crate::dialects::scf::While<'a>,
        YieldOp<'a>
    ],
    interfaces = [
        ConditionallySpeculatable(
            For
        ),
        LoopLikeOpInterface(
            For,
            ForallOp,
            ParallelOp,
            While
        ),
        RegionBranchOpInterface(
            ExecuteRegion,
            For,
            If,
            IndexSwitch,
            While
        ),
        RegionBranchTerminatorOpInterface(
            ConditionOp,
            YieldOp
        )
    ]
)]
pub enum ScfDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scf_combined_0 {
            input: r#"func.func @if_yield(%arg0: i1) -> f32 {
  %0 = scf.if %arg0 -> f32 {
    %c0 = arith.constant 0.0 : f32
    %res = math.sqrt %c0 : f32
    scf.yield %res : f32
  } else {
    %c0 = arith.constant 1.0 : f32
    %res = math.exp %c0 : f32
    scf.yield %res : f32
  }
  return %0 : f32
}

func.func @while(%arg0: i32, %arg1: i32) -> i32 {
  %c2_i32 = arith.constant 2 : i32
  %0 = scf.while (%arg3 = %arg0) : (i32) -> (i32) {
    %1 = arith.cmpi slt, %arg3, %arg1 : i32
    scf.condition(%1) %arg3 : i32
  } do {
  ^bb0(%arg5: i32):
    %1 = arith.muli %arg5, %c2_i32 : i32
    scf.yield %1 : i32
  }
  return %0 : i32
}

func.func @for() {
  %lb = arith.constant 4 : index
  %ub = arith.constant 42 : index
  %step = arith.constant 2 : index
  %s0 = arith.constant 0.0 : f32
  %s1 = arith.constant 1.0 : f32
  %result:2 = scf.for %i0 = %lb to %ub step %step iter_args(%si = %s0, %sj = %s1) -> (f32, f32) {
    %sn = arith.addf %si, %si : f32
    scf.yield %sn, %sn: f32, f32
  }
  return
}
"#,
            custom: r#"module {
  func.func @if_yield(%arg0: i1) -> f32 {
    %0 = scf.if %arg0 -> (f32) {
      %cst = arith.constant 0.000000e+00 : f32
      %1 = math.sqrt %cst : f32
      scf.yield %1 : f32
    } else {
      %cst = arith.constant 1.000000e+00 : f32
      %1 = math.exp %cst : f32
      scf.yield %1 : f32
    }
    return %0 : f32
  }
  func.func @while(%arg0: i32, %arg1: i32) -> i32 {
    %c2_i32 = arith.constant 2 : i32
    %0 = scf.while (%arg2 = %arg0) : (i32) -> i32 {
      %1 = arith.cmpi slt, %arg2, %arg1 : i32
      scf.condition(%1) %arg2 : i32
    } do {
    ^bb0(%arg2: i32):
      %1 = arith.muli %arg2, %c2_i32 : i32
      scf.yield %1 : i32
    }
    return %0 : i32
  }
  func.func @for() {
    %c4 = arith.constant 4 : index
    %c42 = arith.constant 42 : index
    %c2 = arith.constant 2 : index
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant 1.000000e+00 : f32
    %0:2 = scf.for %arg0 = %c4 to %c42 step %c2 iter_args(%arg1 = %cst, %arg2 = %cst_0) -> (f32, f32) {
      %1 = arith.addf %arg1, %arg1 : f32
      scf.yield %1, %1 : f32, f32
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> f32, sym_name = "if_yield"}> ({
  ^bb0(%arg7: i1):
    %11 = "scf.if"(%arg7) ({
      %14 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %15 = "math.sqrt"(%14) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "scf.yield"(%15) : (f32) -> ()
    }, {
      %12 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %13 = "math.exp"(%12) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "scf.yield"(%13) : (f32) -> ()
    }) : (i1) -> f32
    "func.return"(%11) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "while"}> ({
  ^bb0(%arg3: i32, %arg4: i32):
    %7 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %8 = "scf.while"(%arg3) ({
    ^bb0(%arg6: i32):
      %10 = "arith.cmpi"(%arg6, %arg4) <{predicate = 2 : i64}> : (i32, i32) -> i1
      "scf.condition"(%10, %arg6) : (i1, i32) -> ()
    }, {
    ^bb0(%arg5: i32):
      %9 = "arith.muli"(%arg5, %7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "scf.yield"(%9) : (i32) -> ()
    }) : (i32) -> i32
    "func.return"(%8) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "for"}> ({
    %0 = "arith.constant"() <{value = 4 : index}> : () -> index
    %1 = "arith.constant"() <{value = 42 : index}> : () -> index
    %2 = "arith.constant"() <{value = 2 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %4 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %5:2 = "scf.for"(%0, %1, %2, %3, %4) ({
    ^bb0(%arg0: index, %arg1: f32, %arg2: f32):
      %6 = "arith.addf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "scf.yield"(%6, %6) : (f32, f32) -> ()
    }) : (index, index, index, f32, f32) -> (f32, f32)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scf_combined_1 {
            input: r#"func.func @scf_while_dead_iter_args() -> i32 {
  %c5 = arith.constant 5 : i32
  %result:2 = scf.while (%arg0 = %c5) : (i32) -> (i32, i32) {
    vector.print %arg0 : i32
    %cmp2 = arith.cmpi slt, %arg0, %c5 : i32
    scf.condition(%cmp2) %arg0, %arg0 : i32, i32
  } do {
  ^bb0(%arg1: i32, %arg2: i32):
    %x = scf.execute_region -> i32 {
      scf.yield %arg2 : i32
    }
    scf.yield %x : i32
  }
  return %result#0 : i32
}
"#,
            custom: r#"module {
  func.func @scf_while_dead_iter_args() -> i32 {
    %c5_i32 = arith.constant 5 : i32
    %0:2 = scf.while (%arg0 = %c5_i32) : (i32) -> (i32, i32) {
      vector.print %arg0 : i32
      %1 = arith.cmpi slt, %arg0, %c5_i32 : i32
      scf.condition(%1) %arg0, %arg0 : i32, i32
    } do {
    ^bb0(%arg0: i32, %arg1: i32):
      %1 = scf.execute_region -> i32 {
        scf.yield %arg1 : i32
      }
      scf.yield %1 : i32
    }
    return %0#0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "scf_while_dead_iter_args"}> ({
    %0 = "arith.constant"() <{value = 5 : i32}> : () -> i32
    %1:2 = "scf.while"(%0) ({
    ^bb0(%arg2: i32):
      "vector.print"(%arg2) <{punctuation = #vector.punctuation<newline>}> : (i32) -> ()
      %3 = "arith.cmpi"(%arg2, %0) <{predicate = 2 : i64}> : (i32, i32) -> i1
      "scf.condition"(%3, %arg2, %arg2) : (i1, i32, i32) -> ()
    }, {
    ^bb0(%arg0: i32, %arg1: i32):
      %2 = "scf.execute_region"() ({
        "scf.yield"(%arg1) : (i32) -> ()
      }) : () -> i32
      "scf.yield"(%2) : (i32) -> ()
    }) : (i32) -> (i32, i32)
    "func.return"(%1#0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scf_combined_2 {
            input: r#"func.func @parallel_if_store(%lb: index, %ub: index, %step: index, %cond: i1) -> i32 {
  %c5 = arith.constant 5 : i32
  %c7 = arith.constant 7 : i32
  %alloca = memref.alloca() : memref<i32>
  memref.store %c5, %alloca[] : memref<i32>
  scf.parallel (%i) = (%lb) to (%ub) step (%step) {
    scf.if %cond {
      memref.store %c7, %alloca[] : memref<i32>
      scf.yield
    }
    scf.reduce
  }
  %load = memref.load %alloca[] : memref<i32>
  return %load : i32
}
"#,
            custom: r#"module {
  func.func @parallel_if_store(%arg0: index, %arg1: index, %arg2: index, %arg3: i1) -> i32 {
    %c5_i32 = arith.constant 5 : i32
    %c7_i32 = arith.constant 7 : i32
    %alloca = memref.alloca() : memref<i32>
    memref.store %c5_i32, %alloca[] : memref<i32>
    scf.parallel (%arg4) = (%arg0) to (%arg1) step (%arg2) {
      scf.if %arg3 {
        memref.store %c7_i32, %alloca[] : memref<i32>
      }
      scf.reduce 
    }
    %0 = memref.load %alloca[] : memref<i32>
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, i1) -> i32, sym_name = "parallel_if_store"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: i1):
    %0 = "arith.constant"() <{value = 5 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %2 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%0, %2) : (i32, memref<i32>) -> ()
    "scf.parallel"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg4: index):
      "scf.if"(%arg3) ({
        "memref.store"(%1, %2) : (i32, memref<i32>) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "scf.reduce"() : () -> ()
    }) : (index, index, index) -> ()
    %3 = "memref.load"(%2) : (memref<i32>) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scf_dialect_cover_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>

func.func @for(%in: tensor<1024xf32, #SparseVector>,
               %lb: index, %ub: index, %step: index) -> tensor<1024xf32, #SparseVector> {
  %1 = scf.for %i = %lb to %ub step %step iter_args(%vin = %in)
     -> tensor<1024xf32, #SparseVector> {
    scf.yield %vin : tensor<1024xf32, #SparseVector>
  }
  return %1 : tensor<1024xf32, #SparseVector>
}

func.func @if(%t: tensor<1024xf32, #SparseVector>,
              %f: tensor<1024xf32, #SparseVector>,
              %c: i1) -> tensor<1024xf32, #SparseVector> {
  %1 = scf.if %c -> tensor<1024xf32, #SparseVector> {
    scf.yield %t : tensor<1024xf32, #SparseVector>
  } else {
    scf.yield %f : tensor<1024xf32, #SparseVector>
  }
  return %1 : tensor<1024xf32, #SparseVector>
}


func.func @while(%arg0: tensor<1024xf32, #SparseVector>, %c: i1) -> tensor<1024xf32, #SparseVector> {
  %0 = scf.while (%in = %arg0) : (tensor<1024xf32, #SparseVector>) -> tensor<1024xf32, #SparseVector> {
    scf.condition(%c) %in : tensor<1024xf32, #SparseVector>
  } do {
  ^bb0(%arg1: tensor<1024xf32, #SparseVector>):
    scf.yield %arg1 : tensor<1024xf32, #SparseVector>
  }
  return %0: tensor<1024xf32, #SparseVector>
}




func.func @index_switch(%pred: index, %a: tensor<5xf32, #SparseVector>,
                        %b: tensor<5xf32, #SparseVector>,
                        %c: tensor<5xf32, #SparseVector>) -> tensor<5xf32, #SparseVector> {
  %0 = scf.index_switch %pred -> tensor<5xf32, #SparseVector>
  case 1 {
    scf.yield %a : tensor<5xf32, #SparseVector>
  }
  case 2 {
    scf.yield %b : tensor<5xf32, #SparseVector>
  }
  default {
    scf.yield %c : tensor<5xf32, #SparseVector>
  }

  return %0 : tensor<5xf32, #SparseVector>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @for(%arg0: tensor<1024xf32, #sparse>, %arg1: index, %arg2: index, %arg3: index) -> tensor<1024xf32, #sparse> {
    %0 = scf.for %arg4 = %arg1 to %arg2 step %arg3 iter_args(%arg5 = %arg0) -> (tensor<1024xf32, #sparse>) {
      scf.yield %arg5 : tensor<1024xf32, #sparse>
    }
    return %0 : tensor<1024xf32, #sparse>
  }
  func.func @if(%arg0: tensor<1024xf32, #sparse>, %arg1: tensor<1024xf32, #sparse>, %arg2: i1) -> tensor<1024xf32, #sparse> {
    %0 = scf.if %arg2 -> (tensor<1024xf32, #sparse>) {
      scf.yield %arg0 : tensor<1024xf32, #sparse>
    } else {
      scf.yield %arg1 : tensor<1024xf32, #sparse>
    }
    return %0 : tensor<1024xf32, #sparse>
  }
  func.func @while(%arg0: tensor<1024xf32, #sparse>, %arg1: i1) -> tensor<1024xf32, #sparse> {
    %0 = scf.while (%arg2 = %arg0) : (tensor<1024xf32, #sparse>) -> tensor<1024xf32, #sparse> {
      scf.condition(%arg1) %arg2 : tensor<1024xf32, #sparse>
    } do {
    ^bb0(%arg2: tensor<1024xf32, #sparse>):
      scf.yield %arg2 : tensor<1024xf32, #sparse>
    }
    return %0 : tensor<1024xf32, #sparse>
  }
  func.func @index_switch(%arg0: index, %arg1: tensor<5xf32, #sparse>, %arg2: tensor<5xf32, #sparse>, %arg3: tensor<5xf32, #sparse>) -> tensor<5xf32, #sparse> {
    %0 = scf.index_switch %arg0 -> tensor<5xf32, #sparse> 
    case 1 {
      scf.yield %arg1 : tensor<5xf32, #sparse>
    }
    case 2 {
      scf.yield %arg2 : tensor<5xf32, #sparse>
    }
    default {
      scf.yield %arg3 : tensor<5xf32, #sparse>
    }
    return %0 : tensor<5xf32, #sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1024xf32, #sparse>, index, index, index) -> tensor<1024xf32, #sparse>, sym_name = "for"}> ({
  ^bb0(%arg11: tensor<1024xf32, #sparse>, %arg12: index, %arg13: index, %arg14: index):
    %3 = "scf.for"(%arg12, %arg13, %arg14, %arg11) ({
    ^bb0(%arg15: index, %arg16: tensor<1024xf32, #sparse>):
      "scf.yield"(%arg16) : (tensor<1024xf32, #sparse>) -> ()
    }) : (index, index, index, tensor<1024xf32, #sparse>) -> tensor<1024xf32, #sparse>
    "func.return"(%3) : (tensor<1024xf32, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1024xf32, #sparse>, tensor<1024xf32, #sparse>, i1) -> tensor<1024xf32, #sparse>, sym_name = "if"}> ({
  ^bb0(%arg8: tensor<1024xf32, #sparse>, %arg9: tensor<1024xf32, #sparse>, %arg10: i1):
    %2 = "scf.if"(%arg10) ({
      "scf.yield"(%arg8) : (tensor<1024xf32, #sparse>) -> ()
    }, {
      "scf.yield"(%arg9) : (tensor<1024xf32, #sparse>) -> ()
    }) : (i1) -> tensor<1024xf32, #sparse>
    "func.return"(%2) : (tensor<1024xf32, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1024xf32, #sparse>, i1) -> tensor<1024xf32, #sparse>, sym_name = "while"}> ({
  ^bb0(%arg4: tensor<1024xf32, #sparse>, %arg5: i1):
    %1 = "scf.while"(%arg4) ({
    ^bb0(%arg7: tensor<1024xf32, #sparse>):
      "scf.condition"(%arg5, %arg7) : (i1, tensor<1024xf32, #sparse>) -> ()
    }, {
    ^bb0(%arg6: tensor<1024xf32, #sparse>):
      "scf.yield"(%arg6) : (tensor<1024xf32, #sparse>) -> ()
    }) : (tensor<1024xf32, #sparse>) -> tensor<1024xf32, #sparse>
    "func.return"(%1) : (tensor<1024xf32, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, tensor<5xf32, #sparse>, tensor<5xf32, #sparse>, tensor<5xf32, #sparse>) -> tensor<5xf32, #sparse>, sym_name = "index_switch"}> ({
  ^bb0(%arg0: index, %arg1: tensor<5xf32, #sparse>, %arg2: tensor<5xf32, #sparse>, %arg3: tensor<5xf32, #sparse>):
    %0 = "scf.index_switch"(%arg0) <{cases = array<i64: 1, 2>}> ({
      "scf.yield"(%arg3) : (tensor<5xf32, #sparse>) -> ()
    }, {
      "scf.yield"(%arg1) : (tensor<5xf32, #sparse>) -> ()
    }, {
      "scf.yield"(%arg2) : (tensor<5xf32, #sparse>) -> ()
    }) : (index) -> tensor<5xf32, #sparse>
    "func.return"(%0) : (tensor<5xf32, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scf_dialect_cover_1 {
            input: r#"func.func private @callee()

func.func @foo(%lb: index, %ub: index, %step: index) {
  scf.for %i = %lb to %ub step %step {
    func.call @callee() : () -> ()
    scf.yield
  }
  scf.parallel (%i) = (%lb) to (%ub) step (%step) {
    func.call @callee() : () -> ()
    scf.reduce
  }
  scf.forall (%i) in (%ub) {
    func.call @callee() : () -> ()
  }
  return
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %matched = transform.structured.match interface{LoopLikeInterface} in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.debug.emit_remark_at %matched, "loop-like" : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func private @callee()
  func.func @foo(%arg0: index, %arg1: index, %arg2: index) {
    scf.for %arg3 = %arg0 to %arg1 step %arg2 {
      func.call @callee() : () -> ()
    }
    scf.parallel (%arg3) = (%arg0) to (%arg1) step (%arg2) {
      func.call @callee() : () -> ()
      scf.reduce 
    }
    scf.forall (%arg3) in (%arg1) {
      func.call @callee() : () -> ()
    }
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match interface{LoopLikeInterface} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.debug.emit_remark_at %0, "loop-like" : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "callee", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "foo"}> ({
  ^bb0(%arg1: index, %arg2: index, %arg3: index):
    "scf.for"(%arg1, %arg2, %arg3) ({
    ^bb0(%arg6: index):
      "func.call"() <{callee = @callee}> : () -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "scf.parallel"(%arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg5: index):
      "func.call"() <{callee = @callee}> : () -> ()
      "scf.reduce"() : () -> ()
    }) : (index, index, index) -> ()
    "scf.forall"(%arg2) <{operandSegmentSizes = array<i32: 0, 1, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg4: index):
      "func.call"() <{callee = @callee}> : () -> ()
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{interface = 2 : i32}> : (!transform.any_op) -> !transform.any_op
      "transform.debug.emit_remark_at"(%0) <{message = "loop-like"}> : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept scf_dialect_cover_2 {
            input: r#"func.func @reduction1(%arg0 : index, %arg1 : index, %arg2 : index,
                 %arg3 : index, %arg4 : index) {
  %step = arith.constant 1 : index
  %zero = arith.constant 0.0 : f32
  scf.parallel (%i0, %i1) = (%arg0, %arg1) to (%arg2, %arg3)
                            step (%arg4, %step) init (%zero) -> (f32) {
    %one = arith.constant 1.0 : f32
    scf.reduce(%one : f32) {
    ^bb0(%lhs : f32, %rhs: f32):
      %res = arith.addf %lhs, %rhs : f32
      scf.reduce.return %res : f32
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @reduction1(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index) {
    %c1 = arith.constant 1 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = scf.parallel (%arg5, %arg6) = (%arg0, %arg1) to (%arg2, %arg3) step (%arg4, %c1) init (%cst) -> f32 {
      %cst_0 = arith.constant 1.000000e+00 : f32
      scf.reduce(%cst_0 : f32) {
      ^bb0(%arg7: f32, %arg8: f32):
        %1 = arith.addf %arg7, %arg8 : f32
        scf.reduce.return %1 : f32
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, index, index) -> (), sym_name = "reduction1"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "scf.parallel"(%arg0, %arg1, %arg2, %arg3, %arg4, %0, %1) <{operandSegmentSizes = array<i32: 2, 2, 2, 1>}> ({
    ^bb0(%arg5: index, %arg6: index):
      %3 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "scf.reduce"(%3) ({
      ^bb0(%arg7: f32, %arg8: f32):
        %4 = "arith.addf"(%arg7, %arg8) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "scf.reduce.return"(%4) : (f32) -> ()
      }) : (f32) -> ()
    }) : (index, index, index, index, index, index, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify scf_rule_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> f32, sym_name = "if_yield"}> ({
  ^bb0(%arg7: i1):
    %11 = "scf.if"(%arg7) ({
      %14 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %15 = "math.sqrt"(%14) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    }, {
      %12 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %13 = "math.exp"(%12) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "scf.yield"(%13) : (f32) -> ()
    }) : (i1) -> f32
    "func.return"(%11) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "while"}> ({
  ^bb0(%arg3: i32, %arg4: i32):
    %7 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %8 = "scf.while"(%arg3) ({
    ^bb0(%arg6: i32):
      %10 = "arith.cmpi"(%arg6, %arg4) <{predicate = 2 : i64}> : (i32, i32) -> i1
      "scf.condition"(%10, %arg6) : (i1, i32) -> ()
    }, {
    ^bb0(%arg5: i32):
      %9 = "arith.muli"(%arg5, %7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "scf.yield"(%9) : (i32) -> ()
    }) : (i32) -> i32
    "func.return"(%8) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "for"}> ({
    %0 = "arith.constant"() <{value = 4 : index}> : () -> index
    %1 = "arith.constant"() <{value = 42 : index}> : () -> index
    %2 = "arith.constant"() <{value = 2 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %4 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %5:2 = "scf.for"(%0, %1, %2, %3, %4) ({
    ^bb0(%arg0: index, %arg1: f32, %arg2: f32):
      %6 = "arith.addf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "scf.yield"(%6, %6) : (f32, f32) -> ()
    }) : (index, index, index, f32, f32) -> (f32, f32)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %4 = "math.sqrt"(%3) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32"#,
        }
        reject_verify scf_rule_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> f32, sym_name = "if_yield"}> ({
  ^bb0(%arg7: i1):
    "scf.yield"(%15) : (f32) -> ()
    %11 = "scf.if"(%arg7) ({
      %14 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %15 = "math.sqrt"(%14) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    }, {
      %12 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %13 = "math.exp"(%12) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "scf.yield"(%13) : (f32) -> ()
    }) : (i1) -> f32
    "func.return"(%11) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "while"}> ({
  ^bb0(%arg3: i32, %arg4: i32):
    %7 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %8 = "scf.while"(%arg3) ({
    ^bb0(%arg6: i32):
      %10 = "arith.cmpi"(%arg6, %arg4) <{predicate = 2 : i64}> : (i32, i32) -> i1
      "scf.condition"(%10, %arg6) : (i1, i32) -> ()
    }, {
    ^bb0(%arg5: i32):
      %9 = "arith.muli"(%arg5, %7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "scf.yield"(%9) : (i32) -> ()
    }) : (i32) -> i32
    "func.return"(%8) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "for"}> ({
    %0 = "arith.constant"() <{value = 4 : index}> : () -> index
    %1 = "arith.constant"() <{value = 42 : index}> : () -> index
    %2 = "arith.constant"() <{value = 2 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %4 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %5:2 = "scf.for"(%0, %1, %2, %3, %4) ({
    ^bb0(%arg0: index, %arg1: f32, %arg2: f32):
      %6 = "arith.addf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "scf.yield"(%6, %6) : (f32, f32) -> ()
    }) : (index, index, index, f32, f32) -> (f32, f32)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'scf.yield' op expects parent op to be one of 'scf.execute_region, scf.for, scf.if, scf.index_switch, scf.while'"#,
        }
        reject_verify scf_rule_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> f32, sym_name = "if_yield"}> ({
  ^bb0(%arg7: i1):
    %11 = "scf.if"(%arg7) ({
      %14 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %15 = "math.sqrt"(%14) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "scf.yield"(%15) : (f32) -> ()
    }, {
      %12 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %13 = "math.exp"(%12) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "scf.yield"(%13) : (f32) -> ()
    }) : (i1) -> f32
    "func.return"(%11) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "while"}> ({
  ^bb0(%arg3: i32, %arg4: i32):
    %7 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %8 = "scf.while"(%arg3) ({
    ^bb0(%arg6: i32):
      %10 = "arith.cmpi"(%arg6, %arg4) <{predicate = 2 : i64}> : (i32, i32) -> i1
    }, {
    ^bb0(%arg5: i32):
      %9 = "arith.muli"(%arg5, %7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "scf.yield"(%9) : (i32) -> ()
    }) : (i32) -> i32
    "func.return"(%8) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "for"}> ({
    %0 = "arith.constant"() <{value = 4 : index}> : () -> index
    %1 = "arith.constant"() <{value = 42 : index}> : () -> index
    %2 = "arith.constant"() <{value = 2 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %4 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %5:2 = "scf.for"(%0, %1, %2, %3, %4) ({
    ^bb0(%arg0: index, %arg1: f32, %arg2: f32):
      %6 = "arith.addf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "scf.yield"(%6, %6) : (f32, f32) -> ()
    }) : (index, index, index, f32, f32) -> (f32, f32)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'scf.while' op expects the 'before' region to terminate with 'scf.condition'"#,
        }
        reject_verify scf_rule_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> f32, sym_name = "if_yield"}> ({
  ^bb0(%arg7: i1):
    %11 = "scf.if"(%arg7) ({
      %14 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      %15 = "math.sqrt"(%14) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "scf.yield"(%15) : (f32) -> ()
    }, {
      %12 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %13 = "math.exp"(%12) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "scf.yield"(%13) : (f32) -> ()
    }) : (i1) -> f32
    "func.return"(%11) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "while"}> ({
  ^bb0(%arg3: i32, %arg4: i32):
    %7 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    "scf.condition"(%10, %arg6) : (i1, i32) -> ()
    %8 = "scf.while"(%arg3) ({
    ^bb0(%arg6: i32):
      %10 = "arith.cmpi"(%arg6, %arg4) <{predicate = 2 : i64}> : (i32, i32) -> i1
    }, {
    ^bb0(%arg5: i32):
      %9 = "arith.muli"(%arg5, %7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "scf.yield"(%9) : (i32) -> ()
    }) : (i32) -> i32
    "func.return"(%8) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "for"}> ({
    %0 = "arith.constant"() <{value = 4 : index}> : () -> index
    %1 = "arith.constant"() <{value = 42 : index}> : () -> index
    %2 = "arith.constant"() <{value = 2 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %4 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %5:2 = "scf.for"(%0, %1, %2, %3, %4) ({
    ^bb0(%arg0: index, %arg1: f32, %arg2: f32):
      %6 = "arith.addf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "scf.yield"(%6, %6) : (f32, f32) -> ()
    }) : (index, index, index, f32, f32) -> (f32, f32)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'scf.condition' op expects parent op 'scf.while'"#,
        }
        reject_verify scf_rule_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, i1) -> i32, sym_name = "parallel_if_store"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: i1):
    %0 = "arith.constant"() <{value = 5 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %2 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%0, %2) : (i32, memref<i32>) -> ()
    "scf.parallel"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg4: index):
      "scf.if"(%arg3) ({
        "memref.store"(%1, %2) : (i32, memref<i32>) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
    }) : (index, index, index) -> ()
    %3 = "memref.load"(%2) : (memref<i32>) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'scf.parallel' op expects body to terminate with 'scf.reduce'"#,
        }
        reject_verify scf_rule_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, i1) -> i32, sym_name = "parallel_if_store"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: i1):
    %0 = "arith.constant"() <{value = 5 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %2 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%0, %2) : (i32, memref<i32>) -> ()
    "scf.reduce"() : () -> ()
    "scf.parallel"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg4: index):
      "scf.if"(%arg3) ({
        "memref.store"(%1, %2) : (i32, memref<i32>) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
    }) : (index, index, index) -> ()
    %3 = "memref.load"(%2) : (memref<i32>) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'scf.reduce' op expects parent op 'scf.parallel'"#,
        }
        reject_verify scf_rule_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, index, index) -> (), sym_name = "reduction1"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "scf.parallel"(%arg0, %arg1, %arg2, %arg3, %arg4, %0, %1) <{operandSegmentSizes = array<i32: 2, 2, 2, 1>}> ({
    ^bb0(%arg5: index, %arg6: index):
      %3 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "scf.reduce"(%3) ({
      ^bb0(%arg7: f32, %arg8: f32):
        %4 = "arith.addf"(%arg7, %arg8) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      }) : (f32) -> ()
    }) : (index, index, index, index, index, index, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %4 = "arith.addf"(%arg7, %arg8) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32"#,
        }
        accept scf_rule_cover_7 {
            input: r#"func.func @parallel_if_store(%lb: index, %ub: index, %step: index, %cond: i1) -> i32 {
  %c5 = arith.constant 5 : i32
  %c7 = arith.constant 7 : i32
  %alloca = memref.alloca() : memref<i32>
  memref.store %c5, %alloca[] : memref<i32>
  scf.parallel (%i) = (%lb) to (%ub) step (%step) {
    scf.if %cond {
      memref.store %c7, %alloca[] : memref<i32>
      scf.yield
    }
  }
  %load = memref.load %alloca[] : memref<i32>
  return %load : i32
}
"#,
            custom: r#"module {
  func.func @parallel_if_store(%arg0: index, %arg1: index, %arg2: index, %arg3: i1) -> i32 {
    %c5_i32 = arith.constant 5 : i32
    %c7_i32 = arith.constant 7 : i32
    %alloca = memref.alloca() : memref<i32>
    memref.store %c5_i32, %alloca[] : memref<i32>
    scf.parallel (%arg4) = (%arg0) to (%arg1) step (%arg2) {
      scf.if %arg3 {
        memref.store %c7_i32, %alloca[] : memref<i32>
      }
      scf.reduce 
    }
    %0 = memref.load %alloca[] : memref<i32>
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, i1) -> i32, sym_name = "parallel_if_store"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: i1):
    %0 = "arith.constant"() <{value = 5 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %2 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%0, %2) : (i32, memref<i32>) -> ()
    "scf.parallel"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg4: index):
      "scf.if"(%arg3) ({
        "memref.store"(%1, %2) : (i32, memref<i32>) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "scf.reduce"() : () -> ()
    }) : (index, index, index) -> ()
    %3 = "memref.load"(%2) : (memref<i32>) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
