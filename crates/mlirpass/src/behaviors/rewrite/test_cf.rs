//! cf 方言的改写规则：各用例跑 canonicalize，期望输出逐字取自 mlir-opt --canonicalize（LLVM 23.1.5）。
//! 用例取自 MLIR 的 `test/Dialect/ControlFlow/canonicalize.mlir`（用了未注册 op 的改用 `cf.assert` 等代替）。

use mlircontext::StaticSingleAssignment;
use mlircontext::Context;
use mlirformat::dialects::{arith, cf, func, ub};
use mlirformat::{Dialect, Dialects};

use crate::{Behaviors, Canonicalize, PassCx, PassManager};

fn setup() -> (Context, Dialects) {
    let mut f = func::FuncDialect::default();
    f.register_op::<func::FuncOp>();
    f.register_op::<func::Return>();
    let mut a = arith::ArithDialect::default();
    a.register_op::<arith::Constant>();
    a.register_op::<arith::AddI>();
    a.register_op::<arith::XOrI>();
    a.register_op::<arith::CmpI>();
    a.register_op::<arith::Select>();
    let mut c = cf::CfDialect::default();
    c.register_op::<cf::Assert>();
    c.register_op::<cf::Br>();
    c.register_op::<cf::CondBr>();
    c.register_op::<cf::Switch>();
    let mut u = ub::UbDialect::default();
    u.register_op::<ub::UnreachableOp>();
    let mut d = Dialects::new();
    d.add(f);
    d.add(a);
    d.add(c);
    d.add(u);
    let mut ctx = Context::new();
    d.declare(&mut ctx);
    (ctx, d)
}

fn check(src: &str, want: &str) {
    let (ctx, ds) = setup();
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let b = Behaviors::upstream(&ds);
    PassManager::on("func.func").add(Canonicalize::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds, &b)), &mut ssa).unwrap();
    assert_eq!(ds.print((&crate::test_exec(), &ctx), &ssa, false), want);
}

#[test]
fn br_folding() {
    check(
        "func.func @br_folding() -> i32 {
  %c0_i32 = arith.constant 0 : i32
  cf.br ^bb1(%c0_i32 : i32)
^bb1(%0: i32):  // pred: ^bb0
  return %0 : i32
}
",
        "func.func @br_folding() -> i32 {
  %c0_i32 = arith.constant 0 : i32
  return %c0_i32 : i32
}
",
    );
}

#[test]
fn cond_br_folding() {
    check(
        "func.func @cond_br_folding(%arg0: i1, %arg1: i32) {
  %false = arith.constant false
  %true = arith.constant true
  cf.cond_br %arg0, ^bb1, ^bb2(%arg1 : i32)
^bb1:  // pred: ^bb0
  cf.cond_br %true, ^bb3, ^bb2(%arg1 : i32)
^bb2(%0: i32):  // 3 preds: ^bb0, ^bb1, ^bb2
  cf.cond_br %false, ^bb2(%0 : i32), ^bb3
^bb3:  // 2 preds: ^bb1, ^bb2
  return
}
",
        "func.func @cond_br_folding(%arg0: i1, %arg1: i32) {
  return
}
",
    );
}

#[test]
fn cond_br_same_successor() {
    check(
        "func.func @cond_br_same_successor(%arg0: i1, %arg1: i32) {
  cf.cond_br %arg0, ^bb1(%arg1 : i32), ^bb1(%arg1 : i32)
^bb1(%0: i32):  // 2 preds: ^bb0, ^bb0
  return
}
",
        "func.func @cond_br_same_successor(%arg0: i1, %arg1: i32) {
  return
}
",
    );
}

