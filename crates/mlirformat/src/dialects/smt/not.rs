#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.not`: a boolean negation
///
/// This operation performs a boolean negation. The semantics are equivalent to
/// the 'not' operator in the
/// [Core theory](https://smtlib.cs.uiowa.edu/Theories/Core.smt2) of the SMT-LIB
/// Standard 2.7.
#[mlir::op(
    "smt.not",
    format = "$input attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "input" = Tp::Dialect("smt.bool"),
        "result" = Tp::Dialect("smt.bool")
    )
)]
pub struct NotOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[dtype(is = "!smt.bool")]
    pub input_ty: Type<'a>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept not_upstream {
            input: r#"smt.solver () : () -> () {
  %true = smt.constant true
  %false = smt.constant false
  %0 = smt.not %true
  %1 = smt.and %0, %true, %false
  %2 = smt.or %1, %0, %true
  %3 = smt.xor %0, %2
  %4 = smt.implies %3, %false
  %5 = smt.implies %4, %true
  smt.assert %5

  smt.check sat {} unknown {} unsat {}
}


// Constant array
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %true = smt.constant true
    %false = smt.constant false
    %0 = smt.not %true
    %1 = smt.and %0, %true, %false
    %2 = smt.or %1, %0, %true
    %3 = smt.xor %0, %2
    %4 = smt.implies %3, %false
    %5 = smt.implies %4, %true
    smt.assert %5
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
    %1 = "smt.constant"() <{value = false}> : () -> !smt.bool
    %2 = "smt.not"(%0) : (!smt.bool) -> !smt.bool
    %3 = "smt.and"(%2, %0, %1) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %4 = "smt.or"(%3, %2, %0) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %5 = "smt.xor"(%2, %4) : (!smt.bool, !smt.bool) -> !smt.bool
    %6 = "smt.implies"(%5, %1) : (!smt.bool, !smt.bool) -> !smt.bool
    %7 = "smt.implies"(%6, %0) : (!smt.bool, !smt.bool) -> !smt.bool
    "smt.assert"(%7) : (!smt.bool) -> ()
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
