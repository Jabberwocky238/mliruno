//! Registries (SPEC phase 4, P4-2 and P4-4): one of some dialects reads, prints and checks their ops
//! as one of all does, and reports the others unregistered; a dialect behind its feature is in a
//! registry where its feature is on. The expected text is `mlir-opt`'s (23.1.5).

use mlirformat::arith::ArithDialect;
use mlirformat::builtin::BuiltinDialect;
use mlirformat::cf::CfDialect;
use mlirformat::func::FuncDialect;
#[cfg(feature = "dialect.scf")]
use mlirformat::scf::ScfDialect;
use mlirformat::{mlir, parse, print, verify};

/// builtin, func, arith and cf only
#[mlir::registry]
enum Core<'a> {
    Builtin(BuiltinDialect<'a>),
    Func(FuncDialect<'a>),
    Arith(ArithDialect<'a>),
    Cf(CfDialect<'a>),
}

/// those and scf, where its feature is on
#[mlir::registry]
enum WithScf<'a> {
    Builtin(BuiltinDialect<'a>),
    Func(FuncDialect<'a>),
    Arith(ArithDialect<'a>),
    Cf(CfDialect<'a>),
    #[cfg(feature = "dialect.scf")]
    Scf(ScfDialect<'a>),
}

const BRANCHES: &str = "func.func @f(%a: i32, %b: i32, %c: i1) -> i32 {
  cf.cond_br %c, ^bb1, ^bb2(%b : i32)
^bb1:
  %s = arith.addi %a, %b : i32
  cf.br ^bb2(%s : i32)
^bb2(%r: i32):
  return %r : i32
}
";

const BRANCHES_CUSTOM: &str = "module {
  func.func @f(%arg0: i32, %arg1: i32, %arg2: i1) -> i32 {
    cf.cond_br %arg2, ^bb1, ^bb2(%arg1 : i32)
  ^bb1:  // pred: ^bb0
    %0 = arith.addi %arg0, %arg1 : i32
    cf.br ^bb2(%0 : i32)
  ^bb2(%1: i32):  // 2 preds: ^bb0, ^bb1
    return %1 : i32
  }
}
";

const BRANCHES_GENERIC: &str = r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i1) -> i32, sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i1):
    "cf.cond_br"(%arg2, %arg1)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 1>}> : (i1, i32) -> ()
  ^bb1:  // pred: ^bb0
    %0 = "arith.addi"(%arg0, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "cf.br"(%0)[^bb2] : (i32) -> ()
  ^bb2(%1: i32):  // 2 preds: ^bb0, ^bb1
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
"#;

const SCF: &str = "func.func @g() {
  scf.execute_region {
    scf.yield
  }
  return
}
";

#[cfg(feature = "dialect.scf")]
const SCF_CUSTOM: &str = "module {
  func.func @g() {
    scf.execute_region {
      scf.yield
    }
    return
  }
}
";

#[test]
fn some_dialects_read_print_and_check_their_ops() {
    let (ssa, aliases) = parse::<Core<'_>>(BRANCHES).expect("parses");
    verify(&ssa).expect("verifies");
    assert_eq!(print(&ssa, &aliases, false).unwrap(), BRANCHES_CUSTOM);
    assert_eq!(print(&ssa, &aliases, true).unwrap(), BRANCHES_GENERIC);
}

#[test]
fn some_dialects_as_all_do() {
    let (ssa, aliases) = parse::<WithScf<'_>>(BRANCHES).expect("parses");
    verify(&ssa).expect("verifies");
    assert_eq!(print(&ssa, &aliases, false).unwrap(), BRANCHES_CUSTOM);
}

#[test]
fn an_op_of_another_dialect_is_unregistered() {
    let e = parse::<Core<'_>>(SCF).err().expect("scf is not in Core");
    assert!(e.to_string().contains("scf.execute_region"), "{e}");
}

#[cfg(feature = "dialect.scf")]
#[test]
fn a_dialect_behind_its_feature() {
    let (ssa, aliases) = parse::<WithScf<'_>>(SCF).expect("parses");
    verify(&ssa).expect("verifies");
    assert_eq!(print(&ssa, &aliases, false).unwrap(), SCF_CUSTOM);
}

#[test]
fn a_registry_is_three_words_a_dialect_two() {
    let word = core::mem::size_of::<usize>();
    assert!(core::mem::size_of::<Core<'_>>() <= 3 * word);
    assert!(core::mem::size_of::<WithScf<'_>>() <= 3 * word);
    assert!(core::mem::size_of::<ArithDialect<'_>>() <= 2 * word);
    assert!(core::mem::size_of::<CfDialect<'_>>() <= 2 * word);
}