#[test]
fn cond_br_same_successor_insert_select() {
    check(
        "func.func @cond_br_same_successor_insert_select(%arg0: i1, %arg1: i32, %arg2: i32, %arg3: tensor<2xi32>, %arg4: tensor<2xi32>) -> (i32, tensor<2xi32>) {
  cf.cond_br %arg0, ^bb1(%arg1, %arg3 : i32, tensor<2xi32>), ^bb1(%arg2, %arg4 : i32, tensor<2xi32>)
^bb1(%0: i32, %1: tensor<2xi32>):  // 2 preds: ^bb0, ^bb0
  return %0, %1 : i32, tensor<2xi32>
}
",
        "func.func @cond_br_same_successor_insert_select(%arg0: i1, %arg1: i32, %arg2: i32, %arg3: tensor<2xi32>, %arg4: tensor<2xi32>) -> (i32, tensor<2xi32>) {
  %0 = arith.select %arg0, %arg1, %arg2 : i32
  %1 = arith.select %arg0, %arg3, %arg4 : tensor<2xi32>
  return %0, %1 : i32, tensor<2xi32>
}
",
    );
}

#[test]
fn cond_br_and_br_folding() {
    check(
        "func.func @cond_br_and_br_folding(%arg0: i32) {
  %false = arith.constant false
  %true = arith.constant true
  cf.cond_br %true, ^bb2, ^bb1(%arg0 : i32)
^bb1(%0: i32):  // 2 preds: ^bb0, ^bb1
  cf.cond_br %false, ^bb1(%0 : i32), ^bb2
^bb2:  // 2 preds: ^bb0, ^bb1
  return
}
",
        "func.func @cond_br_and_br_folding(%arg0: i32) {
  return
}
",
    );
}

#[test]
fn cond_br_passthrough_weights() {
    check(
        "func.func @cond_br_passthrough_weights(%arg0: i32, %arg1: i32, %arg2: i1) -> i32 {
  cf.cond_br %arg2 weights([30, 70]), ^bb1, ^bb2
^bb1:  // pred: ^bb0
  cf.br ^bb3
^bb2:  // pred: ^bb0
  cf.br ^bb4
^bb3:  // pred: ^bb1
  return %arg0 : i32
^bb4:  // pred: ^bb2
  return %arg1 : i32
}
",
        "func.func @cond_br_passthrough_weights(%arg0: i32, %arg1: i32, %arg2: i1) -> i32 {
  cf.cond_br %arg2 weights([30, 70]), ^bb1, ^bb2
^bb1:  // pred: ^bb0
  return %arg0 : i32
^bb2:  // pred: ^bb0
  return %arg1 : i32
}
",
    );
}

#[test]
fn cond_br_passthrough() {
    check(
        "func.func @cond_br_passthrough(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i1) -> (i32, i32) {
  cf.cond_br %arg3, ^bb1(%arg0 : i32), ^bb2(%arg2, %arg2 : i32, i32)
^bb1(%0: i32):  // pred: ^bb0
  cf.br ^bb2(%0, %arg1 : i32, i32)
^bb2(%1: i32, %2: i32):  // 2 preds: ^bb0, ^bb1
  return %1, %2 : i32, i32
}
",
        "func.func @cond_br_passthrough(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i1) -> (i32, i32) {
  %0 = arith.select %arg3, %arg0, %arg2 : i32
  %1 = arith.select %arg3, %arg1, %arg2 : i32
  return %0, %1 : i32, i32
}
",
    );
}

#[test]
fn cycle_2_blocks() {
    check(
        "func.func @cycle_2_blocks() {
  cf.br ^bb1
^bb1:  // 2 preds: ^bb0, ^bb2
  cf.br ^bb2
^bb2:  // pred: ^bb1
  cf.br ^bb1
}
",
        "func.func @cycle_2_blocks() {
  cf.br ^bb1
^bb1:  // 2 preds: ^bb0, ^bb1
  cf.br ^bb1
}
",
    );
}

#[test]
fn no_cycle_2_blocks() {
    check(
        "func.func @no_cycle_2_blocks() -> i32 {
  cf.br ^bb1
^bb1:  // pred: ^bb0
  cf.br ^bb2
^bb2:  // pred: ^bb1
  cf.br ^bb3
^bb3:  // pred: ^bb2
  %c1_i32 = arith.constant 1 : i32
  return %c1_i32 : i32
}
",
        "func.func @no_cycle_2_blocks() -> i32 {
  %c1_i32 = arith.constant 1 : i32
  return %c1_i32 : i32
}
",
    );
}

