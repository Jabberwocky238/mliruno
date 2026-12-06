//! scf 方言的改写规则：各用例跑 canonicalize，期望输出逐字取自 mlir-opt --canonicalize（LLVM 23.1.5）。
//! 用例取自 MLIR 的 `test/Dialect/SCF/canonicalize.mlir`；其中未注册的 `"test.xxx"(..)` 换成了调用私有声明函数
//! `@test_xxx` 的 `func.call`（两者对规范化都是副作用未知的 op）。

use mlircontext::Context;
use mlirformat::dialects::{arith, builtin, cf, func, scf, ub};
use mlirformat::{Dialect, Dialects, parse, print};
use moremath::ThreadSingle;

use crate::{Canonicalize, PassCx, PassManager};

fn setup() -> (Context, Dialects) {
    let mut b = builtin::BuiltinDialect::default();
    b.register_op::<builtin::ModuleOp>();
    let mut f = func::FuncDialect::default();
    f.register_op::<func::FuncOp>();
    f.register_op::<func::Return>();
    f.register_op::<func::Call>();
    let mut a = arith::ArithDialect::default();
    a.register_op::<arith::Constant>();
    a.register_op::<arith::AddI>();
    a.register_op::<arith::SubI>();
    a.register_op::<arith::MulI>();
    a.register_op::<arith::AndI>();
    a.register_op::<arith::OrI>();
    a.register_op::<arith::XOrI>();
    a.register_op::<arith::CmpI>();
    a.register_op::<arith::Select>();
    a.register_op::<arith::ExtUI>();
    a.register_op::<arith::ExtSI>();
    a.register_op::<arith::TruncI>();
    a.register_op::<arith::IndexCast>();
    let mut c = cf::CfDialect::default();
    c.register_op::<cf::Assert>();
    c.register_op::<cf::Br>();
    c.register_op::<cf::CondBr>();
    c.register_op::<cf::Switch>();
    let mut s = scf::ScfDialect::default();
    s.register_op::<scf::For>();
    s.register_op::<scf::If>();
    s.register_op::<scf::While>();
    s.register_op::<scf::YieldOp>();
    s.register_op::<scf::ConditionOp>();
    s.register_op::<scf::ExecuteRegion>();
    s.register_op::<scf::IndexSwitch>();
    let mut u = ub::UbDialect::default();
    u.register_op::<ub::UnreachableOp>();
    let mut d = Dialects::new();
    d.add(b);
    d.add(f);
    d.add(a);
    d.add(c);
    d.add(s);
    d.add(u);
    let mut ctx = Context::new();
    d.declare_traits(&mut ctx);
    (ctx, d)
}

fn check(src: &str, want: &str) {
    let (ctx, ds) = setup();
    let mut ssa = parse(&ds, &ctx, src).unwrap();
    PassManager::on("builtin.module").add(Canonicalize::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &ThreadSingle).unwrap();
    assert_eq!(print(&ds, &ctx, &ssa, false), want);
}

#[test]
fn empty_if1() {
    check(
        "module {
  func.func @empty_if1(%arg0: i1) {
    scf.if %arg0 {
    }
    return
  }
}
",
        "module {
  func.func @empty_if1(%arg0: i1) {
    return
  }
}
",
    );
}

#[test]
fn empty_if2() {
    check(
        "module {
  func.func @empty_if2(%arg0: i1) {
    scf.if %arg0 {
    } else {
    }
    return
  }
}
",
        "module {
  func.func @empty_if2(%arg0: i1) {
    return
  }
}
",
    );
}

#[test]
fn to_select1() {
    check(
        "module {
  func.func @to_select1(%arg0: i1) -> index {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = scf.if %arg0 -> (index) {
      scf.yield %c0 : index
    } else {
      scf.yield %c1 : index
    }
    return %0 : index
  }
}
",
        "module {
  func.func @to_select1(%arg0: i1) -> index {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = arith.select %arg0, %c0, %c1 : index
    return %0 : index
  }
}
",
    );
}

#[test]
fn to_select_same_val() {
    check(
        "module {
  func.func @to_select_same_val(%arg0: i1) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0:2 = scf.if %arg0 -> (index, index) {
      scf.yield %c0, %c1 : index, index
    } else {
      scf.yield %c1, %c1 : index, index
    }
    return %0#0, %0#1 : index, index
  }
}
",
        "module {
  func.func @to_select_same_val(%arg0: i1) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = arith.select %arg0, %c0, %c1 : index
    return %0, %c1 : index, index
  }
}
",
    );
}

#[test]
fn to_select_with_body() {
    check(
        "module {
  func.func private @test_op()
  func.func @to_select_with_body(%arg0: i1) -> index {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = scf.if %arg0 -> (index) {
      func.call @test_op() : () -> ()
      scf.yield %c0 : index
    } else {
      scf.yield %c1 : index
    }
    return %0 : index
  }
}
",
        "module {
  func.func private @test_op()
  func.func @to_select_with_body(%arg0: i1) -> index {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = arith.select %arg0, %c0, %c1 : index
    scf.if %arg0 {
      func.call @test_op() : () -> ()
    }
    return %0 : index
  }
}
",
    );
}

#[test]
fn to_select2() {
    check(
        "module {
  func.func @to_select2(%arg0: i1) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %c3 = arith.constant 3 : index
    %0:2 = scf.if %arg0 -> (index, index) {
      scf.yield %c0, %c1 : index, index
    } else {
      scf.yield %c2, %c3 : index, index
    }
    return %0#0, %0#1 : index, index
  }
}
",
        "module {
  func.func @to_select2(%arg0: i1) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %c3 = arith.constant 3 : index
    %0 = arith.select %arg0, %c0, %c2 : index
    %1 = arith.select %arg0, %c1, %c3 : index
    return %0, %1 : index, index
  }
}
",
    );
}

#[test]
fn make_i32() {
    check(
        "module {
  func.func private @make_i32() -> i32
  func.func @for_yields_2(%arg0: index, %arg1: index, %arg2: index) -> i32 {
    %0 = call @make_i32() : () -> i32
    %1 = scf.for %arg3 = %arg0 to %arg1 step %arg2 iter_args(%arg4 = %0) -> (i32) {
      scf.yield %arg4 : i32
    }
    return %1 : i32
  }
}
",
        "module {
  func.func private @make_i32() -> i32
  func.func @for_yields_2(%arg0: index, %arg1: index, %arg2: index) -> i32 {
    %0 = call @make_i32() : () -> i32
    return %0 : i32
  }
}
",
    );
}

#[test]
fn for_yields_4() {
    check(
        "module {
  func.func @for_yields_4() -> i32 {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %c3_i32 = arith.constant 3 : i32
    %c4_i32 = arith.constant 4 : i32
    %0 = scf.for %arg0 = %c0 to %c2 step %c1 iter_args(%arg1 = %c3_i32) -> (i32) {
      scf.yield %c4_i32 : i32
    }
    return %0 : i32
  }
}
",
        "module {
  func.func @for_yields_4() -> i32 {
    %c4_i32 = arith.constant 4 : i32
    return %c4_i32 : i32
  }
}
",
    );
}

#[test]
fn constant_iter_arg() {
    check(
        "module {
  func.func private @test_use(i32)
  func.func @constant_iter_arg(%arg0: index, %arg1: index, %arg2: index) {
    %c0_i32 = arith.constant 0 : i32
    %0 = scf.for %arg3 = %arg0 to %arg1 step %arg2 iter_args(%arg4 = %c0_i32) -> (i32) {
      func.call @test_use(%arg4) : (i32) -> ()
      scf.yield %c0_i32 : i32
    }
    return
  }
}
",
        "module {
  func.func private @test_use(i32)
  func.func @constant_iter_arg(%arg0: index, %arg1: index, %arg2: index) {
    %c0_i32 = arith.constant 0 : i32
    scf.for %arg3 = %arg0 to %arg1 step %arg2 {
      func.call @test_use(%c0_i32) : (i32) -> ()
    }
    return
  }
}
",
    );
}

#[test]
fn replace_true_if() {
    check(
        "module {
  func.func private @test_op()
  func.func @replace_true_if() {
    %true = arith.constant true
    scf.if %true {
      func.call @test_op() : () -> ()
    }
    return
  }
}
",
        "module {
  func.func private @test_op()
  func.func @replace_true_if() {
    call @test_op() : () -> ()
    return
  }
}
",
    );
}

