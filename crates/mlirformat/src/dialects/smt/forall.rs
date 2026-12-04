#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.forall`: forall quantifier
///
/// This operation represents the forall quantifier as described in the
/// [SMT-LIB 2.7 standard](https://smt-lib.org/papers/smt-lib-reference-v2.7-r2025-02-05.pdf).
/// It is part of the language itself rather than a theory or logic.
///
/// The operation specifies the name prefixes (as an optional attribute) and
/// types (as the types of the block arguments of the regions) of bound
/// variables that may be used in the 'body' of the operation. If a 'patterns'
/// region is specified, the block arguments must match the ones of the 'body'
/// region and (other than there) must be used at least once in the 'patterns'
/// region. It may also not contain any operations that bind variables, such as
/// quantifiers. While the 'body' region must always yield exactly one
/// `!smt.bool`-typed value, the 'patterns' region can yield an arbitrary number
/// (but at least one) of SMT values.
///
/// The bound variables can be any SMT type except of functions, since SMT only
/// supports first-order logic.
///
/// The 'no_patterns' attribute is only allowed when no 'patterns' region is
/// specified and forbids the solver to generate and use patterns for this
/// quantifier.
///
/// The 'weight' attribute indicates the importance of this quantifier being
/// instantiated compared to other quantifiers that may be present. The default
/// value is zero.
///
/// Both the 'no_patterns' and 'weight' attributes are annotations to the
/// quantifiers body term. Annotations and attributes are described in the
/// standard in sections 3.4, and 3.6 (specifically 3.6.5). SMT-LIB allows
/// adding custom attributes to provide solvers with additional metadata, e.g.,
/// hints such as above mentioned attributes. They are not part of the standard
/// themselves, but supported by common SMT solvers (e.g., Z3).
#[mlir::op(
    "smt.forall",
    format = "($boundVarNames^)? (`no_pattern` $noPattern^)? (`weight` $weight^)? attr-dict-with-keyword $body (`patterns` $patterns^)?",
    results(result),
    traits(
        ConditionallySpeculatable,
        HasRecursiveMemoryEffects,
        RecursivelySpeculatableImplTrait,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    ),
    ods(
        "weight" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "noPattern" = C::Unit
    ),
    types("result" = Tp::Dialect("smt.bool"))
)]
pub struct ForallOp<'a> {
    #[attr(int = "i32", default = "0")]
    pub weight: Option<Attribute<'a>>,
    #[attr(name = "noPattern")]
    pub no_pattern: bool,
    #[attr(name = "boundVarNames")]
    pub bound_var_names: Option<Attribute<'a>>,
    pub body: RegionId,
    pub patterns: Vec<RegionId>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept forall_upstream {
            input: r#"smt.solver () : () -> () {
  %1 = smt.forall ["a"] {
  ^bb0(%arg2: !smt.int):
    %c2_1 = smt.int.constant 2
    %2 = smt.int.mul %arg2, %c2_1

    %3 = smt.exists {
    ^bb0(%arg1: !smt.int):
      %c2 = smt.int.constant 2
      %4 = smt.int.mul %c2, %arg1
      %5 = smt.eq %4, %2 : !smt.int
      smt.yield %5 : !smt.bool
    }

    smt.yield %3 : !smt.bool
  }
  smt.assert %1

  smt.check sat {} unknown {} unsat {}
}