#[test]
fn cycle_4_blocks() {
    check(
        "func.func @cycle_4_blocks() {
  cf.br ^bb1
^bb1:  // 2 preds: ^bb0, ^bb4
  cf.br ^bb2
^bb2:  // pred: ^bb1
  cf.br ^bb3
^bb3:  // pred: ^bb2
  cf.br ^bb4
^bb4:  // pred: ^bb3
  cf.br ^bb1
}
",
        "func.func @cycle_4_blocks() {
  cf.br ^bb1
^bb1:  // 2 preds: ^bb0, ^bb1
  cf.br ^bb1
}
",
    );
}

#[test]
fn no_cycle_4_blocks() {
    check(
        "func.func @no_cycle_4_blocks() -> i32 {
  cf.br ^bb1
^bb1:  // pred: ^bb0
  cf.br ^bb2
^bb2:  // pred: ^bb1
  cf.br ^bb3
^bb3:  // pred: ^bb2
  cf.br ^bb4
^bb4:  // pred: ^bb3
  cf.br ^bb5
^bb5:  // pred: ^bb4
  %c1_i32 = arith.constant 1 : i32
  return %c1_i32 : i32
}
",
        "func.func @no_cycle_4_blocks() -> i32 {
  %c1_i32 = arith.constant 1 : i32
  return %c1_i32 : i32
}
",
    );
}

#[test]
fn delayed_3_cycle() {
    check(
        "func.func @delayed_3_cycle() {
  cf.br ^bb1
^bb1:  // pred: ^bb0
  cf.br ^bb2
^bb2:  // pred: ^bb1
  cf.br ^bb3
^bb3:  // 2 preds: ^bb2, ^bb5
  cf.br ^bb4
^bb4:  // pred: ^bb3
  cf.br ^bb5
^bb5:  // pred: ^bb4
  cf.br ^bb3
}
",
        "func.func @delayed_3_cycle() {
  cf.br ^bb1
^bb1:  // 2 preds: ^bb0, ^bb1
  cf.br ^bb1
}
",
    );
}

#[test]
fn cycle_1_block() {
    check(
        "func.func @cycle_1_block() {
  cf.br ^bb1
^bb1:  // pred: ^bb0
  cf.br ^bb2
^bb2:  // 2 preds: ^bb1, ^bb2
  cf.br ^bb2
}
",
        "func.func @cycle_1_block() {
  cf.br ^bb1
^bb1:  // 2 preds: ^bb0, ^bb1
  cf.br ^bb1
}
",
    );
}

#[test]
fn unsimplified_cycle_1() {
    check(
        "func.func @unsimplified_cycle_1(%arg0: i1) {
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  cf.br ^bb2
^bb2:  // 2 preds: ^bb0, ^bb1
  cf.br ^bb3
^bb3:  // 2 preds: ^bb2, ^bb4
  cf.br ^bb4
^bb4:  // pred: ^bb3
  cf.br ^bb3
}
",
        "func.func @unsimplified_cycle_1(%arg0: i1) {
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  cf.br ^bb2
^bb2:  // 2 preds: ^bb0, ^bb1
  cf.br ^bb3
^bb3:  // 2 preds: ^bb2, ^bb3
  cf.br ^bb3
}
",
    );
}

#[test]
fn unsimplified_cycle_2() {
    check(
        "func.func @unsimplified_cycle_2(%arg0: i1) {
  cf.cond_br %arg0, ^bb1, ^bb7
^bb1:  // 2 preds: ^bb0, ^bb7
  cf.br ^bb2 {F}
^bb2:  // pred: ^bb1
  cf.br ^bb3 {A}
^bb3:  // 2 preds: ^bb2, ^bb6
  cf.br ^bb4 {B}
^bb4:  // pred: ^bb3
  cf.br ^bb5 {C}
^bb5:  // pred: ^bb4
  cf.br ^bb6 {D}
^bb6:  // pred: ^bb5
  cf.br ^bb3 {E}
^bb7:  // pred: ^bb0
  cf.br ^bb1
}
",
        "func.func @unsimplified_cycle_2(%arg0: i1) {
  cf.cond_br %arg0, ^bb1, ^bb3
^bb1:  // 2 preds: ^bb0, ^bb3
  cf.br ^bb2 {A}
^bb2:  // 2 preds: ^bb1, ^bb2
  cf.br ^bb2 {E}
^bb3:  // pred: ^bb0
  cf.br ^bb1
}
",
    );
}

