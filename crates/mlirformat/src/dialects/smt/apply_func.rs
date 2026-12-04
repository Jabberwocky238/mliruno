#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.apply_func`: apply a function
///
/// This operation performs a function application as described in the
/// [SMT-LIB 2.7 standard](https://smt-lib.org/papers/smt-lib-reference-v2.7-r2025-02-05.pdf).
/// It is part of the language itself rather than a theory or logic.
#[mlir::op(
    "smt.apply_func",
    format = "$func `(` $args `)` attr-dict `:` qualified(type($func))",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("func" = Tp::Dialect("smt.func"))
)]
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
        accept apply_func_cover_0 {
            input: r#"func.func @core(%in: i8) {
  %a = smt.declare_fun "a" {smt.some_attr} : !smt.bool
  %b = smt.declare_fun {smt.some_attr} : !smt.bv<32>
  %c = smt.declare_fun {smt.some_attr} : !smt.int
  %d = smt.declare_fun {smt.some_attr} : !smt.sort<"uninterpreted_sort">
  %e = smt.declare_fun {smt.some_attr} : !smt.func<(!smt.int, !smt.bool) !smt.bool>
  %f = smt.declare_fun {smt.some_attr} : !smt.func<() !smt.bool>


  %true = smt.constant true {smt.some_attr}
  %false = smt.constant false {smt.some_attr}

  smt.assert %a {smt.some_attr}

  smt.reset {smt.some_attr}

  smt.push 1 {smt.some_attr}

  smt.pop 1 {smt.some_attr}

  %0:2 = smt.solver(%in) {smt.some_attr} : (i8) -> (i8, i32) {
  ^bb0(%arg0: i8):
    %1 = smt.check {smt.some_attr} sat {
      %c1_i32 = arith.constant 1 : i32
      smt.yield %c1_i32 : i32
    } unknown {
      %c0_i32 = arith.constant 0 : i32
      smt.yield %c0_i32 : i32
    } unsat {
      %c-1_i32 = arith.constant -1 : i32
      smt.yield %c-1_i32 : i32
    } -> i32
    smt.yield %arg0, %1 : i8, i32
  }

  smt.solver() : () -> () { }

  smt.solver() : () -> () {
    smt.set_logic "AUFLIA"
  }

  smt.check sat { } unknown { } unsat { }

  %1 = smt.eq %b, %b {smt.some_attr} : !smt.bv<32>
  %2 = smt.distinct %b, %b {smt.some_attr} : !smt.bv<32>

  %3 = smt.eq %a, %a, %a : !smt.bool
  %4 = smt.distinct %a, %a, %a : !smt.bool

  %5 = smt.ite %a, %b, %b {smt.some_attr} : !smt.bv<32>

  %6 = smt.not %a {smt.some_attr}
  %7 = smt.and %a, %a, %a {smt.some_attr}
  %8 = smt.or %a, %a, %a {smt.some_attr}
  %9 = smt.xor %a, %a, %a {smt.some_attr}
  %10 = smt.implies %a, %a {smt.some_attr}

  %11 = smt.apply_func %e(%c, %a) {smt.some_attr} : !smt.func<(!smt.int, !smt.bool) !smt.bool>

  %12 = smt.apply_func %f() {smt.some_attr} : !smt.func<() !smt.bool>

  return
}
"#,
            custom: r#"module {
  func.func @core(%arg0: i8) {
    %a = smt.declare_fun "a" {smt.some_attr} : !smt.bool
    %0 = smt.declare_fun {smt.some_attr} : !smt.bv<32>
    %1 = smt.declare_fun {smt.some_attr} : !smt.int
    %2 = smt.declare_fun {smt.some_attr} : !smt.sort<"uninterpreted_sort">
    %3 = smt.declare_fun {smt.some_attr} : !smt.func<(!smt.int, !smt.bool) !smt.bool>
    %4 = smt.declare_fun {smt.some_attr} : !smt.func<() !smt.bool>
    %true = smt.constant true {smt.some_attr}
    %false = smt.constant false {smt.some_attr}
    smt.assert %a {smt.some_attr}
    smt.reset {smt.some_attr}
    smt.push 1 {smt.some_attr}
    smt.pop 1 {smt.some_attr}
    %5:2 = smt.solver(%arg0) {smt.some_attr} : (i8) -> (i8, i32) {
    ^bb0(%arg1: i8):
      %18 = smt.check {smt.some_attr} sat {
        %c1_i32 = arith.constant 1 : i32
        smt.yield %c1_i32 : i32
      } unknown {
        %c0_i32 = arith.constant 0 : i32
        smt.yield %c0_i32 : i32
      } unsat {
        %c-1_i32 = arith.constant -1 : i32
        smt.yield %c-1_i32 : i32
      } -> i32
      smt.yield %arg1, %18 : i8, i32
    }
    smt.solver() : () -> () {
    }
    smt.solver() : () -> () {
      smt.set_logic "AUFLIA"
    }
    smt.check sat {
    } unknown {
    } unsat {
    }
    %6 = smt.eq %0, %0 {smt.some_attr} : !smt.bv<32>
    %7 = smt.distinct %0, %0 {smt.some_attr} : !smt.bv<32>
    %8 = smt.eq %a, %a, %a : !smt.bool
    %9 = smt.distinct %a, %a, %a : !smt.bool
    %10 = smt.ite %a, %0, %0 {smt.some_attr} : !smt.bv<32>
    %11 = smt.not %a {smt.some_attr}
    %12 = smt.and %a, %a, %a {smt.some_attr}
    %13 = smt.or %a, %a, %a {smt.some_attr}
    %14 = smt.xor %a, %a, %a {smt.some_attr}
    %15 = smt.implies %a, %a {smt.some_attr}
    %16 = smt.apply_func %3(%1, %a) {smt.some_attr} : !smt.func<(!smt.int, !smt.bool) !smt.bool>
    %17 = smt.apply_func %4() {smt.some_attr} : !smt.func<() !smt.bool>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i8) -> (), sym_name = "core"}> ({
  ^bb0(%arg0: i8):
    %0 = "smt.declare_fun"() <{namePrefix = "a"}> {smt.some_attr} : () -> !smt.bool
    %1 = "smt.declare_fun"() {smt.some_attr} : () -> !smt.bv<32>
    %2 = "smt.declare_fun"() {smt.some_attr} : () -> !smt.int
    %3 = "smt.declare_fun"() {smt.some_attr} : () -> !smt.sort<"uninterpreted_sort">
    %4 = "smt.declare_fun"() {smt.some_attr} : () -> !smt.func<(!smt.int, !smt.bool) !smt.bool>
    %5 = "smt.declare_fun"() {smt.some_attr} : () -> !smt.func<() !smt.bool>
    %6 = "smt.constant"() <{value = true}> {smt.some_attr} : () -> !smt.bool
    %7 = "smt.constant"() <{value = false}> {smt.some_attr} : () -> !smt.bool
    "smt.assert"(%0) {smt.some_attr} : (!smt.bool) -> ()
    "smt.reset"() {smt.some_attr} : () -> ()
    "smt.push"() <{count = 1 : i32}> {smt.some_attr} : () -> ()
    "smt.pop"() <{count = 1 : i32}> {smt.some_attr} : () -> ()
    %8:2 = "smt.solver"(%arg0) ({
    ^bb0(%arg1: i8):
      %21 = "smt.check"() ({
        %24 = "arith.constant"() <{value = 1 : i32}> : () -> i32
        "smt.yield"(%24) : (i32) -> ()
      }, {
        %23 = "arith.constant"() <{value = 0 : i32}> : () -> i32
        "smt.yield"(%23) : (i32) -> ()
      }, {
        %22 = "arith.constant"() <{value = -1 : i32}> : () -> i32
        "smt.yield"(%22) : (i32) -> ()
      }) {smt.some_attr} : () -> i32
      "smt.yield"(%arg1, %21) : (i8, i32) -> ()
    }) {smt.some_attr} : (i8) -> (i8, i32)
    "smt.solver"() ({
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.solver"() ({
      "smt.set_logic"() <{logic = "AUFLIA"}> : () -> ()
      "smt.yield"() : () -> ()
    }) : () -> ()
    "smt.check"() ({
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }, {
      "smt.yield"() : () -> ()
    }) : () -> ()
    %9 = "smt.eq"(%1, %1) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %10 = "smt.distinct"(%1, %1) {smt.some_attr} : (!smt.bv<32>, !smt.bv<32>) -> !smt.bool
    %11 = "smt.eq"(%0, %0, %0) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %12 = "smt.distinct"(%0, %0, %0) : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %13 = "smt.ite"(%0, %1, %1) {smt.some_attr} : (!smt.bool, !smt.bv<32>, !smt.bv<32>) -> !smt.bv<32>
    %14 = "smt.not"(%0) {smt.some_attr} : (!smt.bool) -> !smt.bool
    %15 = "smt.and"(%0, %0, %0) {smt.some_attr} : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %16 = "smt.or"(%0, %0, %0) {smt.some_attr} : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %17 = "smt.xor"(%0, %0, %0) {smt.some_attr} : (!smt.bool, !smt.bool, !smt.bool) -> !smt.bool
    %18 = "smt.implies"(%0, %0) {smt.some_attr} : (!smt.bool, !smt.bool) -> !smt.bool
    %19 = "smt.apply_func"(%4, %2, %0) {smt.some_attr} : (!smt.func<(!smt.int, !smt.bool) !smt.bool>, !smt.int, !smt.bool) -> !smt.bool
    %20 = "smt.apply_func"(%5) {smt.some_attr} : (!smt.func<() !smt.bool>) -> !smt.bool
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