// Push and pop
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %0 = smt.forall ["a"] {
    ^bb0(%arg0: !smt.int):
      %c2 = smt.int.constant 2
      %1 = smt.int.mul %arg0, %c2
      %2 = smt.exists {
      ^bb0(%arg1: !smt.int):
        %c2_0 = smt.int.constant 2
        %3 = smt.int.mul %c2_0, %arg1
        %4 = smt.eq %3, %1 : !smt.int
        smt.yield %4 : !smt.bool
      }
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
    %0 = "smt.forall"() <{boundVarNames = ["a"], weight = 0 : i32}> ({
    ^bb0(%arg0: !smt.int):
      %1 = "smt.int.constant"() <{value = 2 : ui4}> : () -> !smt.int
      %2 = "smt.int.mul"(%arg0, %1) : (!smt.int, !smt.int) -> !smt.int
      %3 = "smt.exists"() <{weight = 0 : i32}> ({
      ^bb0(%arg1: !smt.int):
        %4 = "smt.int.constant"() <{value = 2 : ui4}> : () -> !smt.int
        %5 = "smt.int.mul"(%4, %arg1) : (!smt.int, !smt.int) -> !smt.int
        %6 = "smt.eq"(%5, %2) : (!smt.int, !smt.int) -> !smt.bool
        "smt.yield"(%6) : (!smt.bool) -> ()
      }) : () -> !smt.bool
      "smt.yield"(%3) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    "smt.assert"(%0) : (!smt.bool) -> ()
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
        accept forall_cover_0 {
            input: r#"func.func @quantifiers() {
  %0 = smt.forall ["a", "b"] weight 2 attributes {smt.some_attr} {
  ^bb0(%arg2: !smt.bool, %arg3: !smt.bool):
    %1 = smt.eq %arg2, %arg3 : !smt.bool
    smt.yield %1 : !smt.bool
  } patterns {
  ^bb0(%arg2: !smt.bool, %arg3: !smt.bool):
    smt.yield %arg2, %arg3 : !smt.bool, !smt.bool
  }, {
  ^bb0(%arg2: !smt.bool, %arg3: !smt.bool):
    smt.yield %arg2, %arg3 : !smt.bool, !smt.bool
  }

  %1 = smt.forall ["a", "b"] no_pattern attributes {smt.some_attr} {
  ^bb0(%arg2: !smt.bool, %arg3: !smt.bool):
    %2 = smt.eq %arg2, %arg3 : !smt.bool
    smt.yield %2 : !smt.bool
  }

  %2 = smt.forall {
    %3 = smt.constant true
    smt.yield %3 : !smt.bool
  }

  %3 = smt.exists ["a", "b"] weight 2 attributes {smt.some_attr} {
  ^bb0(%arg2: !smt.bool, %arg3: !smt.bool):
    %4 = smt.eq %arg2, %arg3 : !smt.bool
    smt.yield %4 : !smt.bool {smt.some_attr}
  } patterns {
  ^bb0(%arg2: !smt.bool, %arg3: !smt.bool):
    smt.yield %arg2, %arg3 : !smt.bool, !smt.bool
  }, {
  ^bb0(%arg2: !smt.bool, %arg3: !smt.bool):
    smt.yield %arg2, %arg3 : !smt.bool, !smt.bool
  }

  %4 = smt.exists no_pattern attributes {smt.some_attr} {
  ^bb0(%arg2: !smt.bool, %arg3: !smt.bool):
    %5 = smt.eq %arg2, %arg3 : !smt.bool
    smt.yield %5 : !smt.bool {smt.some_attr}
  }

  %5 = smt.exists [] {
    %6 = smt.constant true
    smt.yield %6 : !smt.bool
  }

  return
}
"#,
            custom: r#"module {
  func.func @quantifiers() {
    %0 = smt.forall ["a", "b"] weight 2 attributes {smt.some_attr} {
    ^bb0(%arg0: !smt.bool, %arg1: !smt.bool):
      %6 = smt.eq %arg0, %arg1 : !smt.bool
      smt.yield %6 : !smt.bool
    } patterns {
    ^bb0(%arg0: !smt.bool, %arg1: !smt.bool):
      smt.yield %arg0, %arg1 : !smt.bool, !smt.bool
    }, {
    ^bb0(%arg0: !smt.bool, %arg1: !smt.bool):
      smt.yield %arg0, %arg1 : !smt.bool, !smt.bool
    }
    %1 = smt.forall ["a", "b"] no_pattern attributes {smt.some_attr} {
    ^bb0(%arg0: !smt.bool, %arg1: !smt.bool):
      %6 = smt.eq %arg0, %arg1 : !smt.bool
      smt.yield %6 : !smt.bool
    }
    %2 = smt.forall {
      %true = smt.constant true
      smt.yield %true : !smt.bool
    }
    %3 = smt.exists ["a", "b"] weight 2 attributes {smt.some_attr} {
    ^bb0(%arg0: !smt.bool, %arg1: !smt.bool):
      %6 = smt.eq %arg0, %arg1 : !smt.bool
      smt.yield %6 : !smt.bool {smt.some_attr}
    } patterns {
    ^bb0(%arg0: !smt.bool, %arg1: !smt.bool):
      smt.yield %arg0, %arg1 : !smt.bool, !smt.bool
    }, {
    ^bb0(%arg0: !smt.bool, %arg1: !smt.bool):
      smt.yield %arg0, %arg1 : !smt.bool, !smt.bool
    }
    %4 = smt.exists no_pattern attributes {smt.some_attr} {
    ^bb0(%arg0: !smt.bool, %arg1: !smt.bool):
      %6 = smt.eq %arg0, %arg1 : !smt.bool
      smt.yield %6 : !smt.bool {smt.some_attr}
    }
    %5 = smt.exists [] {
      %true = smt.constant true
      smt.yield %true : !smt.bool
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "quantifiers"}> ({
    %0 = "smt.forall"() <{boundVarNames = ["a", "b"], weight = 2 : i32}> ({
    ^bb0(%arg14: !smt.bool, %arg15: !smt.bool):
      %11 = "smt.eq"(%arg14, %arg15) : (!smt.bool, !smt.bool) -> !smt.bool
      "smt.yield"(%11) : (!smt.bool) -> ()
    }, {
    ^bb0(%arg12: !smt.bool, %arg13: !smt.bool):
      "smt.yield"(%arg12, %arg13) : (!smt.bool, !smt.bool) -> ()
    }, {
    ^bb0(%arg10: !smt.bool, %arg11: !smt.bool):
      "smt.yield"(%arg10, %arg11) : (!smt.bool, !smt.bool) -> ()
    }) {smt.some_attr} : () -> !smt.bool
    %1 = "smt.forall"() <{boundVarNames = ["a", "b"], noPattern, weight = 0 : i32}> ({
    ^bb0(%arg8: !smt.bool, %arg9: !smt.bool):
      %10 = "smt.eq"(%arg8, %arg9) : (!smt.bool, !smt.bool) -> !smt.bool
      "smt.yield"(%10) : (!smt.bool) -> ()
    }) {smt.some_attr} : () -> !smt.bool
    %2 = "smt.forall"() <{weight = 0 : i32}> ({
      %9 = "smt.constant"() <{value = true}> : () -> !smt.bool
      "smt.yield"(%9) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    %3 = "smt.exists"() <{boundVarNames = ["a", "b"], weight = 2 : i32}> ({
    ^bb0(%arg6: !smt.bool, %arg7: !smt.bool):
      %8 = "smt.eq"(%arg6, %arg7) : (!smt.bool, !smt.bool) -> !smt.bool
      "smt.yield"(%8) {smt.some_attr} : (!smt.bool) -> ()
    }, {
    ^bb0(%arg4: !smt.bool, %arg5: !smt.bool):
      "smt.yield"(%arg4, %arg5) : (!smt.bool, !smt.bool) -> ()
    }, {
    ^bb0(%arg2: !smt.bool, %arg3: !smt.bool):
      "smt.yield"(%arg2, %arg3) : (!smt.bool, !smt.bool) -> ()
    }) {smt.some_attr} : () -> !smt.bool
    %4 = "smt.exists"() <{noPattern, weight = 0 : i32}> ({
    ^bb0(%arg0: !smt.bool, %arg1: !smt.bool):
      %7 = "smt.eq"(%arg0, %arg1) : (!smt.bool, !smt.bool) -> !smt.bool
      "smt.yield"(%7) {smt.some_attr} : (!smt.bool) -> ()
    }) {smt.some_attr} : () -> !smt.bool
    %5 = "smt.exists"() <{boundVarNames = [], weight = 0 : i32}> ({
      %6 = "smt.constant"() <{value = true}> : () -> !smt.bool
      "smt.yield"(%6) : (!smt.bool) -> ()
    }) : () -> !smt.bool
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