#[test]
fn drop_unreachable_branch_2() {
    check(
        "func.func @drop_unreachable_branch_2(%arg0: i1) {
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  ub.unreachable
^bb2:  // pred: ^bb0
  ub.unreachable
}
",
        "func.func @drop_unreachable_branch_2(%arg0: i1) {
  ub.unreachable
}
",
    );
}

#[test]
fn no_merge_self_arg_loop() {
    check(
        "func.func @no_merge_self_arg_loop(%arg0: i1) -> i1 {
  %true = arith.constant true
  cf.br ^bb1(%true : i1)
^bb1(%0: i1):  // pred: ^bb0
  cf.cond_br %0, ^bb4(%true : i1), ^bb2(%arg0, %true : i1, i1)
^bb2(%1: i1, %2: i1):  // 2 preds: ^bb1, ^bb3
  cf.cond_br %1, ^bb3, ^bb4(%2 : i1)
^bb3:  // pred: ^bb2
  cf.br ^bb2(%arg0, %2 : i1, i1)
^bb4(%3: i1):  // 2 preds: ^bb1, ^bb2
  return %3 : i1
}
",
        "func.func @no_merge_self_arg_loop(%arg0: i1) -> i1 {
  %true = arith.constant true
  return %true : i1
}
",
    );
}

#[test]
fn assert_true() {
    check(
        "func.func @assert_true(%arg0: i1) {
  %true = arith.constant true
  cf.assert %true, \"Computer says no\"
  cf.assert %arg0, \"Computer says no\"
  return
}
",
        "func.func @assert_true(%arg0: i1) {
  cf.assert %arg0, \"Computer says no\"
  return
}
",
    );
}

#[test]
fn branch_cond_prop() {
    check(
        "func.func @branch_cond_prop(%arg0: i1, %arg1: i1) -> i1 {
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  cf.assert %arg0, \"t\"
  %0 = arith.xori %arg0, %arg1 : i1
  cf.br ^bb3(%0 : i1)
^bb2:  // pred: ^bb0
  cf.assert %arg0, \"f\"
  cf.br ^bb3(%arg1 : i1)
^bb3(%1: i1):  // 2 preds: ^bb1, ^bb2
  return %1 : i1
}
",
        "func.func @branch_cond_prop(%arg0: i1, %arg1: i1) -> i1 {
  %true = arith.constant true
  %false = arith.constant false
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  %0 = arith.xori %arg1, %true : i1
  cf.br ^bb3(%0 : i1)
^bb2:  // pred: ^bb0
  cf.assert %false, \"f\"
  cf.br ^bb3(%arg1 : i1)
^bb3(%1: i1):  // 2 preds: ^bb1, ^bb2
  return %1 : i1
}
",
    );
}

#[test]
fn same_cond() {
    check(
        "func.func @same_cond(%arg0: i1, %arg1: i1) {
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  cf.assert %arg1, \"1\"
  cf.cond_br %arg0, ^bb3, ^bb2
^bb2:  // 2 preds: ^bb0, ^bb1
  cf.assert %arg1, \"2\"
  return
^bb3:  // pred: ^bb1
  return
}
",
        "func.func @same_cond(%arg0: i1, %arg1: i1) {
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  cf.assert %arg1, \"1\"
  return
^bb2:  // pred: ^bb0
  cf.assert %arg1, \"2\"
  return
}
",
    );
}

#[test]
fn uniform_arg() {
    check(
        "func.func @uniform_arg(%arg0: i1, %arg1: i32, %arg2: i1) -> i32 {
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  cf.assert %arg2, \"a\"
  cf.br ^bb3(%arg1 : i32)
^bb2:  // pred: ^bb0
  cf.assert %arg2, \"b\"
  cf.br ^bb3(%arg1 : i32)
^bb3(%0: i32):  // 2 preds: ^bb1, ^bb2
  return %0 : i32
}
",
        "func.func @uniform_arg(%arg0: i1, %arg1: i32, %arg2: i1) -> i32 {
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  cf.assert %arg2, \"a\"
  cf.br ^bb3
^bb2:  // pred: ^bb0
  cf.assert %arg2, \"b\"
  cf.br ^bb3
^bb3:  // 2 preds: ^bb1, ^bb2
  return %arg1 : i32
}
",
    );
}