#[test]
fn remove_false_if() {
    check(
        "module {
  func.func private @test_op()
  func.func @remove_false_if() {
    %false = arith.constant false
    scf.if %false {
      func.call @test_op() : () -> ()
    }
    return
  }
}
",
        "module {
  func.func private @test_op()
  func.func @remove_false_if() {
    return
  }
}
",
    );
}

#[test]
fn replace_true_if_with_values() {
    check(
        "module {
  func.func private @test_op() -> i32
  func.func private @test_other_op() -> i32
  func.func private @test_consume(i32)
  func.func @replace_true_if_with_values() {
    %true = arith.constant true
    %0 = scf.if %true -> (i32) {
      %1 = func.call @test_op() : () -> i32
      scf.yield %1 : i32
    } else {
      %1 = func.call @test_other_op() : () -> i32
      scf.yield %1 : i32
    }
    call @test_consume(%0) : (i32) -> ()
    return
  }
}
",
        "module {
  func.func private @test_op() -> i32
  func.func private @test_other_op() -> i32
  func.func private @test_consume(i32)
  func.func @replace_true_if_with_values() {
    %0 = call @test_op() : () -> i32
    call @test_consume(%0) : (i32) -> ()
    return
  }
}
",
    );
}

#[test]
fn replace_false_if_with_values() {
    check(
        "module {
  func.func private @test_op() -> i32
  func.func private @test_other_op() -> i32
  func.func private @test_consume(i32)
  func.func @replace_false_if_with_values() {
    %false = arith.constant false
    %0 = scf.if %false -> (i32) {
      %1 = func.call @test_op() : () -> i32
      scf.yield %1 : i32
    } else {
      %1 = func.call @test_other_op() : () -> i32
      scf.yield %1 : i32
    }
    call @test_consume(%0) : (i32) -> ()
    return
  }
}
",
        "module {
  func.func private @test_op() -> i32
  func.func private @test_other_op() -> i32
  func.func private @test_consume(i32)
  func.func @replace_false_if_with_values() {
    %0 = call @test_other_op() : () -> i32
    call @test_consume(%0) : (i32) -> ()
    return
  }
}
",
    );
}

#[test]
fn merge_nested_if() {
    check(
        "module {
  func.func private @test_op()
  func.func @merge_nested_if(%arg0: i1, %arg1: i1) {
    scf.if %arg0 {
      scf.if %arg1 {
        func.call @test_op() : () -> ()
      }
    }
    return
  }
}
",
        "module {
  func.func private @test_op()
  func.func @merge_nested_if(%arg0: i1, %arg1: i1) {
    %0 = arith.andi %arg0, %arg1 : i1
    scf.if %0 {
      func.call @test_op() : () -> ()
    }
    return
  }
}
",
    );
}

#[test]
fn merge_yielding_nested_if() {
    check(
        "module {
  func.func private @test_op() -> i32
  func.func private @test_op1() -> f32
  func.func private @test_op2() -> i32
  func.func private @test_op3() -> i8
  func.func private @test_inop() -> i32
  func.func private @test_inop1() -> f32
  func.func @merge_yielding_nested_if(%arg0: i1, %arg1: i1) -> (i32, f32, i32, i8) {
    %0 = call @test_op() : () -> i32
    %1 = call @test_op1() : () -> f32
    %2 = call @test_op2() : () -> i32
    %3 = call @test_op3() : () -> i8
    %4:4 = scf.if %arg0 -> (i32, f32, i32, i8) {
      %5:2 = scf.if %arg1 -> (i32, f32) {
        %6 = func.call @test_inop() : () -> i32
        %7 = func.call @test_inop1() : () -> f32
        scf.yield %6, %7 : i32, f32
      } else {
        scf.yield %2, %1 : i32, f32
      }
      scf.yield %0, %5#1, %5#0, %3 : i32, f32, i32, i8
    } else {
      scf.yield %0, %1, %2, %3 : i32, f32, i32, i8
    }
    return %4#0, %4#1, %4#2, %4#3 : i32, f32, i32, i8
  }
}
",
        "module {
  func.func private @test_op() -> i32
  func.func private @test_op1() -> f32
  func.func private @test_op2() -> i32
  func.func private @test_op3() -> i8
  func.func private @test_inop() -> i32
  func.func private @test_inop1() -> f32
  func.func @merge_yielding_nested_if(%arg0: i1, %arg1: i1) -> (i32, f32, i32, i8) {
    %0 = call @test_op() : () -> i32
    %1 = call @test_op1() : () -> f32
    %2 = call @test_op2() : () -> i32
    %3 = call @test_op3() : () -> i8
    %4 = arith.andi %arg0, %arg1 : i1
    %5:2 = scf.if %4 -> (f32, i32) {
      %6 = func.call @test_inop() : () -> i32
      %7 = func.call @test_inop1() : () -> f32
      scf.yield %7, %6 : f32, i32
    } else {
      scf.yield %1, %2 : f32, i32
    }
    return %0, %5#0, %5#1, %3 : i32, f32, i32, i8
  }
}
",
    );
}

#[test]
fn merge_yielding_nested_if_nv1() {
    check(
        "module {
  func.func private @test_op() -> i32
  func.func private @test_op1() -> f32
  func.func private @test_inop() -> i32
  func.func private @test_inop1() -> f32
  func.func @merge_yielding_nested_if_nv1(%arg0: i1, %arg1: i1) {
    %0 = call @test_op() : () -> i32
    %1 = call @test_op1() : () -> f32
    scf.if %arg0 {
      %2:2 = scf.if %arg1 -> (i32, f32) {
        %3 = func.call @test_inop() : () -> i32
        %4 = func.call @test_inop1() : () -> f32
        scf.yield %3, %4 : i32, f32
      } else {
        scf.yield %0, %1 : i32, f32
      }
    }
    return
  }
}
",
        "module {
  func.func private @test_op() -> i32
  func.func private @test_op1() -> f32
  func.func private @test_inop() -> i32
  func.func private @test_inop1() -> f32
  func.func @merge_yielding_nested_if_nv1(%arg0: i1, %arg1: i1) {
    %0 = call @test_op() : () -> i32
    %1 = call @test_op1() : () -> f32
    %2 = arith.andi %arg0, %arg1 : i1
    scf.if %2 {
      %3 = func.call @test_inop() : () -> i32
      %4 = func.call @test_inop1() : () -> f32
    }
    return
  }
}
",
    );
}

#[test]
fn merge_yielding_nested_if_nv2() {
    check(
        "module {
  func.func private @test_op() -> i32
  func.func private @test_op1() -> i32
  func.func private @test_run()
  func.func @merge_yielding_nested_if_nv2(%arg0: i1, %arg1: i1) -> i32 {
    %0 = call @test_op() : () -> i32
    %1 = call @test_op1() : () -> i32
    %2 = scf.if %arg0 -> (i32) {
      scf.if %arg1 {
        func.call @test_run() : () -> ()
      }
      scf.yield %0 : i32
    } else {
      scf.yield %1 : i32
    }
    return %2 : i32
  }
}
",
        "module {
  func.func private @test_op() -> i32
  func.func private @test_op1() -> i32
  func.func private @test_run()
  func.func @merge_yielding_nested_if_nv2(%arg0: i1, %arg1: i1) -> i32 {
    %0 = call @test_op() : () -> i32
    %1 = call @test_op1() : () -> i32
    %2 = arith.andi %arg0, %arg1 : i1
    %3 = arith.select %arg0, %0, %1 : i32
    scf.if %2 {
      func.call @test_run() : () -> ()
    }
    return %3 : i32
  }
}
",
    );
}

