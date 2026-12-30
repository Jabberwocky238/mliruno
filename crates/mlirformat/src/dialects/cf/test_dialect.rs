//! cf 方言级往返测试：custom / generic 两种写法互相读写都要逐字节等于 mlir-opt 的输出
//! （用例由本地 mlir-opt 生成，同 tests/fixtures 的规则）。
use mlircontext::{Context, StaticSingleAssignment};

use crate::dialects::{arith, builtin, cf, func, scf};
use crate::{Dialect, Dialects};

fn dialects() -> Dialects {
    let mut b = builtin::BuiltinDialect::default();
    b.register_op::<builtin::ModuleOp>();
    let mut f = func::FuncDialect::default();
    f.register_op::<func::FuncOp>();
    f.register_op::<func::Return>();
    let mut a = arith::ArithDialect::default();
    a.register_op::<arith::AddF>();
    a.register_op::<arith::AddI>();
    a.register_op::<arith::CmpI>();
    a.register_op::<arith::Constant>();
    a.register_op::<arith::ExtSI>();
    a.register_op::<arith::MulI>();
    a.register_op::<arith::TruncI>();
    let mut c = cf::CfDialect::default();
    c.register_op::<cf::Assert>();
    c.register_op::<cf::Br>();
    c.register_op::<cf::CondBr>();
    c.register_op::<cf::Switch>();
    let mut s = scf::ScfDialect::default();
    s.register_op::<scf::ConditionOp>();
    s.register_op::<scf::ExecuteRegion>();
    s.register_op::<scf::For>();
    s.register_op::<scf::ForallOp>();
    s.register_op::<scf::If>();
    s.register_op::<scf::InParallelOp>();
    s.register_op::<scf::IndexSwitch>();
    s.register_op::<scf::ParallelOp>();
    s.register_op::<scf::ReduceOp>();
    s.register_op::<scf::ReduceReturnOp>();
    s.register_op::<scf::While>();
    s.register_op::<scf::YieldOp>();
    let mut d = Dialects::new();
    d.add(b);
    d.add(f);
    d.add(a);
    d.add(c);
    d.add(s);
    d
}

/// generic、custom 各自读入后按两种写法打印，都要与 mlir-opt 一致
fn round_trip(generic: &str, custom: &str) {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare(&mut ctx);
    for (what, src) in [("generic", generic), ("custom", custom)] {
        let mut cfg = d.parse((&crate::test_exec(), &ctx), src).unwrap_or_else(|e| panic!("parse {what}: {e}"));
        let ssa = StaticSingleAssignment::new(&mut cfg);
        assert_eq!(d.print((&crate::test_exec(), &ctx), &ssa, true), generic, "{what} -> generic");
        assert_eq!(d.print((&crate::test_exec(), &ctx), &ssa, false), custom, "{what} -> custom");
    }
}

/// assert、cond_br（weights）、带参数的 br、多分支 switch（负值按位宽零扩展打印）
#[test]
fn all_ops() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, i32, f32, i64) -> i32, sym_name = "cf_all"}> ({
  ^bb0(%arg0: i1, %arg1: i32, %arg2: f32, %arg3: i64):
    "cf.assert"(%arg0) <{msg = "must hold \22quoted\22"}> : (i1) -> ()
    "cf.cond_br"(%arg0, %arg1, %arg2)[^bb1, ^bb2] <{branch_weights = array<i32: 3, 5>, operandSegmentSizes = array<i32: 1, 2, 0>}> : (i1, i32, f32) -> ()
  ^bb1(%0: i32, %1: f32):  // pred: ^bb0
    "cf.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "cf.switch"(%arg1, %arg1, %arg1)[^bb3, ^bb3, ^bb4] <{case_operand_segments = array<i32: 1, 0>, case_values = dense<[42, -7]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 1, 1>}> : (i32, i32, i32) -> ()
  ^bb3(%2: i32):  // 2 preds: ^bb2, ^bb2
    "cf.switch"(%arg3)[^bb4] <{case_operand_segments = array<i32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i64) -> ()
  ^bb4:  // 2 preds: ^bb2, ^bb3
    "func.return"(%arg1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @cf_all(%arg0: i1, %arg1: i32, %arg2: f32, %arg3: i64) -> i32 {
    cf.assert %arg0, "must hold \22quoted\22"
    cf.cond_br %arg0 weights([3, 5]), ^bb1(%arg1, %arg2 : i32, f32), ^bb2
  ^bb1(%0: i32, %1: f32):  // pred: ^bb0
    cf.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    cf.switch %arg1 : i32, [
      default: ^bb3(%arg1 : i32),
      42: ^bb3(%arg1 : i32),
      4294967289: ^bb4
    ]
  ^bb3(%2: i32):  // 2 preds: ^bb2, ^bb2
    cf.switch %arg3 : i64, [
      default: ^bb4]
  ^bb4:  // 2 preds: ^bb2, ^bb3
    return %arg1 : i32
  }
}
"#,
    );
}

