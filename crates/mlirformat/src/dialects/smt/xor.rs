#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.xor`: a boolean exclusive OR
///
/// This operation performs a boolean exclusive OR.
/// The semantics are equivalent to the 'xor' operator in the
/// [Core theory](https://smtlib.cs.uiowa.edu/Theories/Core.smt2).
/// of the SMT-LIB Standard 2.7.
///
/// It supports a variadic number of operands, but requires at least two.
/// This is because the operator is annotated with the `:left-assoc` attribute
/// which means that `op a b c` is equivalent to `(op (op a b) c)`.
#[mlir::op(
    "smt.xor",
    format = "$inputs attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "inputs" = Tp::Dialect("smt.bool"),
        "result" = Tp::Dialect("smt.bool")
    )
)]
pub struct XOrOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[dtype(is = "!smt.bool")]
    pub inputs_ty: Type<'a>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept xor_upstream {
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
        accept xor_cover_0 {
            input: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.constant"() <{value = true}> : () -> !smt.bool
    %1 = "smt.constant"() <{value = false}> : () -> !smt.bool
    %2 = "smt.not"(%0) : (!smt.bool) -> !smt.bool
    %3 = "smt.and"(%2, %0, %1) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %4 = "smt.or"(%3, %2, %0) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %5 = "smt.xor"() : () -> !smt.bool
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
            custom: r#"module {
  smt.solver() : () -> () {
    %true = smt.constant true
    %false = smt.constant false
    %0 = smt.not %true
    %1 = smt.and %0, %true, %false
    %2 = smt.or %1, %0, %true
    %3 = smt.xor 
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
    %5 = "smt.xor"() : () -> !smt.bool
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