#[test]
fn merge_fail_yielding_nested_if() {
    check(
        "module {
  func.func private @test_op() -> i32
  func.func private @test_op1() -> f32
  func.func private @test_op2() -> i32
  func.func private @test_op3() -> i8
  func.func private @test_inop() -> i32
  func.func private @test_inop1() -> f32
  func.func @merge_fail_yielding_nested_if(%arg0: i1, %arg1: i1) -> (i32, f32, i32, i8) {
    %0 = call @test_op() : () -> i32
    %1 = call @test_op1() : () -> f32
    %2 = call @test_op2() : () -> i32
    %3 = call @test_op3() : () -> i8
    %4:4 = scf.if %arg0 -> (i32, f32, i32, i8) {
      %5:2 = scf.if %arg1 -> (i32, f32) {
        %6 = func.call @test_inop() : () -> i32
        %7 = func.call @test_inop1() : () -> f32
        scf.yield %6, %7 : i32, f32
      } else {
        scf.yield %0, %1 : i32, f32
      }
      scf.yield %0, %5#1, %5#0, %3 : i32, f32, i32, i8
    } else {
      scf.yield %0, %1, %2, %3 : i32, f32, i32, i8
    }
    return %4#0, %4#1, %4#2, %4#3 : i32, f32, i32, i8
  }
}
",
        "module {
  func.func private @test_op() -> i32
  func.func private @test_op1() -> f32
  func.func private @test_op2() -> i32
  func.func private @test_op3() -> i8
  func.func private @test_inop() -> i32
  func.func private @test_inop1() -> f32
  func.func @merge_fail_yielding_nested_if(%arg0: i1, %arg1: i1) -> (i32, f32, i32, i8) {
    %0 = call @test_op() : () -> i32
    %1 = call @test_op1() : () -> f32
    %2 = call @test_op2() : () -> i32
    %3 = call @test_op3() : () -> i8
    %4:2 = scf.if %arg0 -> (f32, i32) {
      %5:2 = scf.if %arg1 -> (i32, f32) {
        %6 = func.call @test_inop() : () -> i32
        %7 = func.call @test_inop1() : () -> f32
        scf.yield %6, %7 : i32, f32
      } else {
        scf.yield %0, %1 : i32, f32
      }
      scf.yield %5#1, %5#0 : f32, i32
    } else {
      scf.yield %1, %2 : f32, i32
    }
    return %0, %4#0, %4#1, %3 : i32, f32, i32, i8
  }
}
",
    );
}

#[test]
fn if_condition_swap() {
    check(
        "module {
  func.func private @test_origTrue() -> index
  func.func private @test_origFalse() -> index
  func.func @if_condition_swap(%arg0: i1) -> index {
    %true = arith.constant true
    %0 = arith.xori %arg0, %true : i1
    %1 = scf.if %0 -> (index) {
      %2 = func.call @test_origTrue() : () -> index
      scf.yield %2 : index
    } else {
      %2 = func.call @test_origFalse() : () -> index
      scf.yield %2 : index
    }
    return %1 : index
  }
}
",
        "module {
  func.func private @test_origTrue() -> index
  func.func private @test_origFalse() -> index
  func.func @if_condition_swap(%arg0: i1) -> index {
    %0 = scf.if %arg0 -> (index) {
      %1 = func.call @test_origFalse() : () -> index
      scf.yield %1 : index
    } else {
      %1 = func.call @test_origTrue() : () -> index
      scf.yield %1 : index
    }
    return %0 : index
  }
}
",
    );
}

#[test]
fn remove_zero_iteration_loop() {
    check(
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(index, i32) -> i32
  func.func private @test_consume(i32)
  func.func @remove_zero_iteration_loop() {
    %c42 = arith.constant 42 : index
    %c1 = arith.constant 1 : index
    %0 = call @test_init() : () -> i32
    %1 = scf.for %arg0 = %c42 to %c1 step %c1 iter_args(%arg1 = %0) -> (i32) {
      %2 = func.call @test_op(%arg0, %arg1) : (index, i32) -> i32
      scf.yield %2 : i32
    }
    call @test_consume(%1) : (i32) -> ()
    return
  }
}
",
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(index, i32) -> i32
  func.func private @test_consume(i32)
  func.func @remove_zero_iteration_loop() {
    %0 = call @test_init() : () -> i32
    call @test_consume(%0) : (i32) -> ()
    return
  }
}
",
    );
}

#[test]
fn remove_while_zero_iteration_loop() {
    check(
        "module {
  func.func private @test_init() -> i32
  func.func private @test_before(i32) -> i64
  func.func private @test_before2(i64) -> i32
  func.func @remove_while_zero_iteration_loop() -> i64 {
    %0 = call @test_init() : () -> i32
    %false = arith.constant false
    %1 = scf.while (%arg0 = %0) : (i32) -> i64 {
      %2 = func.call @test_before(%arg0) : (i32) -> i64
      scf.condition(%false) %2 : i64
    } do {
    ^bb0(%arg0: i64):
      %2 = func.call @test_before2(%arg0) : (i64) -> i32
      scf.yield %2 : i32
    }
    return %1 : i64
  }
}
",
        "module {
  func.func private @test_init() -> i32
  func.func private @test_before(i32) -> i64
  func.func private @test_before2(i64) -> i32
  func.func @remove_while_zero_iteration_loop() -> i64 {
    %0 = call @test_init() : () -> i32
    %1 = call @test_before(%0) : (i32) -> i64
    return %1 : i64
  }
}
",
    );
}

#[test]
fn remove_zero_iteration_loop_vals() {
    check(
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(index, i32) -> i32
  func.func private @test_consume(i32)
  func.func @remove_zero_iteration_loop_vals(%arg0: index) {
    %c2 = arith.constant 2 : index
    %0 = call @test_init() : () -> i32
    %1 = scf.for %arg1 = %arg0 to %arg0 step %c2 iter_args(%arg2 = %0) -> (i32) {
      %2 = func.call @test_op(%arg1, %arg2) : (index, i32) -> i32
      scf.yield %2 : i32
    }
    call @test_consume(%1) : (i32) -> ()
    return
  }
}
",
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(index, i32) -> i32
  func.func private @test_consume(i32)
  func.func @remove_zero_iteration_loop_vals(%arg0: index) {
    %0 = call @test_init() : () -> i32
    call @test_consume(%0) : (i32) -> ()
    return
  }
}
",
    );
}

#[test]
fn replace_single_iteration_loop_1() {
    check(
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(index, i32) -> i32
  func.func private @test_consume(i32)
  func.func @replace_single_iteration_loop_1() {
    %c42 = arith.constant 42 : index
    %c43 = arith.constant 43 : index
    %c1 = arith.constant 1 : index
    %0 = call @test_init() : () -> i32
    %1 = scf.for %arg0 = %c42 to %c43 step %c1 iter_args(%arg1 = %0) -> (i32) {
      %2 = func.call @test_op(%arg0, %arg1) : (index, i32) -> i32
      scf.yield %2 : i32
    }
    call @test_consume(%1) : (i32) -> ()
    return
  }
}
",
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(index, i32) -> i32
  func.func private @test_consume(i32)
  func.func @replace_single_iteration_loop_1() {
    %c42 = arith.constant 42 : index
    %0 = call @test_init() : () -> i32
    %1 = call @test_op(%c42, %0) : (index, i32) -> i32
    call @test_consume(%1) : (i32) -> ()
    return
  }
}
",
    );
}

#[test]
fn replace_single_iteration_loop_2() {
    check(
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(index, i32) -> i32
  func.func private @test_consume(i32)
  func.func @replace_single_iteration_loop_2() {
    %c5 = arith.constant 5 : index
    %c6 = arith.constant 6 : index
    %c11 = arith.constant 11 : index
    %0 = call @test_init() : () -> i32
    %1 = scf.for %arg0 = %c5 to %c11 step %c6 iter_args(%arg1 = %0) -> (i32) {
      %2 = func.call @test_op(%arg0, %arg1) : (index, i32) -> i32
      scf.yield %2 : i32
    }
    call @test_consume(%1) : (i32) -> ()
    return
  }
}
",
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(index, i32) -> i32
  func.func private @test_consume(i32)
  func.func @replace_single_iteration_loop_2() {
    %c5 = arith.constant 5 : index
    %0 = call @test_init() : () -> i32
    %1 = call @test_op(%c5, %0) : (index, i32) -> i32
    call @test_consume(%1) : (i32) -> ()
    return
  }
}
",
    );
}

#[test]
fn replace_single_iteration_loop_non_unit_step() {
    check(
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(index, i32) -> i32
  func.func private @test_consume(i32)
  func.func @replace_single_iteration_loop_non_unit_step() {
    %c42 = arith.constant 42 : index
    %c47 = arith.constant 47 : index
    %c5 = arith.constant 5 : index
    %0 = call @test_init() : () -> i32
    %1 = scf.for %arg0 = %c42 to %c47 step %c5 iter_args(%arg1 = %0) -> (i32) {
      %2 = func.call @test_op(%arg0, %arg1) : (index, i32) -> i32
      scf.yield %2 : i32
    }
    call @test_consume(%1) : (i32) -> ()
    return
  }
}
",
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(index, i32) -> i32
  func.func private @test_consume(i32)
  func.func @replace_single_iteration_loop_non_unit_step() {
    %c42 = arith.constant 42 : index
    %0 = call @test_init() : () -> i32
    %1 = call @test_op(%c42, %0) : (index, i32) -> i32
    call @test_consume(%1) : (i32) -> ()
    return
  }
}
",
    );
}