#[test]
fn unreachable_1() {
    check(
        "func.func @unreachable_1(%arg0: i1, %arg1: i1) {
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  ub.unreachable
^bb2:  // pred: ^bb0
  cf.assert %arg1, \"x\"
  return
}
",
        "func.func @unreachable_1(%arg0: i1, %arg1: i1) {
  cf.assert %arg1, \"x\"
  return
}
",
    );
}

#[test]
fn switch_cases() {
    check(
        "func.func @switch_cases(%arg0: i32, %arg1: f32, %arg2: f32, %arg3: f32, %arg4: i1) -> f32 {
  cf.switch %arg0 : i32, [
    default: ^bb1(%arg1 : f32),
    42: ^bb1(%arg1 : f32),
    43: ^bb2(%arg2 : f32),
    44: ^bb3(%arg3 : f32)
  ]
^bb1(%0: f32):  // 2 preds: ^bb0, ^bb0
  cf.assert %arg4, \"1\"
  return %0 : f32
^bb2(%1: f32):  // pred: ^bb0
  cf.assert %arg4, \"2\"
  return %1 : f32
^bb3(%2: f32):  // pred: ^bb0
  cf.assert %arg4, \"3\"
  return %2 : f32
}
",
        "func.func @switch_cases(%arg0: i32, %arg1: f32, %arg2: f32, %arg3: f32, %arg4: i1) -> f32 {
  cf.switch %arg0 : i32, [
    default: ^bb1,
    43: ^bb2(%arg2 : f32),
    44: ^bb3(%arg3 : f32)
  ]
^bb1:  // pred: ^bb0
  cf.assert %arg4, \"1\"
  return %arg1 : f32
^bb2(%0: f32):  // pred: ^bb0
  cf.assert %arg4, \"2\"
  return %0 : f32
^bb3(%1: f32):  // pred: ^bb0
  cf.assert %arg4, \"3\"
  return %1 : f32
}
",
    );
}

#[test]
fn switch_const() {
    check(
        "func.func @switch_const(%arg0: f32, %arg1: f32, %arg2: f32, %arg3: i1, %arg4: i1) -> f32 {
  %c1_i32 = arith.constant 1 : i32
  cf.cond_br %arg4, ^bb1, ^bb2(%arg0 : f32)
^bb1:  // pred: ^bb0
  cf.assert %arg3, \"0\"
  cf.switch %c1_i32 : i32, [
    default: ^bb2(%arg0 : f32),
    4294967295: ^bb3(%arg1 : f32),
    1: ^bb4(%arg2 : f32)
  ]
^bb2(%0: f32):  // 2 preds: ^bb0, ^bb1
  cf.assert %arg3, \"2\"
  return %0 : f32
^bb3(%1: f32):  // pred: ^bb1
  cf.assert %arg3, \"3\"
  return %1 : f32
^bb4(%2: f32):  // pred: ^bb1
  cf.assert %arg3, \"4\"
  return %2 : f32
}
",
        "func.func @switch_const(%arg0: f32, %arg1: f32, %arg2: f32, %arg3: i1, %arg4: i1) -> f32 {
  cf.cond_br %arg4, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  cf.assert %arg3, \"0\"
  cf.assert %arg3, \"4\"
  return %arg2 : f32
^bb2:  // pred: ^bb0
  cf.assert %arg3, \"2\"
  return %arg0 : f32
}
",
    );
}

#[test]
fn switch_only_default() {
    check(
        "func.func @switch_only_default(%arg0: i32, %arg1: f32, %arg2: i1) -> f32 {
  cf.assert %arg2, \"0\"
  cf.switch %arg0 : i32, [
    default: ^bb1(%arg1 : f32)]
^bb1(%0: f32):  // pred: ^bb0
  cf.assert %arg2, \"1\"
  return %0 : f32
}
",
        "func.func @switch_only_default(%arg0: i32, %arg1: f32, %arg2: i1) -> f32 {
  cf.assert %arg2, \"0\"
  cf.assert %arg2, \"1\"
  return %arg1 : f32
}
",
    );
}