/// i1 / i8 / ui8 / si8 的分支值：存储与打印的写法
#[test]
fn switch_case_widths() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, i8, ui8, si8) -> (), sym_name = "s"}> ({
  ^bb0(%arg0: i1, %arg1: i8, %arg2: ui8, %arg3: si8):
    "cf.switch"(%arg0)[^bb1, ^bb1, ^bb1] <{case_operand_segments = array<i32: 0, 0>, case_values = dense<[true, false]> : vector<2xi1>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // 3 preds: ^bb0, ^bb0, ^bb0
    "cf.switch"(%arg1)[^bb2, ^bb2, ^bb2, ^bb2] <{case_operand_segments = array<i32: 0, 0, 0>, case_values = dense<[-56, -1, 5]> : vector<3xi8>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i8) -> ()
  ^bb2:  // 4 preds: ^bb1, ^bb1, ^bb1, ^bb1
    "cf.switch"(%arg1)[^bb3, ^bb3, ^bb3] <{case_operand_segments = array<i32: 0, 0>, case_values = dense<-3> : vector<2xi8>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i8) -> ()
  ^bb3:  // 3 preds: ^bb2, ^bb2, ^bb2
    "cf.switch"(%arg2)[^bb4, ^bb4, ^bb4] <{case_operand_segments = array<i32: 0, 0>, case_values = dense<[200, 255]> : vector<2xui8>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (ui8) -> ()
  ^bb4:  // 3 preds: ^bb3, ^bb3, ^bb3
    "cf.switch"(%arg3)[^bb5, ^bb5, ^bb5] <{case_operand_segments = array<i32: 0, 0>, case_values = dense<[100, -1]> : vector<2xsi8>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (si8) -> ()
  ^bb5:  // 3 preds: ^bb4, ^bb4, ^bb4
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @s(%arg0: i1, %arg1: i8, %arg2: ui8, %arg3: si8) {
    cf.switch %arg0 : i1, [
      default: ^bb1,
      1: ^bb1,
      0: ^bb1
    ]
  ^bb1:  // 3 preds: ^bb0, ^bb0, ^bb0
    cf.switch %arg1 : i8, [
      default: ^bb2,
      200: ^bb2,
      255: ^bb2,
      5: ^bb2
    ]
  ^bb2:  // 4 preds: ^bb1, ^bb1, ^bb1, ^bb1
    cf.switch %arg1 : i8, [
      default: ^bb3,
      253: ^bb3,
      253: ^bb3
    ]
  ^bb3:  // 3 preds: ^bb2, ^bb2, ^bb2
    cf.switch %arg2 : ui8, [
      default: ^bb4,
      200: ^bb4,
      255: ^bb4
    ]
  ^bb4:  // 3 preds: ^bb3, ^bb3, ^bb3
    cf.switch %arg3 : si8, [
      default: ^bb5,
      100: ^bb5,
      255: ^bb5
    ]
  ^bb5:  // 3 preds: ^bb4, ^bb4, ^bb4
    return
  }
}
"#,
    );
}

/// 两侧都带参数的 cond_br、br 与 assert 上的自由属性、空消息
#[test]
fn successor_operands_and_attrs() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, i32, i64) -> i32, sym_name = "cf2"}> ({
  ^bb0(%arg0: i1, %arg1: i32, %arg2: i64):
    "cf.cond_br"(%arg0, %arg1, %arg1, %arg2)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 1, 2>}> : (i1, i32, i32, i64) -> ()
  ^bb1(%0: i32):  // pred: ^bb0
    "cf.br"(%0, %0)[^bb3] {foo} : (i32, i32) -> ()
  ^bb2(%1: i32, %2: i64):  // pred: ^bb0
    "cf.cond_br"(%arg0, %1, %1, %arg1, %arg1)[^bb3, ^bb3] <{operandSegmentSizes = array<i32: 1, 2, 2>}> {weights = 1 : i64} : (i1, i32, i32, i32, i32) -> ()
  ^bb3(%3: i32, %4: i32):  // 3 preds: ^bb1, ^bb2, ^bb2
    "cf.assert"(%arg0) <{msg = ""}> {extra = 2 : i32} : (i1) -> ()
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @cf2(%arg0: i1, %arg1: i32, %arg2: i64) -> i32 {
    cf.cond_br %arg0, ^bb1(%arg1 : i32), ^bb2(%arg1, %arg2 : i32, i64)
  ^bb1(%0: i32):  // pred: ^bb0
    cf.br ^bb3(%0, %0 : i32, i32) {foo}
  ^bb2(%1: i32, %2: i64):  // pred: ^bb0
    cf.cond_br %arg0, ^bb3(%1, %1 : i32, i32), ^bb3(%arg1, %arg1 : i32, i32) {weights = 1 : i64}
  ^bb3(%3: i32, %4: i32):  // 3 preds: ^bb1, ^bb2, ^bb2
    cf.assert %arg0, "" {extra = 2 : i32}
    return %3 : i32
  }
}
"#,
    );
}

