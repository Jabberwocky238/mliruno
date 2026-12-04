#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.yield`: Block termination operation
///
/// The `emitc.yield` terminates its parent EmitC op's region, optionally yielding
/// an SSA value. The semantics of how the values are yielded is defined by the
/// parent operation.
/// If `emitc.yield` has an operand, the operand must match the parent operation's
/// result. If the parent operation defines no values, then the `emitc.yield`
/// may be left out in the custom syntax and the builders will insert one
/// implicitly. Otherwise, it has to be present in the syntax to indicate which
/// value is yielded.
#[mlir::op(
    "emitc.yield",
    format = "attr-dict ($result^ `:` type($result))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [
            DoOp,
            crate::dialects::emitc::ExpressionOp,
            crate::dialects::emitc::ForOp,
            crate::dialects::emitc::IfOp,
            SwitchOp
        ],
        IsTerminator
    ),
    effects()
)]
pub struct YieldOp<'a> {
    #[slot(result_ty)]
    pub result: Vec<ValueId>,
    pub result_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"func.func @no_crash_emitc_switch_unsigned_condition() {
  %0 = "emitc.constant"() {value = 1 : ui32} : () -> ui32
  emitc.switch %0 : ui32
  case 2 {
    emitc.yield
  }
  default {
    emitc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_crash_emitc_switch_unsigned_condition() {
    %0 = "emitc.constant"() <{value = 1 : ui32}> : () -> ui32
    emitc.switch %0 : ui32 
    case 2 {
      yield
    }
    default {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_crash_emitc_switch_unsigned_condition"}> ({
    %0 = "emitc.constant"() <{value = 1 : ui32}> : () -> ui32
    "emitc.switch"(%0) <{cases = array<i64: 2>}> ({
      "emitc.yield"() : () -> ()
    }, {
      "emitc.yield"() : () -> ()
    }) : (ui32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_cover_0 {
            input: r#"func.func @no_nested_expression(%arg0: i32, %arg1: i32) -> i1 {
  %a = emitc.expression %arg0, %arg1 :(i32, i32) -> i1 {
    %b = emitc.cmp lt, %arg0, %arg1 :(i32, i32) -> i1
    emitc.yield %b : i1
  }
  return %a : i1
}
"#,
            custom: r#"module {
  func.func @no_nested_expression(%arg0: i32, %arg1: i32) -> i1 {
    %0 = emitc.expression %arg0, %arg1 : (i32, i32) -> i1 {
      %1 = cmp lt, %arg0, %arg1 : (i32, i32) -> i1
      yield %1 : i1
    }
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i1, sym_name = "no_nested_expression"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "emitc.expression"(%arg0, %arg1) ({
    ^bb0(%arg2: i32, %arg3: i32):
      %1 = "emitc.cmp"(%arg2, %arg3) <{predicate = 2 : i64}> : (i32, i32) -> i1
      "emitc.yield"(%1) : (i1) -> ()
    }) : (i32, i32) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