#[test]
fn replace_single_iteration_const_diff() {
    check(
        "module {
  func.func private @test_consume(index)
  func.func @replace_single_iteration_const_diff(%arg0: index) {
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %0 = arith.addi %arg0, %c1 overflow<nsw> : index
    scf.for %arg1 = %arg0 to %0 step %c1 {
      %1 = arith.muli %c2, %arg1 : index
      func.call @test_consume(%1) : (index) -> ()
    }
    return
  }
}
",
        "module {
  func.func private @test_consume(index)
  func.func @replace_single_iteration_const_diff(%arg0: index) {
    %c2 = arith.constant 2 : index
    %0 = arith.muli %arg0, %c2 : index
    call @test_consume(%0) : (index) -> ()
    return
  }
}
",
    );
}

#[test]
fn replace_single_iteration_loop_unsigned_cmp() {
    check(
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(i32, i32) -> i32
  func.func private @test_consume(i32)
  func.func @replace_single_iteration_loop_unsigned_cmp() {
    %c0_i32 = arith.constant 0 : i32
    %c-100_i32 = arith.constant -100 : i32
    %c2147483647_i32 = arith.constant 2147483647 : i32
    %0 = call @test_init() : () -> i32
    %1 = scf.for unsigned %arg0 = %c0_i32 to %c-100_i32 step %c2147483647_i32 iter_args(%arg1 = %0) -> (i32)  : i32 {
      %2 = func.call @test_op(%arg0, %arg1) : (i32, i32) -> i32
      scf.yield %2 : i32
    }
    call @test_consume(%1) : (i32) -> ()
    return
  }
}
",
        "module {
  func.func private @test_init() -> i32
  func.func private @test_op(i32, i32) -> i32
  func.func private @test_consume(i32)
  func.func @replace_single_iteration_loop_unsigned_cmp() {
    %c0_i32 = arith.constant 0 : i32
    %c-100_i32 = arith.constant -100 : i32
    %c2147483647_i32 = arith.constant 2147483647 : i32
    %0 = call @test_init() : () -> i32
    %1 = scf.for unsigned %arg0 = %c0_i32 to %c-100_i32 step %c2147483647_i32 iter_args(%arg1 = %0) -> (i32)  : i32 {
      %2 = func.call @test_op(%arg0, %arg1) : (i32, i32) -> i32
      scf.yield %2 : i32
    }
    call @test_consume(%1) : (i32) -> ()
    return
  }
}
",
    );
}

#[test]
fn fold_away_iter_with_no_use_and_yielded_input() {
    check(
        "module {
  func.func @fold_away_iter_with_no_use_and_yielded_input(%arg0: i32, %arg1: index, %arg2: index, %arg3: index) -> (i32, i32) {
    %c32_i32 = arith.constant 32 : i32
    %0:2 = scf.for %arg4 = %arg2 to %arg1 step %arg3 iter_args(%arg5 = %arg0, %arg6 = %c32_i32) -> (i32, i32) {
      %1 = arith.addi %arg5, %c32_i32 : i32
      scf.yield %1, %c32_i32 : i32, i32
    }
    return %0#0, %0#1 : i32, i32
  }
}
",
        "module {
  func.func @fold_away_iter_with_no_use_and_yielded_input(%arg0: i32, %arg1: index, %arg2: index, %arg3: index) -> (i32, i32) {
    %c32_i32 = arith.constant 32 : i32
    %0 = scf.for %arg4 = %arg2 to %arg1 step %arg3 iter_args(%arg5 = %arg0) -> (i32) {
      %1 = arith.addi %arg5, %c32_i32 : i32
      scf.yield %1 : i32
    }
    return %0, %c32_i32 : i32, i32
  }
}
",
    );
}

#[test]
fn fold_away_iter_and_result_with_no_use() {
    check(
        "module {
  func.func @fold_away_iter_and_result_with_no_use(%arg0: i32, %arg1: index, %arg2: index, %arg3: index) -> i32 {
    %c32_i32 = arith.constant 32 : i32
    %0:2 = scf.for %arg4 = %arg2 to %arg1 step %arg3 iter_args(%arg5 = %arg0, %arg6 = %c32_i32) -> (i32, i32) {
      %1 = arith.addi %arg5, %c32_i32 : i32
      scf.yield %1, %1 : i32, i32
    }
    return %0#0 : i32
  }
}
",
        "module {
  func.func @fold_away_iter_and_result_with_no_use(%arg0: i32, %arg1: index, %arg2: index, %arg3: index) -> i32 {
    %c32_i32 = arith.constant 32 : i32
    %0 = scf.for %arg4 = %arg2 to %arg1 step %arg3 iter_args(%arg5 = %arg0) -> (i32) {
      %1 = arith.addi %arg5, %c32_i32 : i32
      scf.yield %1 : i32
    }
    return %0 : i32
  }
}
",
    );
}

#[test]
fn replace_duplicate_iter_args() {
    check(
        "module {
  func.func @replace_duplicate_iter_args(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index) -> (index, index, index, index) {
    %0:4 = scf.for %arg5 = %arg0 to %arg1 step %arg2 iter_args(%arg6 = %arg3, %arg7 = %arg4, %arg8 = %arg4, %arg9 = %arg3) -> (index, index, index, index) {
      %1 = arith.addi %arg6, %arg7 : index
      %2 = arith.addi %arg8, %arg9 : index
      scf.yield %1, %2, %2, %1 : index, index, index, index
    }
    return %0#0, %0#1, %0#2, %0#3 : index, index, index, index
  }
}
",
        "module {
  func.func @replace_duplicate_iter_args(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index) -> (index, index, index, index) {
    %0:2 = scf.for %arg5 = %arg0 to %arg1 step %arg2 iter_args(%arg6 = %arg3, %arg7 = %arg4) -> (index, index) {
      %1 = arith.addi %arg6, %arg7 : index
      %2 = arith.addi %arg7, %arg6 : index
      scf.yield %1, %2 : index, index
    }
    return %0#0, %0#1, %0#1, %0#0 : index, index, index, index
  }
}
",
    );
}

#[test]
fn cond_prop() {
    check(
        "module {
  func.func private @test_get_some_value1() -> index
  func.func private @test_get_some_value2() -> index
  func.func private @test_get_some_value3() -> index
  func.func private @test_get_some_value4() -> index
  func.func @cond_prop(%arg0: i1) -> index {
    %0 = scf.if %arg0 -> (index) {
      %1 = scf.if %arg0 -> (index) {
        %2 = func.call @test_get_some_value1() : () -> index
        scf.yield %2 : index
      } else {
        %2 = func.call @test_get_some_value2() : () -> index
        scf.yield %2 : index
      }
      scf.yield %1 : index
    } else {
      %1 = scf.if %arg0 -> (index) {
        %2 = func.call @test_get_some_value3() : () -> index
        scf.yield %2 : index
      } else {
        %2 = func.call @test_get_some_value4() : () -> index
        scf.yield %2 : index
      }
      scf.yield %1 : index
    }
    return %0 : index
  }
}
",
        "module {
  func.func private @test_get_some_value1() -> index
  func.func private @test_get_some_value2() -> index
  func.func private @test_get_some_value3() -> index
  func.func private @test_get_some_value4() -> index
  func.func @cond_prop(%arg0: i1) -> index {
    %0 = scf.if %arg0 -> (index) {
      %1 = func.call @test_get_some_value1() : () -> index
      scf.yield %1 : index
    } else {
      %1 = func.call @test_get_some_value4() : () -> index
      scf.yield %1 : index
    }
    return %0 : index
  }
}
",
    );
}