/// 字段读取与 `from_op` 在两个任意个的分组上：自带的分组并成一组后按分段属性重新分，读到的不变；没有分段属性、
/// 剩下的 3 个值又不能平分给两组时读不到，不会读到别的字段的值
#[test]
fn field_readers_follow_the_segments() {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare(&mut ctx);
    let src = "module {\n  func.func @f(%arg0: i1, %arg1: i32, %arg2: i64) {\n    cf.cond_br %arg0, ^bb1(%arg1, %arg2 : i32, i64), ^bb2(%arg2 : i64)\n  ^bb1(%0: i32, %1: i64):\n    return\n  ^bb2(%2: i64):\n    return\n  }\n}\n";
    let mut cfg = d.parse((&crate::test_exec(), &ctx), src).unwrap_or_else(|e| panic!("parse: {e}"));
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let module = ssa.block(ssa.cfg().top()).ops().next().expect("module");
    let br = ssa.op(module).preorder().find(|&o| ssa.op(o).name() == "cf.cond_br").expect("cf.cond_br");
    let v = ssa.op(br).operands().to_vec();
    let read = |ssa: &StaticSingleAssignment<'_>| (cf::CondBr::condition_of(ssa, br), cf::CondBr::true_dest_operands_of(ssa, br).map(<[_]>::to_vec), cf::CondBr::false_dest_operands_of(ssa, br).map(<[_]>::to_vec));
    let expected = (Some(v[0]), Some(v[1..3].to_vec()), Some(v[3..].to_vec()));
    assert_eq!(read(&ssa), expected);
    ssa.op_mut(br).edit(|o, _| o.set_group_sizes(mlircontext::Part::Operands, [4]));
    assert_eq!(read(&ssa), expected);
    let whole: cf::CondBr = ssa.op(br).get().expect("cf.cond_br");
    assert_eq!((Some(whole.condition), Some(whole.true_dest_operands), Some(whole.false_dest_operands)), expected);
    ssa.op_mut(br).edit(|o, _| o.props_mut().fill(None));
    assert_eq!(read(&ssa), (None, None, None));
    assert!(ssa.op(br).get::<cf::CondBr>().is_none());
}
