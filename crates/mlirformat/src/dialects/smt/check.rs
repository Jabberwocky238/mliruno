#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.check`: check if the current set of assertions is satisfiable
///
/// This operation checks if all the assertions in the solver defined by the
/// nearest ancestor operation of type `smt.solver` are consistent. The outcome
/// an be 'satisfiable', 'unknown', or 'unsatisfiable' and the corresponding
/// region will be executed. It is the corresponding construct to the
/// `check-sat` in SMT-LIB.
///
/// Example:
/// ```mlir
/// %0 = smt.check sat {
///   %c1_i32 = arith.constant 1 : i32
///   smt.yield %c1_i32 : i32
/// } unknown {
///   %c0_i32 = arith.constant 0 : i32
///   smt.yield %c0_i32 : i32
/// } unsat {
///   %c-1_i32 = arith.constant -1 : i32
///   smt.yield %c-1_i32 : i32
/// } -> i32
/// ```
#[mlir::op("smt.check", format = "attr-dict `sat` $satRegion `unknown` $unknownRegion `unsat` $unsatRegion (`->` qualified(type($results))^)?", results(results), traits(NoRegionArguments, SingleBlock, SingleBlockImplicitTerminator = YieldOp))]
pub struct CheckOp<'a> {
    #[region(name = "satRegion")]
    pub sat_region: RegionId,
    #[region(name = "unknownRegion")]
    pub unknown_region: RegionId,
    #[region(name = "unsatRegion")]
    pub unsat_region: RegionId,
    pub results: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept check_doc {
            input: r#"%0 = smt.check sat {
  %c1_i32 = arith.constant 1 : i32
  smt.yield %c1_i32 : i32
} unknown {
  %c0_i32 = arith.constant 0 : i32
  smt.yield %c0_i32 : i32
} unsat {
  %c-1_i32 = arith.constant -1 : i32
  smt.yield %c-1_i32 : i32
} -> i32
"#,
            custom: r#"module {
  %0 = smt.check sat {
    %c1_i32 = arith.constant 1 : i32
    smt.yield %c1_i32 : i32
  } unknown {
    %c0_i32 = arith.constant 0 : i32
    smt.yield %c0_i32 : i32
  } unsat {
    %c-1_i32 = arith.constant -1 : i32
    smt.yield %c-1_i32 : i32
  } -> i32
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "smt.check"() ({
    %3 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    "smt.yield"(%3) : (i32) -> ()
  }, {
    %2 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "smt.yield"(%2) : (i32) -> ()
  }, {
    %1 = "arith.constant"() <{value = -1 : i32}> : () -> i32
    "smt.yield"(%1) : (i32) -> ()
  }) : () -> i32
}) : () -> ()

"#,
        }
    }
}