#[test]
fn cond_prop_then() {
    check(
        "module {
  func.func private @test_use(i1)
  func.func @cond_prop_then(%arg0: i1) {
    scf.if %arg0 {
      func.call @test_use(%arg0) : (i1) -> ()
    }
    return
  }
}
",
        "module {
  func.func private @test_use(i1)
  func.func @cond_prop_then(%arg0: i1) {
    %true = arith.constant true
    scf.if %arg0 {
      func.call @test_use(%true) : (i1) -> ()
    }
    return
  }
}
",
    );
}

#[test]
fn cond_prop_else() {
    check(
        "module {
  func.func private @test_use(i1)
  func.func @cond_prop_else(%arg0: i1) {
    scf.if %arg0 {
    } else {
      func.call @test_use(%arg0) : (i1) -> ()
    }
    return
  }
}
",
        "module {
  func.func private @test_use(i1)
  func.func @cond_prop_else(%arg0: i1) {
    %false = arith.constant false
    scf.if %arg0 {
    } else {
      func.call @test_use(%false) : (i1) -> ()
    }
    return
  }
}
",
    );
}

#[test]
fn replace_if_with_cond1() {
    check(
        "module {
  func.func private @test_get_some_value() -> i32
  func.func @replace_if_with_cond1(%arg0: i1) -> (i32, i1) {
    %true = arith.constant true
    %false = arith.constant false
    %0:2 = scf.if %arg0 -> (i32, i1) {
      %1 = func.call @test_get_some_value() : () -> i32
      scf.yield %1, %true : i32, i1
    } else {
      %1 = func.call @test_get_some_value() : () -> i32
      scf.yield %1, %false : i32, i1
    }
    return %0#0, %0#1 : i32, i1
  }
}
",
        "module {
  func.func private @test_get_some_value() -> i32
  func.func @replace_if_with_cond1(%arg0: i1) -> (i32, i1) {
    %0 = scf.if %arg0 -> (i32) {
      %1 = func.call @test_get_some_value() : () -> i32
      scf.yield %1 : i32
    } else {
      %1 = func.call @test_get_some_value() : () -> i32
      scf.yield %1 : i32
    }
    return %0, %arg0 : i32, i1
  }
}
",
    );
}

#[test]
fn replace_if_with_cond2() {
    check(
        "module {
  func.func private @test_get_some_value() -> i32
  func.func @replace_if_with_cond2(%arg0: i1) -> (i32, i1) {
    %true = arith.constant true
    %false = arith.constant false
    %0:2 = scf.if %arg0 -> (i32, i1) {
      %1 = func.call @test_get_some_value() : () -> i32
      scf.yield %1, %false : i32, i1
    } else {
      %1 = func.call @test_get_some_value() : () -> i32
      scf.yield %1, %true : i32, i1
    }
    return %0#0, %0#1 : i32, i1
  }
}
",
        "module {
  func.func private @test_get_some_value() -> i32
  func.func @replace_if_with_cond2(%arg0: i1) -> (i32, i1) {
    %true = arith.constant true
    %0 = arith.xori %arg0, %true : i1
    %1 = scf.if %arg0 -> (i32) {
      %2 = func.call @test_get_some_value() : () -> i32
      scf.yield %2 : i32
    } else {
      %2 = func.call @test_get_some_value() : () -> i32
      scf.yield %2 : i32
    }
    return %1, %0 : i32, i1
  }
}
",
    );
}

#[test]
fn replace_if_with_cond3() {
    check(
        "module {
  func.func private @test_get_some_value() -> i32
  func.func @replace_if_with_cond3(%arg0: i1, %arg1: i64) -> (i32, i64) {
    %0:2 = scf.if %arg0 -> (i32, i64) {
      %1 = func.call @test_get_some_value() : () -> i32
      scf.yield %1, %arg1 : i32, i64
    } else {
      %1 = func.call @test_get_some_value() : () -> i32
      scf.yield %1, %arg1 : i32, i64
    }
    return %0#0, %0#1 : i32, i64
  }
}
",
        "module {
  func.func private @test_get_some_value() -> i32
  func.func @replace_if_with_cond3(%arg0: i1, %arg1: i64) -> (i32, i64) {
    %0 = scf.if %arg0 -> (i32) {
      %1 = func.call @test_get_some_value() : () -> i32
      scf.yield %1 : i32
    } else {
      %1 = func.call @test_get_some_value() : () -> i32
      scf.yield %1 : i32
    }
    return %0, %arg1 : i32, i64
  }
}
",
    );
}

#[test]
fn while_cond_true() {
    check(
        "module {
  func.func private @test_condition() -> i1
  func.func private @test_use(i1)
  func.func @while_cond_true() -> i1 {
    %0 = scf.while : () -> i1 {
      %1 = func.call @test_condition() : () -> i1
      scf.condition(%1) %1 : i1
    } do {
    ^bb0(%arg0: i1):
      func.call @test_use(%arg0) : (i1) -> ()
      scf.yield
    }
    return %0 : i1
  }
}
",
        "module {
  func.func private @test_condition() -> i1
  func.func private @test_use(i1)
  func.func @while_cond_true() -> i1 {
    %true = arith.constant true
    %0 = scf.while : () -> i1 {
      %1 = func.call @test_condition() : () -> i1
      scf.condition(%1) %1 : i1
    } do {
    ^bb0(%arg0: i1):
      func.call @test_use(%true) : (i1) -> ()
      scf.yield
    }
    return %0 : i1
  }
}
",
    );
}

#[test]
fn while_unused_result() {
    check(
        "module {
  func.func private @test_condition() -> i1
  func.func private @test_get_some_value() -> i32
  func.func private @test_get_some_value2() -> i64
  func.func private @test_use(i32)
  func.func @while_unused_result() -> i32 {
    %0:2 = scf.while : () -> (i32, i64) {
      %1 = func.call @test_condition() : () -> i1
      %2 = func.call @test_get_some_value() : () -> i32
      %3 = func.call @test_get_some_value2() : () -> i64
      scf.condition(%1) %2, %3 : i32, i64
    } do {
    ^bb0(%arg0: i32, %arg1: i64):
      func.call @test_use(%arg0) : (i32) -> ()
      scf.yield
    }
    return %0#0 : i32
  }
}
",
        "module {
  func.func private @test_condition() -> i1
  func.func private @test_get_some_value() -> i32
  func.func private @test_get_some_value2() -> i64
  func.func private @test_use(i32)
  func.func @while_unused_result() -> i32 {
    %0 = scf.while : () -> i32 {
      %1 = func.call @test_condition() : () -> i1
      %2 = func.call @test_get_some_value() : () -> i32
      %3 = func.call @test_get_some_value2() : () -> i64
      scf.condition(%1) %2 : i32
    } do {
    ^bb0(%arg0: i32):
      func.call @test_use(%arg0) : (i32) -> ()
      scf.yield
    }
    return %0 : i32
  }
}
",
    );
}

#[test]
fn while_cmp_lhs() {
    check(
        "module {
  func.func private @test_val() -> i32
  func.func private @test_use(i1, i1, i32)
  func.func @while_cmp_lhs(%arg0: i32) {
    %0 = scf.while : () -> i32 {
      %1 = func.call @test_val() : () -> i32
      %2 = arith.cmpi ne, %1, %arg0 : i32
      scf.condition(%2) %1 : i32
    } do {
    ^bb0(%arg1: i32):
      %1 = arith.cmpi ne, %arg1, %arg0 : i32
      %2 = arith.cmpi eq, %arg1, %arg0 : i32
      func.call @test_use(%1, %2, %arg1) : (i1, i1, i32) -> ()
      scf.yield
    }
    return
  }
}
",
        "module {
  func.func private @test_val() -> i32
  func.func private @test_use(i1, i1, i32)
  func.func @while_cmp_lhs(%arg0: i32) {
    %false = arith.constant false
    %true = arith.constant true
    %0 = scf.while : () -> i32 {
      %1 = func.call @test_val() : () -> i32
      %2 = arith.cmpi ne, %1, %arg0 : i32
      scf.condition(%2) %1 : i32
    } do {
    ^bb0(%arg1: i32):
      func.call @test_use(%true, %false, %arg1) : (i1, i1, i32) -> ()
      scf.yield
    }
    return
  }
}
",
    );
}

