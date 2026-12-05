#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use mlircontext::{OpId, SSA};

// ---- from scf.gen.rs ----

/// `scf.condition`: loop continuation condition
///
/// This operation accepts the continuation (i.e., inverse of exit) condition
/// of the `scf.while` construct. If its first argument is true, the "after"
/// region of `scf.while` is executed, with the remaining arguments forwarded
/// to the entry block of the region. Otherwise, the loop terminates.
#[mlir::op(
    "scf.condition",
    format = "`(` $condition `)` attr-dict ($args^ `:` type($args))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [crate::dialects::scf::While],
        IsTerminator
    ),
    effects(),
    types(
        "condition" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "args" = Tp::Not(&Tp::Token)
    )
)]
pub struct ConditionOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[dtype(is = i1)]
    pub condition_ty: Type<'a>,
    pub args_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept condition_accept_0 {
            input: r#"#no_unroll = #llvm.loop_annotation<unroll = <disable = true>>
func.func @simple_while_loops_annotation(%arg0 : i1) {
  scf.while : () -> () {
    scf.condition(%arg0)
  } do {
    scf.yield
  } attributes {llvm.loop_annotation = #no_unroll}
  return
}
"#,
            custom: r#"#loop_unroll = #llvm.loop_unroll<disable = true>
#loop_annotation = #llvm.loop_annotation<unroll = #loop_unroll>
module {
  func.func @simple_while_loops_annotation(%arg0: i1) {
    scf.while : () -> () {
      scf.condition(%arg0)
    } do {
      scf.yield
    } attributes {llvm.loop_annotation = #loop_annotation}
    return
  }
}

"#,
            generic: r#"#loop_unroll = #llvm.loop_unroll<disable = true>
#loop_annotation = #llvm.loop_annotation<unroll = #loop_unroll>
"builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "simple_while_loops_annotation"}> ({
  ^bb0(%arg0: i1):
    "scf.while"() ({
      "scf.condition"(%arg0) : (i1) -> ()
    }, {
      "scf.yield"() : () -> ()
    }) {llvm.loop_annotation = #loop_annotation} : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept condition_accept_1 {
            input: r#"func.func @different_before_after_args() -> tensor<f32> {
  %true = arith.constant true
  %cst = arith.constant dense<0.0> : tensor<f32>
  %0 = scf.while (%arg4 = %true) : (i1) -> (tensor<f32>) {
    scf.condition(%true) %cst : tensor<f32>
  } do {
  ^bb0(%arg4: tensor<f32>):
    scf.yield %true : i1
  }
  return %0 : tensor<f32>
}
"#,
            custom: r#"module {
  func.func @different_before_after_args() -> tensor<f32> {
    %true = arith.constant true
    %cst = arith.constant dense<0.000000e+00> : tensor<f32>
    %0 = scf.while (%arg0 = %true) : (i1) -> tensor<f32> {
      scf.condition(%true) %cst : tensor<f32>
    } do {
    ^bb0(%arg0: tensor<f32>):
      scf.yield %true : i1
    }
    return %0 : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<f32>, sym_name = "different_before_after_args"}> ({
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<f32>}> : () -> tensor<f32>
    %2 = "scf.while"(%0) ({
    ^bb0(%arg1: i1):
      "scf.condition"(%0, %1) : (i1, tensor<f32>) -> ()
    }, {
    ^bb0(%arg0: tensor<f32>):
      "scf.yield"(%0) : (i1) -> ()
    }) : (i1) -> tensor<f32>
    "func.return"(%2) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept condition_accept_2 {
            input: r#"func.func private @use(i32)

func.func @while_load_after(%cond: i1) {
  %c5 = arith.constant 5 : i32
  %alloca = memref.alloca() : memref<i32>
  memref.store %c5, %alloca[] : memref<i32>
  scf.while : () -> () {
    scf.condition(%cond)
  } do {
    %load = memref.load %alloca[] : memref<i32>
    func.call @use(%load) : (i32) -> ()
    scf.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func private @use(i32)
  func.func @while_load_after(%arg0: i1) {
    %c5_i32 = arith.constant 5 : i32
    %alloca = memref.alloca() : memref<i32>
    memref.store %c5_i32, %alloca[] : memref<i32>
    scf.while : () -> () {
      scf.condition(%arg0)
    } do {
      %0 = memref.load %alloca[] : memref<i32>
      func.call @use(%0) : (i32) -> ()
      scf.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "use", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> (), sym_name = "while_load_after"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.constant"() <{value = 5 : i32}> : () -> i32
    %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%0, %1) : (i32, memref<i32>) -> ()
    "scf.while"() ({
      "scf.condition"(%arg0) : (i1) -> ()
    }, {
      %2 = "memref.load"(%1) : (memref<i32>) -> i32
      "func.call"(%2) <{callee = @use}> : (i32) -> ()
      "scf.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::RegionBranchTerminatorOpInterface<'a> for ConditionOp<'a> {
    /// Its operands after the condition
    fn get_mutable_successor_operands<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, _: crate::Succ) -> Vec<crate::Operand> {
        (1..ssa.operands(op).len()).map(|i| (op, i)).collect()
    }

    /// Of a constant condition, the `after` region when it holds, out of the loop otherwise
    fn get_successor_regions<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId, operands: &[Option<Attribute<'a>>]) -> Option<Vec<crate::Succ>> {
        match operands.first().and_then(crate::selector_of)? {
            1 => Some(alloc::vec![crate::Succ::Region(1)]),
            _ => Some(alloc::vec![crate::Succ::Parent]),
        }
    }
}
