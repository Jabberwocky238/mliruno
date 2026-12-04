#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.apply_func`: apply a function
///
/// This operation performs a function application as described in the
/// [SMT-LIB 2.7 standard](https://smt-lib.org/papers/smt-lib-reference-v2.7-r2025-02-05.pdf).
/// It is part of the language itself rather than a theory or logic.
#[mlir::op("smt.apply_func", format = "$func `(` $args `)` attr-dict `:` qualified(type($func))", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ApplyFuncOp<'a> {
    #[slot(func_ty)]
    pub func: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[dtype(strip = "smt.func")]
    pub func_ty: Type<'a>,
    #[dtype(domain = func_ty)]
    pub args_ty: Vec<Type<'a>>,
    #[dtype(el = func_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_func_upstream {
            input: r#"smt.solver () : () -> () {
  %0 = smt.declare_fun "b" : !smt.bv<32>
  %1 = smt.declare_fun : !smt.int
  %2 = smt.declare_fun : !smt.func<(!smt.int, !smt.bv<32>) !smt.bool>
  %3 = smt.apply_func %2(%1, %0) : !smt.func<(!smt.int, !smt.bv<32>) !smt.bool>
  smt.assert %3

  %4 = smt.declare_fun : !smt.sort<"uninterpreted">
  %5 = smt.declare_fun : !smt.sort<"other"[!smt.sort<"uninterpreted">]>
  %6 = smt.declare_fun : !smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>
  %7 = smt.apply_func %6(%5, %4) : !smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>
  smt.assert %7

  smt.check sat {} unknown {} unsat {}
}


// Big expression
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %b = smt.declare_fun "b" : !smt.bv<32>
    %0 = smt.declare_fun : !smt.int
    %1 = smt.declare_fun : !smt.func<(!smt.int, !smt.bv<32>) !smt.bool>
    %2 = smt.apply_func %1(%0, %b) : !smt.func<(!smt.int, !smt.bv<32>) !smt.bool>
    smt.assert %2
    %3 = smt.declare_fun : !smt.sort<"uninterpreted">
    %4 = smt.declare_fun : !smt.sort<"other"[!smt.sort<"uninterpreted">]>
    %5 = smt.declare_fun : !smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>
    %6 = smt.apply_func %5(%4, %3) : !smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>
    smt.assert %6
    smt.check sat {
    } unknown {
    } unsat {
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.declare_fun"() <{namePrefix = "b"}> : () -> !smt.bv<32>
    %1 = "smt.declare_fun"() : () -> !smt.int
    %2 = "smt.declare_fun"() : () -> !smt.func<(!smt.int, !smt.bv<32>) !smt.bool>
    %3 = "smt.apply_func"(%2, %1, %0) : (!smt.func<(!smt.int, !smt.bv<32>) !smt.bool>, !smt.int, !smt.bv<32>) -> !smt.bool
    "smt.assert"(%3) : (!smt.bool) -> ()
    %4 = "smt.declare_fun"() : () -> !smt.sort<"uninterpreted">
    %5 = "smt.declare_fun"() : () -> !smt.sort<"other"[!smt.sort<"uninterpreted">]>
    %6 = "smt.declare_fun"() : () -> !smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>
    %7 = "smt.apply_func"(%6, %5, %4) : (!smt.func<(!smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) !smt.bool>, !smt.sort<"other"[!smt.sort<"uninterpreted">]>, !smt.sort<"uninterpreted">) -> !smt.bool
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