#[test]
fn switch_passthrough() {
    check(
        "func.func @switch_passthrough(%arg0: i32, %arg1: f32, %arg2: f32, %arg3: f32, %arg4: i1) -> f32 {
  cf.switch %arg0 : i32, [
    default: ^bb1(%arg1 : f32),
    43: ^bb2(%arg2 : f32),
    44: ^bb3(%arg3 : f32)
  ]
^bb1(%0: f32):  // pred: ^bb0
  cf.br ^bb4(%0 : f32)
^bb2(%1: f32):  // pred: ^bb0
  cf.br ^bb5(%1 : f32)
^bb3(%2: f32):  // pred: ^bb0
  cf.assert %arg4, \"3\"
  return %2 : f32
^bb4(%3: f32):  // pred: ^bb1
  cf.assert %arg4, \"4\"
  return %3 : f32
^bb5(%4: f32):  // pred: ^bb2
  cf.assert %arg4, \"5\"
  return %4 : f32
}
",
        "func.func @switch_passthrough(%arg0: i32, %arg1: f32, %arg2: f32, %arg3: f32, %arg4: i1) -> f32 {
  cf.switch %arg0 : i32, [
    default: ^bb2(%arg1 : f32),
    43: ^bb3(%arg2 : f32),
    44: ^bb1(%arg3 : f32)
  ]
^bb1(%0: f32):  // pred: ^bb0
  cf.assert %arg4, \"3\"
  return %0 : f32
^bb2(%1: f32):  // pred: ^bb0
  cf.assert %arg4, \"4\"
  return %1 : f32
^bb3(%2: f32):  // pred: ^bb0
  cf.assert %arg4, \"5\"
  return %2 : f32
}
",
    );
}

#[test]
fn switch_from_switch() {
    check(
        "func.func @switch_from_switch(%arg0: i32, %arg1: f32, %arg2: f32, %arg3: f32, %arg4: i1) -> f32 {
  cf.switch %arg0 : i32, [
    default: ^bb3(%arg1 : f32),
    42: ^bb1,
    7: ^bb2
  ]
^bb1:  // pred: ^bb0
  cf.assert %arg4, \"1\"
  cf.switch %arg0 : i32, [
    default: ^bb3(%arg1 : f32),
    42: ^bb4(%arg2 : f32),
    43: ^bb5(%arg3 : f32)
  ]
^bb2:  // pred: ^bb0
  cf.assert %arg4, \"2\"
  cf.switch %arg0 : i32, [
    default: ^bb4(%arg1 : f32),
    43: ^bb5(%arg3 : f32)
  ]
^bb3(%0: f32):  // 2 preds: ^bb0, ^bb1
  cf.assert %arg4, \"3\"
  return %0 : f32
^bb4(%1: f32):  // 2 preds: ^bb1, ^bb2
  cf.assert %arg4, \"4\"
  return %1 : f32
^bb5(%2: f32):  // 2 preds: ^bb1, ^bb2
  cf.assert %arg4, \"5\"
  return %2 : f32
}
",
        "func.func @switch_from_switch(%arg0: i32, %arg1: f32, %arg2: f32, %arg3: f32, %arg4: i1) -> f32 {
  cf.switch %arg0 : i32, [
    default: ^bb3,
    42: ^bb1,
    7: ^bb2
  ]
^bb1:  // pred: ^bb0
  cf.assert %arg4, \"1\"
  cf.br ^bb4(%arg2 : f32)
^bb2:  // pred: ^bb0
  cf.assert %arg4, \"2\"
  cf.br ^bb4(%arg1 : f32)
^bb3:  // pred: ^bb0
  cf.assert %arg4, \"3\"
  return %arg1 : f32
^bb4(%0: f32):  // 2 preds: ^bb1, ^bb2
  cf.assert %arg4, \"4\"
  return %0 : f32
}
",
    );
}