#[test]
fn while_cmp_rhs() {
    check(
        "module {
  func.func private @test_val() -> i32
  func.func private @test_use(i1, i1, i32)
  func.func @while_cmp_rhs(%arg0: i32) {
    %0 = scf.while : () -> i32 {
      %1 = func.call @test_val() : () -> i32
      %2 = arith.cmpi ne, %arg0, %1 : i32
      scf.condition(%2) %1 : i32
    } do {
    ^bb0(%arg1: i32):
      %1 = arith.cmpi ne, %arg0, %arg1 : i32
      %2 = arith.cmpi eq, %arg0, %arg1 : i32
      func.call @test_use(%1, %2, %arg1) : (i1, i1, i32) -> ()
      scf.yield
    }
    return
  }
}
",
        "module {
  func.func private @test_val() -> i32
  func.func private @test_use(i1, i1, i32)
  func.func @while_cmp_rhs(%arg0: i32) {
    %false = arith.constant false
    %true = arith.constant true
    %0 = scf.while : () -> i32 {
      %1 = func.call @test_val() : () -> i32
      %2 = arith.cmpi ne, %arg0, %1 : i32
      scf.condition(%2) %1 : i32
    } do {
    ^bb0(%arg1: i32):
      func.call @test_use(%true, %false, %arg1) : (i1, i1, i32) -> ()
      scf.yield
    }
    return
  }
}
",
    );
}

#[test]
fn while_duplicated_res() {
    check(
        "module {
  func.func private @test_val() -> i32
  func.func private @test_condition() -> i1
  func.func private @test_use(i32, i32)
  func.func @while_duplicated_res() -> (i32, i32) {
    %0:2 = scf.while : () -> (i32, i32) {
      %1 = func.call @test_val() : () -> i32
      %2 = func.call @test_condition() : () -> i1
      scf.condition(%2) %1, %1 : i32, i32
    } do {
    ^bb0(%arg0: i32, %arg1: i32):
      func.call @test_use(%arg0, %arg1) : (i32, i32) -> ()
      scf.yield
    }
    return %0#0, %0#1 : i32, i32
  }
}
",
        "module {
  func.func private @test_val() -> i32
  func.func private @test_condition() -> i1
  func.func private @test_use(i32, i32)
  func.func @while_duplicated_res() -> (i32, i32) {
    %0 = scf.while : () -> i32 {
      %1 = func.call @test_val() : () -> i32
      %2 = func.call @test_condition() : () -> i1
      scf.condition(%2) %1 : i32
    } do {
    ^bb0(%arg0: i32):
      func.call @test_use(%arg0, %arg0) : (i32, i32) -> ()
      scf.yield
    }
    return %0, %0 : i32, i32
  }
}
",
    );
}

#[test]
fn while_unused_arg1() {
    check(
        "module {
  func.func private @test_condition(i32) -> i1
  func.func private @test_use(i32) -> i32
  func.func @while_unused_arg1(%arg0: i32, %arg1: f64) -> i32 {
    %0 = scf.while (%arg2 = %arg0, %arg3 = %arg1) : (i32, f64) -> i32 {
      %1 = func.call @test_condition(%arg2) : (i32) -> i1
      scf.condition(%1) %arg2 : i32
    } do {
    ^bb0(%arg2: i32):
      %1 = func.call @test_use(%arg2) : (i32) -> i32
      scf.yield %1, %arg1 : i32, f64
    }
    return %0 : i32
  }
}
",
        "module {
  func.func private @test_condition(i32) -> i1
  func.func private @test_use(i32) -> i32
  func.func @while_unused_arg1(%arg0: i32, %arg1: f64) -> i32 {
    %0 = scf.while (%arg2 = %arg0) : (i32) -> i32 {
      %1 = func.call @test_condition(%arg2) : (i32) -> i1
      scf.condition(%1) %arg2 : i32
    } do {
    ^bb0(%arg2: i32):
      %1 = func.call @test_use(%arg2) : (i32) -> i32
      scf.yield %1 : i32
    }
    return %0 : i32
  }
}
",
    );
}

#[test]
fn while_unused_arg2() {
    check(
        "module {
  func.func private @test_val() -> i32
  func.func private @test_condition() -> i1
  func.func private @test_use(i32)
  func.func private @test_val1() -> i32
  func.func @while_unused_arg2(%arg0: i32) -> i32 {
    %0 = scf.while (%arg1 = %arg0) : (i32) -> i32 {
      %1 = func.call @test_val() : () -> i32
      %2 = func.call @test_condition() : () -> i1
      scf.condition(%2) %1 : i32
    } do {
    ^bb0(%arg1: i32):
      func.call @test_use(%arg1) : (i32) -> ()
      %1 = func.call @test_val1() : () -> i32
      scf.yield %1 : i32
    }
    return %0 : i32
  }
}
",
        "module {
  func.func private @test_val() -> i32
  func.func private @test_condition() -> i1
  func.func private @test_use(i32)
  func.func private @test_val1() -> i32
  func.func @while_unused_arg2(%arg0: i32) -> i32 {
    %0 = scf.while : () -> i32 {
      %1 = func.call @test_val() : () -> i32
      %2 = func.call @test_condition() : () -> i1
      scf.condition(%2) %1 : i32
    } do {
    ^bb0(%arg1: i32):
      func.call @test_use(%arg1) : (i32) -> ()
      %1 = func.call @test_val1() : () -> i32
      scf.yield
    }
    return %0 : i32
  }
}
",
    );
}

#[test]
fn test_align_args() {
    check(
        "module {
  func.func private @test_test() -> f32
  func.func private @test_test2() -> i32
  func.func private @test_test3() -> i64
  func.func private @test_test4() -> i1
  func.func private @test_test5(i64) -> f32
  func.func private @test_test6(f32) -> i32
  func.func private @test_test7(i32) -> i64
  func.func @test_align_args() -> (i64, f32, i32) {
    %0 = call @test_test() : () -> f32
    %1 = call @test_test2() : () -> i32
    %2 = call @test_test3() : () -> i64
    %3:3 = scf.while (%arg0 = %0, %arg1 = %1, %arg2 = %2) : (f32, i32, i64) -> (i64, f32, i32) {
      %4 = func.call @test_test4() : () -> i1
      scf.condition(%4) %arg2, %arg0, %arg1 : i64, f32, i32
    } do {
    ^bb0(%arg0: i64, %arg1: f32, %arg2: i32):
      %4 = func.call @test_test5(%arg0) : (i64) -> f32
      %5 = func.call @test_test6(%arg1) : (f32) -> i32
      %6 = func.call @test_test7(%arg2) : (i32) -> i64
      scf.yield %4, %5, %6 : f32, i32, i64
    }
    return %3#0, %3#1, %3#2 : i64, f32, i32
  }
}
",
        "module {
  func.func private @test_test() -> f32
  func.func private @test_test2() -> i32
  func.func private @test_test3() -> i64
  func.func private @test_test4() -> i1
  func.func private @test_test5(i64) -> f32
  func.func private @test_test6(f32) -> i32
  func.func private @test_test7(i32) -> i64
  func.func @test_align_args() -> (i64, f32, i32) {
    %0 = call @test_test() : () -> f32
    %1 = call @test_test2() : () -> i32
    %2 = call @test_test3() : () -> i64
    %3:3 = scf.while (%arg0 = %0, %arg1 = %1, %arg2 = %2) : (f32, i32, i64) -> (f32, i32, i64) {
      %4 = func.call @test_test4() : () -> i1
      scf.condition(%4) %arg0, %arg1, %arg2 : f32, i32, i64
    } do {
    ^bb0(%arg0: f32, %arg1: i32, %arg2: i64):
      %4 = func.call @test_test5(%arg2) : (i64) -> f32
      %5 = func.call @test_test6(%arg0) : (f32) -> i32
      %6 = func.call @test_test7(%arg1) : (i32) -> i64
      scf.yield %4, %5, %6 : f32, i32, i64
    }
    return %3#2, %3#0, %3#1 : i64, f32, i32
  }
}
",
    );
}

