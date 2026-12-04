#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.set_logic`: set the logic for the SMT solver
#[mlir::op(
    "smt.set_logic",
    format = "$logic attr-dict",
    traits(HasParent = [SolverOp]),
    ods("logic" = C::Str)
)]
pub struct SetLogicOp<'a> {
    pub logic: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept set_logic_upstream {
            input: r#"smt.solver () : () -> () {
  smt.set_logic "HORN"
  %c = smt.declare_fun : !smt.int
  %c4 = smt.int.constant 4
  %eq = smt.eq %c, %c4 : !smt.int
  smt.assert %eq
  smt.check sat {} unknown {} unsat {}
}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    smt.set_logic "HORN"
    %0 = smt.declare_fun : !smt.int
    %c4 = smt.int.constant 4
    %1 = smt.eq %0, %c4 : !smt.int
    smt.assert %1
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    "smt.set_logic"() <{logic = "HORN"}> : () -> ()
    %0 = "smt.declare_fun"() : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 4 : ui4}> : () -> !smt.int
    %2 = "smt.eq"(%0, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%2) : (!smt.bool) -> ()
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