#[test]
fn switch_from_default_switch() {
    check(
        "func.func @switch_from_default_switch(%arg0: i32, %arg1: f32, %arg2: f32, %arg3: f32, %arg4: i1) -> f32 {
  cf.switch %arg0 : i32, [
    default: ^bb1,
    42: ^bb2(%arg1 : f32)
  ]
^bb1:  // pred: ^bb0
  cf.assert %arg4, \"1\"
  cf.switch %arg0 : i32, [
    default: ^bb2(%arg1 : f32),
    42: ^bb3(%arg2 : f32),
    43: ^bb4(%arg3 : f32)
  ]
^bb2(%0: f32):  // 2 preds: ^bb0, ^bb1
  cf.assert %arg4, \"2\"
  return %0 : f32
^bb3(%1: f32):  // pred: ^bb1
  cf.assert %arg4, \"3\"
  return %1 : f32
^bb4(%2: f32):  // pred: ^bb1
  cf.assert %arg4, \"4\"
  return %2 : f32
}
",
        "func.func @switch_from_default_switch(%arg0: i32, %arg1: f32, %arg2: f32, %arg3: f32, %arg4: i1) -> f32 {
  cf.switch %arg0 : i32, [
    default: ^bb1,
    42: ^bb2
  ]
^bb1:  // pred: ^bb0
  cf.assert %arg4, \"1\"
  cf.switch %arg0 : i32, [
    default: ^bb2,
    43: ^bb3(%arg3 : f32)
  ]
^bb2:  // 2 preds: ^bb0, ^bb1
  cf.assert %arg4, \"2\"
  return %arg1 : f32
^bb3(%0: f32):  // pred: ^bb1
  cf.assert %arg4, \"4\"
  return %0 : f32
}
",
    );
}

#[test]
fn switch_uniform() {
    check(
        "func.func @switch_uniform(%arg0: i32, %arg1: f32, %arg2: i1) -> f32 {
  cf.switch %arg0 : i32, [
    default: ^bb2(%arg1 : f32),
    1: ^bb1,
    2: ^bb2(%arg1 : f32)
  ]
^bb1:  // pred: ^bb0
  cf.assert %arg2, \"2\"
  cf.br ^bb2(%arg1 : f32)
^bb2(%0: f32):  // 3 preds: ^bb0, ^bb0, ^bb1
  cf.assert %arg2, \"1\"
  return %0 : f32
}
",
        "func.func @switch_uniform(%arg0: i32, %arg1: f32, %arg2: i1) -> f32 {
  cf.switch %arg0 : i32, [
    default: ^bb2,
    1: ^bb1
  ]
^bb1:  // pred: ^bb0
  cf.assert %arg2, \"2\"
  cf.br ^bb2
^bb2:  // 2 preds: ^bb0, ^bb1
  cf.assert %arg2, \"1\"
  return %arg1 : f32
}
",
    );
}

#[test]
fn simple_loop() {
    check(
        "func.func @loop(%arg0: i32, %arg1: i1) -> i32 {
  %c0_i32 = arith.constant 0 : i32
  %c1_i32 = arith.constant 1 : i32
  cf.br ^bb1(%c0_i32, %c0_i32 : i32, i32)
^bb1(%0: i32, %1: i32):  // 2 preds: ^bb0, ^bb2
  %2 = arith.cmpi slt, %0, %arg0 : i32
  cf.cond_br %2, ^bb2, ^bb3
^bb2:  // pred: ^bb1
  %3 = arith.addi %1, %0 : i32
  %4 = arith.addi %0, %c1_i32 : i32
  cf.br ^bb1(%4, %3 : i32, i32)
^bb3:  // pred: ^bb1
  return %1 : i32
}
",
        "func.func @loop(%arg0: i32, %arg1: i1) -> i32 {
  %c0_i32 = arith.constant 0 : i32
  %c1_i32 = arith.constant 1 : i32
  cf.br ^bb1(%c0_i32, %c0_i32 : i32, i32)
^bb1(%0: i32, %1: i32):  // 2 preds: ^bb0, ^bb2
  %2 = arith.cmpi slt, %0, %arg0 : i32
  cf.cond_br %2, ^bb2, ^bb3
^bb2:  // pred: ^bb1
  %3 = arith.addi %1, %0 : i32
  %4 = arith.addi %0, %c1_i32 : i32
  cf.br ^bb1(%4, %3 : i32, i32)
^bb3:  // pred: ^bb1
  return %1 : i32
}
",
    );
}