#[test]
fn combineifs() {
    check(
        "module {
  func.func private @test_firstCodeTrue() -> i32
  func.func private @test_firstCodeFalse() -> i32
  func.func private @test_secondCodeTrue() -> i32
  func.func private @test_secondCodeFalse() -> i32
  func.func @combineIfs(%arg0: i1, %arg1: i64) -> (i32, i32) {
    %0 = scf.if %arg0 -> (i32) {
      %2 = func.call @test_firstCodeTrue() : () -> i32
      scf.yield %2 : i32
    } else {
      %2 = func.call @test_firstCodeFalse() : () -> i32
      scf.yield %2 : i32
    }
    %1 = scf.if %arg0 -> (i32) {
      %2 = func.call @test_secondCodeTrue() : () -> i32
      scf.yield %2 : i32
    } else {
      %2 = func.call @test_secondCodeFalse() : () -> i32
      scf.yield %2 : i32
    }
    return %0, %1 : i32, i32
  }
}
",
        "module {
  func.func private @test_firstCodeTrue() -> i32
  func.func private @test_firstCodeFalse() -> i32
  func.func private @test_secondCodeTrue() -> i32
  func.func private @test_secondCodeFalse() -> i32
  func.func @combineIfs(%arg0: i1, %arg1: i64) -> (i32, i32) {
    %0:2 = scf.if %arg0 -> (i32, i32) {
      %1 = func.call @test_firstCodeTrue() : () -> i32
      %2 = func.call @test_secondCodeTrue() : () -> i32
      scf.yield %1, %2 : i32, i32
    } else {
      %1 = func.call @test_firstCodeFalse() : () -> i32
      %2 = func.call @test_secondCodeFalse() : () -> i32
      scf.yield %1, %2 : i32, i32
    }
    return %0#0, %0#1 : i32, i32
  }
}
",
    );
}

#[test]
fn combineifs2() {
    check(
        "module {
  func.func private @test_firstCodeTrue()
  func.func private @test_secondCodeTrue() -> i32
  func.func private @test_secondCodeFalse() -> i32
  func.func @combineIfs2(%arg0: i1, %arg1: i64) -> i32 {
    scf.if %arg0 {
      func.call @test_firstCodeTrue() : () -> ()
    }
    %0 = scf.if %arg0 -> (i32) {
      %1 = func.call @test_secondCodeTrue() : () -> i32
      scf.yield %1 : i32
    } else {
      %1 = func.call @test_secondCodeFalse() : () -> i32
      scf.yield %1 : i32
    }
    return %0 : i32
  }
}
",
        "module {
  func.func private @test_firstCodeTrue()
  func.func private @test_secondCodeTrue() -> i32
  func.func private @test_secondCodeFalse() -> i32
  func.func @combineIfs2(%arg0: i1, %arg1: i64) -> i32 {
    %0 = scf.if %arg0 -> (i32) {
      func.call @test_firstCodeTrue() : () -> ()
      %1 = func.call @test_secondCodeTrue() : () -> i32
      scf.yield %1 : i32
    } else {
      %1 = func.call @test_secondCodeFalse() : () -> i32
      scf.yield %1 : i32
    }
    return %0 : i32
  }
}
",
    );
}

#[test]
fn combineifs3() {
    check(
        "module {
  func.func private @test_firstCodeTrue() -> i32
  func.func private @test_firstCodeFalse() -> i32
  func.func private @test_secondCodeTrue()
  func.func @combineIfs3(%arg0: i1, %arg1: i64) -> i32 {
    %0 = scf.if %arg0 -> (i32) {
      %1 = func.call @test_firstCodeTrue() : () -> i32
      scf.yield %1 : i32
    } else {
      %1 = func.call @test_firstCodeFalse() : () -> i32
      scf.yield %1 : i32
    }
    scf.if %arg0 {
      func.call @test_secondCodeTrue() : () -> ()
    }
    return %0 : i32
  }
}
",
        "module {
  func.func private @test_firstCodeTrue() -> i32
  func.func private @test_firstCodeFalse() -> i32
  func.func private @test_secondCodeTrue()
  func.func @combineIfs3(%arg0: i1, %arg1: i64) -> i32 {
    %0 = scf.if %arg0 -> (i32) {
      %1 = func.call @test_firstCodeTrue() : () -> i32
      func.call @test_secondCodeTrue() : () -> ()
      scf.yield %1 : i32
    } else {
      %1 = func.call @test_firstCodeFalse() : () -> i32
      scf.yield %1 : i32
    }
    return %0 : i32
  }
}
",
    );
}

#[test]
fn combineifs4() {
    check(
        "module {
  func.func private @test_firstCodeTrue()
  func.func private @test_secondCodeTrue()
  func.func @combineIfs4(%arg0: i1, %arg1: i64) {
    scf.if %arg0 {
      func.call @test_firstCodeTrue() : () -> ()
    }
    scf.if %arg0 {
      func.call @test_secondCodeTrue() : () -> ()
    }
    return
  }
}
",
        "module {
  func.func private @test_firstCodeTrue()
  func.func private @test_secondCodeTrue()
  func.func @combineIfs4(%arg0: i1, %arg1: i64) {
    scf.if %arg0 {
      func.call @test_firstCodeTrue() : () -> ()
      func.call @test_secondCodeTrue() : () -> ()
    }
    return
  }
}
",
    );
}

#[test]
fn combineifsused() {
    check(
        "module {
  func.func private @test_firstCodeTrue() -> i32
  func.func private @test_firstCodeFalse() -> i32
  func.func private @test_secondCodeTrue(i32) -> i32
  func.func private @test_secondCodeFalse(i32) -> i32
  func.func @combineIfsUsed(%arg0: i1, %arg1: i64) -> (i32, i32) {
    %0 = scf.if %arg0 -> (i32) {
      %2 = func.call @test_firstCodeTrue() : () -> i32
      scf.yield %2 : i32
    } else {
      %2 = func.call @test_firstCodeFalse() : () -> i32
      scf.yield %2 : i32
    }
    %1 = scf.if %arg0 -> (i32) {
      %2 = func.call @test_secondCodeTrue(%0) : (i32) -> i32
      scf.yield %2 : i32
    } else {
      %2 = func.call @test_secondCodeFalse(%0) : (i32) -> i32
      scf.yield %2 : i32
    }
    return %0, %1 : i32, i32
  }
}
",
        "module {
  func.func private @test_firstCodeTrue() -> i32
  func.func private @test_firstCodeFalse() -> i32
  func.func private @test_secondCodeTrue(i32) -> i32
  func.func private @test_secondCodeFalse(i32) -> i32
  func.func @combineIfsUsed(%arg0: i1, %arg1: i64) -> (i32, i32) {
    %0:2 = scf.if %arg0 -> (i32, i32) {
      %1 = func.call @test_firstCodeTrue() : () -> i32
      %2 = func.call @test_secondCodeTrue(%1) : (i32) -> i32
      scf.yield %1, %2 : i32, i32
    } else {
      %1 = func.call @test_firstCodeFalse() : () -> i32
      %2 = func.call @test_secondCodeFalse(%1) : (i32) -> i32
      scf.yield %1, %2 : i32, i32
    }
    return %0#0, %0#1 : i32, i32
  }
}
",
    );
}

#[test]
fn combineifsnot() {
    check(
        "module {
  func.func private @test_firstCodeTrue()
  func.func private @test_secondCodeTrue()
  func.func @combineIfsNot(%arg0: i1, %arg1: i64) {
    %true = arith.constant true
    %0 = arith.xori %arg0, %true : i1
    scf.if %arg0 {
      func.call @test_firstCodeTrue() : () -> ()
    }
    scf.if %0 {
      func.call @test_secondCodeTrue() : () -> ()
    }
    return
  }
}
",
        "module {
  func.func private @test_firstCodeTrue()
  func.func private @test_secondCodeTrue()
  func.func @combineIfsNot(%arg0: i1, %arg1: i64) {
    scf.if %arg0 {
      func.call @test_firstCodeTrue() : () -> ()
    } else {
      func.call @test_secondCodeTrue() : () -> ()
    }
    return
  }
}
",
    );
}

#[test]
fn combineifsnot2() {
    check(
        "module {
  func.func private @test_firstCodeTrue()
  func.func private @test_secondCodeTrue()
  func.func @combineIfsNot2(%arg0: i1, %arg1: i64) {
    %true = arith.constant true
    %0 = arith.xori %arg0, %true : i1
    scf.if %0 {
      func.call @test_firstCodeTrue() : () -> ()
    }
    scf.if %arg0 {
      func.call @test_secondCodeTrue() : () -> ()
    }
    return
  }
}
",
        "module {
  func.func private @test_firstCodeTrue()
  func.func private @test_secondCodeTrue()
  func.func @combineIfsNot2(%arg0: i1, %arg1: i64) {
    scf.if %arg0 {
      func.call @test_secondCodeTrue() : () -> ()
    } else {
      func.call @test_firstCodeTrue() : () -> ()
    }
    return
  }
}
",
    );
}

