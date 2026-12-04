#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.yield`: terminator operation for various regions of SMT operations
#[mlir::op(
    "smt.yield",
    format = "($values^ `:` qualified(type($values)))? attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("values" = Tp::Not(&Tp::Token))
)]
pub struct YieldOp<'a> {
    #[slot(values_ty)]
    pub values: Vec<ValueId>,
    pub values_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_constraint_on_multiple_params_returning_computed_value(%arg0: !transform.any_op {transform.readonly}) {
    %param_a = transform.param.constant 4 -> !transform.param<i64>
    %param_b = transform.param.constant 32 -> !transform.param<i64>

    %divisor = transform.smt.constrain_params(%param_a, %param_b) : (!transform.param<i64>, !transform.param<i64>) -> (!transform.param<i64>) {
      ^bb0(%var_a: !smt.int, %var_b: !smt.int):
      %divisor = smt.int.div %var_b, %var_a
      %c0 = smt.int.constant 0
      %remainder = smt.int.mod %var_b, %var_a
      %eq = smt.eq %remainder, %c0 : !smt.int
      smt.assert %eq
      smt.yield %divisor : !smt.int
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @schedule_with_constraint_on_multiple_params_returning_computed_value(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.param.constant 4 : i64 -> !transform.param<i64>
    %1 = transform.param.constant 32 : i64 -> !transform.param<i64>
    %2 = transform.smt.constrain_params(%0, %1) : (!transform.param<i64>, !transform.param<i64>) -> !transform.param<i64> {
    ^bb0(%arg1: !smt.int, %arg2: !smt.int):
      %3 = smt.int.div %arg2, %arg1
      %c0 = smt.int.constant 0
      %4 = smt.int.mod %arg2, %arg1
      %5 = smt.eq %4, %c0 : !smt.int
      smt.assert %5
      smt.yield %3 : !smt.int
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "schedule_with_constraint_on_multiple_params_returning_computed_value"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.param.constant"() <{value = 4 : i64}> : () -> !transform.param<i64>
    %1 = "transform.param.constant"() <{value = 32 : i64}> : () -> !transform.param<i64>
    %2 = "transform.smt.constrain_params"(%0, %1) ({
    ^bb0(%arg1: !smt.int, %arg2: !smt.int):
      %3 = "smt.int.div"(%arg2, %arg1) : (!smt.int, !smt.int) -> !smt.int
      %4 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
      %5 = "smt.int.mod"(%arg2, %arg1) : (!smt.int, !smt.int) -> !smt.int
      %6 = "smt.eq"(%5, %4) : (!smt.int, !smt.int) -> !smt.bool
      "smt.assert"(%6) : (!smt.bool) -> ()
      "smt.yield"(%3) : (!smt.int) -> ()
    }) : (!transform.param<i64>, !transform.param<i64>) -> !transform.param<i64>
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept yield_cover_0 {
            input: r#"smt.solver () : () -> () {

  %true = smt.constant true

  %7 = smt.exists weight 2 {
    ^bb0(%arg2: !smt.int, %arg3: !smt.int):
    %4 = smt.eq %arg2, %arg3 : !smt.int
    %5 = smt.implies %4, %true
    smt.yield %5 : !smt.bool
  }
  smt.assert %7

  smt.check sat {} unknown {} unsat {}
}


// Quantifiers Attributes
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %true = smt.constant true
    %0 = smt.exists weight 2 {
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %1 = smt.eq %arg0, %arg1 : !smt.int
      %2 = smt.implies %1, %true
      smt.yield %2 : !smt.bool
    }
    smt.assert %0
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.constant"() <{value = true}> : () -> !smt.bool
    %1 = "smt.exists"() <{weight = 2 : i32}> ({
    ^bb0(%arg0: !smt.int, %arg1: !smt.int):
      %2 = "smt.eq"(%arg0, %arg1) : (!smt.int, !smt.int) -> !smt.bool
      %3 = "smt.implies"(%2, %0) : (!smt.bool, !smt.bool) -> !smt.bool
      "smt.yield"(%3) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    "smt.assert"(%1) : (!smt.bool) -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
