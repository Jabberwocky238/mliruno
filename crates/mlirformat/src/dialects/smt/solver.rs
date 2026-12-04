#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.solver`: create a solver instance within a lifespan
///
/// This operation defines an SMT context with a solver instance. SMT operations
/// are only valid when being executed between the start and end of the region
/// of this operation. Any invocation outside is undefined. However, they do not
/// have to be direct children of this operation. For example, it is allowed to
/// have SMT operations in a `func.func` which is only called from within this
/// region. No SMT value may enter or exit the lifespan of this region (such
/// that no value created from another SMT context can be used in this scope and
/// the solver can deallocate all state required to keep track of SMT values at
/// the end).
///
/// As a result, the region is comparable to an entire SMT-LIB script, but
/// allows for concrete operations and control-flow. Concrete values may be
/// passed in and returned to influence the computations after the `smt.solver`
/// operation.
///
/// Example:
/// ```mlir
/// %0:2 = smt.solver (%in) {smt.some_attr} : (i8) -> (i8, i32) {
/// ^bb0(%arg0: i8):
///   %c = smt.declare_fun "c" : !smt.bool
///   smt.assert %c
///   %1 = smt.check sat {
///     %c1_i32 = arith.constant 1 : i32
///     smt.yield %c1_i32 : i32
///   } unknown {
///     %c0_i32 = arith.constant 0 : i32
///     smt.yield %c0_i32 : i32
///   } unsat {
///     %c-1_i32 = arith.constant -1 : i32
///     smt.yield %c-1_i32 : i32
///   } -> i32
///   smt.yield %arg0, %1 : i8, i32
/// }
/// ```
#[mlir::op(
    "smt.solver",
    format = "`(` $inputs `)` attr-dict `:` functional-type($inputs, $results) $bodyRegion",
    results(results),
    traits(
        IsIsolatedFromAbove,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    )
)]
pub struct SolverOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept solver_accept_0 {
            input: r#"smt.solver () : () -> () {
  %c = smt.int.constant 0
  %true = smt.constant true


  %0 = smt.array.broadcast %true : !smt.array<[!smt.int -> !smt.bool]>
  %1 = smt.array.store %0[%c], %true : !smt.array<[!smt.int -> !smt.bool]>
  %2 = smt.array.select %1[%c] : !smt.array<[!smt.int -> !smt.bool]>
  smt.assert %2

}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %c0 = smt.int.constant 0
    %true = smt.constant true
    %0 = smt.array.broadcast %true : !smt.array<[!smt.int -> !smt.bool]>
    %1 = smt.array.store %0[%c0], %true : !smt.array<[!smt.int -> !smt.bool]>
    %2 = smt.array.select %1[%c0] : !smt.array<[!smt.int -> !smt.bool]>
    smt.assert %2
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.int.constant"() <{value = 0 : ui64}> : () -> !smt.int
    %1 = "smt.constant"() <{value = true}> : () -> !smt.bool
    %2 = "smt.array.broadcast"(%1) : (!smt.bool) -> !smt.array<[!smt.int -> !smt.bool]>
    %3 = "smt.array.store"(%2, %0, %1) : (!smt.array<[!smt.int -> !smt.bool]>, !smt.int, !smt.bool) -> !smt.array<[!smt.int -> !smt.bool]>
    %4 = "smt.array.select"(%3, %0) : (!smt.array<[!smt.int -> !smt.bool]>, !smt.int) -> !smt.bool
    "smt.assert"(%4) : (!smt.bool) -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept solver_accept_1 {
            input: r#"smt.solver () : () -> () {
  %0 = smt.int.constant 5
  %1 = smt.int.constant 10


  %2 = smt.int.add %0, %0, %0
  %a2 = smt.eq %2, %1 : !smt.int
  smt.assert %a2


  %3 = smt.int.mul %0, %0, %0
  %a3 = smt.eq %3, %1 : !smt.int
  smt.assert %a3


  %4 = smt.int.sub %0, %0
  %a4 = smt.eq %4, %1 : !smt.int
  smt.assert %a4


  %5 = smt.int.div %0, %0
  %a5 = smt.eq %5, %1 : !smt.int
  smt.assert %a5


  %6 = smt.int.mod %0, %0
  %a6 = smt.eq %6, %1 : !smt.int
  smt.assert %a6


  %9 = smt.int.cmp le %0, %0
  smt.assert %9


  %10 = smt.int.cmp lt %0, %0
  smt.assert %10


  %11 = smt.int.cmp ge %0, %0
  smt.assert %11


  %12 = smt.int.cmp gt %0, %0
  smt.assert %12

}
"#,
            custom: r#"module {
  smt.solver() : () -> () {
    %c5 = smt.int.constant 5
    %c10 = smt.int.constant 10
    %0 = smt.int.add %c5, %c5, %c5
    %1 = smt.eq %0, %c10 : !smt.int
    smt.assert %1
    %2 = smt.int.mul %c5, %c5, %c5
    %3 = smt.eq %2, %c10 : !smt.int
    smt.assert %3
    %4 = smt.int.sub %c5, %c5
    %5 = smt.eq %4, %c10 : !smt.int
    smt.assert %5
    %6 = smt.int.div %c5, %c5
    %7 = smt.eq %6, %c10 : !smt.int
    smt.assert %7
    %8 = smt.int.mod %c5, %c5
    %9 = smt.eq %8, %c10 : !smt.int
    smt.assert %9
    %10 = smt.int.cmp le %c5, %c5
    smt.assert %10
    %11 = smt.int.cmp lt %c5, %c5
    smt.assert %11
    %12 = smt.int.cmp ge %c5, %c5
    smt.assert %12
    %13 = smt.int.cmp gt %c5, %c5
    smt.assert %13
  }
}

"#,
            generic: r#""builtin.module"() ({
  "smt.solver"() ({
    %0 = "smt.int.constant"() <{value = 5 : ui4}> : () -> !smt.int
    %1 = "smt.int.constant"() <{value = 10 : ui8}> : () -> !smt.int
    %2 = "smt.int.add"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %3 = "smt.eq"(%2, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%3) : (!smt.bool) -> ()
    %4 = "smt.int.mul"(%0, %0, %0) : (!smt.int, !smt.int, !smt.int) -> !smt.int
    %5 = "smt.eq"(%4, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%5) : (!smt.bool) -> ()
    %6 = "smt.int.sub"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %7 = "smt.eq"(%6, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%7) : (!smt.bool) -> ()
    %8 = "smt.int.div"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %9 = "smt.eq"(%8, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%9) : (!smt.bool) -> ()
    %10 = "smt.int.mod"(%0, %0) : (!smt.int, !smt.int) -> !smt.int
    %11 = "smt.eq"(%10, %1) : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%11) : (!smt.bool) -> ()
    %12 = "smt.int.cmp"(%0, %0) <{pred = 1 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%12) : (!smt.bool) -> ()
    %13 = "smt.int.cmp"(%0, %0) <{pred = 0 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%13) : (!smt.bool) -> ()
    %14 = "smt.int.cmp"(%0, %0) <{pred = 3 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%14) : (!smt.bool) -> ()
    %15 = "smt.int.cmp"(%0, %0) <{pred = 2 : i64}> : (!smt.int, !smt.int) -> !smt.bool
    "smt.assert"(%15) : (!smt.bool) -> ()
    "smt.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept solver_cover_0 {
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
