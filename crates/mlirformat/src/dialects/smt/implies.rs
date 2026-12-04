#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.implies`: boolean implication
///
/// This operation performs a boolean implication. The semantics are equivalent
/// to the '=>' operator in the
/// [Core theory](https://smtlib.cs.uiowa.edu/Theories/Core.smt2) of the SMT-LIB
/// Standard 2.7.
#[mlir::op(
    "smt.implies",
    format = "$lhs `,` $rhs attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "lhs" = Tp::Dialect("smt.bool"),
        "rhs" = Tp::Dialect("smt.bool"),
        "result" = Tp::Dialect("smt.bool")
    )
)]
pub struct ImpliesOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[dtype(is = "!smt.bool")]
    pub lhs_ty: Type<'a>,
    #[dtype(is = "!smt.bool")]
    pub rhs_ty: Type<'a>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept implies_upstream {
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