#[test]
fn execute_region_under_func_no_inline() {
    check(
        "module {
  func.func private @test_foo()
  func.func private @test_val() -> i64
  func.func private @test_bar(i64)
  func.func @execute_region_under_func_no_inline() {
    call @test_foo() : () -> ()
    %0 = scf.execute_region -> i64 no_inline {
      %1 = func.call @test_val() : () -> i64
      scf.yield %1 : i64
    }
    call @test_bar(%0) : (i64) -> ()
    return
  }
}
",
        "module {
  func.func private @test_foo()
  func.func private @test_val() -> i64
  func.func private @test_bar(i64)
  func.func @execute_region_under_func_no_inline() {
    call @test_foo() : () -> ()
    %0 = scf.execute_region -> i64 no_inline {
      %1 = func.call @test_val() : () -> i64
      scf.yield %1 : i64
    }
    call @test_bar(%0) : (i64) -> ()
    return
  }
}
",
    );
}

#[test]
fn func_execute_region_inline() {
    check(
        "module {
  func.func private @test_foo()
  func.func private @test_cmp() -> i1
  func.func private @test_val1() -> i64
  func.func private @test_val2() -> i64
  func.func private @test_bar(i64)
  func.func @func_execute_region_inline() {
    call @test_foo() : () -> ()
    %0 = scf.execute_region -> i64 {
      %1 = func.call @test_cmp() : () -> i1
      cf.cond_br %1, ^bb1, ^bb2
    ^bb1:  // pred: ^bb0
      %2 = func.call @test_val1() : () -> i64
      cf.br ^bb3(%2 : i64)
    ^bb2:  // pred: ^bb0
      %3 = func.call @test_val2() : () -> i64
      cf.br ^bb3(%3 : i64)
    ^bb3(%4: i64):  // 2 preds: ^bb1, ^bb2
      scf.yield %4 : i64
    }
    call @test_bar(%0) : (i64) -> ()
    return
  }
}
",
        "module {
  func.func private @test_foo()
  func.func private @test_cmp() -> i1
  func.func private @test_val1() -> i64
  func.func private @test_val2() -> i64
  func.func private @test_bar(i64)
  func.func @func_execute_region_inline() {
    call @test_foo() : () -> ()
    %0 = call @test_cmp() : () -> i1
    cf.cond_br %0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    %1 = call @test_val1() : () -> i64
    cf.br ^bb3(%1 : i64)
  ^bb2:  // pred: ^bb0
    %2 = call @test_val2() : () -> i64
    cf.br ^bb3(%2 : i64)
  ^bb3(%3: i64):  // 2 preds: ^bb1, ^bb2
    call @test_bar(%3) : (i64) -> ()
    return
  }
}
",
    );
}

#[test]
fn func_execute_region_inline_multi_yield() {
    check(
        "module {
  func.func private @test_foo()
  func.func private @test_cmp() -> i1
  func.func private @test_val1() -> i64
  func.func private @test_val2() -> i64
  func.func private @test_bar(i64)
  func.func @func_execute_region_inline_multi_yield() {
    call @test_foo() : () -> ()
    %0 = scf.execute_region -> i64 {
      %1 = func.call @test_cmp() : () -> i1
      cf.cond_br %1, ^bb1, ^bb2
    ^bb1:  // pred: ^bb0
      %2 = func.call @test_val1() : () -> i64
      scf.yield %2 : i64
    ^bb2:  // pred: ^bb0
      %3 = func.call @test_val2() : () -> i64
      scf.yield %3 : i64
    }
    call @test_bar(%0) : (i64) -> ()
    return
  }
}
",
        "module {
  func.func private @test_foo()
  func.func private @test_cmp() -> i1
  func.func private @test_val1() -> i64
  func.func private @test_val2() -> i64
  func.func private @test_bar(i64)
  func.func @func_execute_region_inline_multi_yield() {
    call @test_foo() : () -> ()
    %0 = call @test_cmp() : () -> i1
    cf.cond_br %0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    %1 = call @test_val1() : () -> i64
    cf.br ^bb3(%1 : i64)
  ^bb2:  // pred: ^bb0
    %2 = call @test_val2() : () -> i64
    cf.br ^bb3(%2 : i64)
  ^bb3(%3: i64):  // 2 preds: ^bb1, ^bb2
    call @test_bar(%3) : (i64) -> ()
    return
  }
}
",
    );
}

#[test]
fn index_switch_fold() {
    check(
        "module {
  func.func @index_switch_fold() -> (f32, f32) {
    %c1 = arith.constant 1 : index
    %0 = scf.index_switch %c1 -> f32 
    case 1 {
      %cst = arith.constant 1.000000e+00 : f32
      scf.yield %cst : f32
    }
    default {
      %cst = arith.constant 4.200000e+01 : f32
      scf.yield %cst : f32
    }
    %c2 = arith.constant 2 : index
    %1 = scf.index_switch %c2 -> f32 
    case 0 {
      %cst = arith.constant 0.000000e+00 : f32
      scf.yield %cst : f32
    }
    default {
      %cst = arith.constant 4.200000e+01 : f32
      scf.yield %cst : f32
    }
    return %0, %1 : f32, f32
  }
}
",
        "module {
  func.func @index_switch_fold() -> (f32, f32) {
    %cst = arith.constant 1.000000e+00 : f32
    %cst_0 = arith.constant 4.200000e+01 : f32
    return %cst, %cst_0 : f32, f32
  }
}
",
    );
}

#[test]
fn index_switch_fold_no_res() {
    check(
        "module {
  func.func private @test_op()
  func.func @index_switch_fold_no_res() {
    %c1 = arith.constant 1 : index
    scf.index_switch %c1 
    case 0 {
      scf.yield
    }
    default {
      func.call @test_op() : () -> ()
    }
    return
  }
}
",
        "module {
  func.func private @test_op()
  func.func @index_switch_fold_no_res() {
    call @test_op() : () -> ()
    return
  }
}
",
    );
}

/// MLIR 的 `while_move_if_down`：原用例里的 `test.alloca_scope_region` 换成了 `scf.execute_region no_inline`
#[test]
fn while_move_if_down() {
    check(
        "module {
  func.func private @test_v(i32)
  func.func private @test_get() -> i32
  func.func private @test_cond() -> i1
  func.func @while_move_if_down() -> i32 {
    %0 = call @test_get() : () -> i32
    %1 = scf.while : () -> i32 {
      %2 = func.call @test_get() : () -> i32
      %3 = func.call @test_get() : () -> i32
      %4 = func.call @test_get() : () -> i32
      %5 = func.call @test_cond() : () -> i1
      %6 = scf.if %5 -> (i32) {
        func.call @test_v(%0) : (i32) -> ()
        func.call @test_v(%2) : (i32) -> ()
        scf.execute_region no_inline {
          func.call @test_v(%3) : (i32) -> ()
          scf.yield
        }
        %7 = func.call @test_get() : () -> i32
        scf.yield %7 : i32
      } else {
        scf.yield %4 : i32
      }
      scf.condition(%5) %6 : i32
    } do {
    ^bb0(%arg0: i32):
      func.call @test_v(%arg0) : (i32) -> ()
      scf.yield
    }
    return %1 : i32
  }
}
",
        "module {
  func.func private @test_v(i32)
  func.func private @test_get() -> i32
  func.func private @test_cond() -> i1
  func.func @while_move_if_down() -> i32 {
    %0 = call @test_get() : () -> i32
    %1:3 = scf.while : () -> (i32, i32, i32) {
      %2 = func.call @test_get() : () -> i32
      %3 = func.call @test_get() : () -> i32
      %4 = func.call @test_get() : () -> i32
      %5 = func.call @test_cond() : () -> i1
      scf.condition(%5) %4, %2, %3 : i32, i32, i32
    } do {
    ^bb0(%arg0: i32, %arg1: i32, %arg2: i32):
      func.call @test_v(%0) : (i32) -> ()
      func.call @test_v(%arg1) : (i32) -> ()
      scf.execute_region no_inline {
        func.call @test_v(%arg2) : (i32) -> ()
        scf.yield
      }
      %2 = func.call @test_get() : () -> i32
      func.call @test_v(%2) : (i32) -> ()
      scf.yield
    }
    return %1#0 : i32
  }
}
",
    );
}
