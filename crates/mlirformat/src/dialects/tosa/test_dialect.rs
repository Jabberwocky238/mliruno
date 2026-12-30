//! tosa 方言级往返测试：custom / generic 两种写法互相读写都要逐字节等于 mlir-opt 的输出
//! （用例由本地 mlir-opt 生成）。覆盖 fixtures 里少见的写法：custom 形式里写完整的枚举属性
//! （打印成裸关键字）、省略 `nan_mode`（通用格式里补上 `PROPAGATE`）、带可丢弃属性与初值的
//! `tosa.variable`、带初始化列表与属性的 `cond_if` / `while_loop`、custom 输出里的 `tosa.const`。
use mlircontext::{Context, StaticSingleAssignment};

use crate::dialects::{builtin, func, tosa};
use crate::{Dialect, Dialects};

fn dialects() -> Dialects {
    let mut b = builtin::BuiltinDialect::default();
    b.register_op::<builtin::ModuleOp>();
    let mut f = func::FuncDialect::default();
    f.register_op::<func::FuncOp>();
    f.register_op::<func::Return>();
    let mut t = tosa::TosaDialect::default();
    t.register_op::<tosa::ClampOp>();
    t.register_op::<tosa::ConstOp>();
    t.register_op::<tosa::IfOp>();
    t.register_op::<tosa::MaximumOp>();
    t.register_op::<tosa::RescaleOp>();
    t.register_op::<tosa::VariableOp>();
    t.register_op::<tosa::VariableReadOp>();
    t.register_op::<tosa::VariableWriteOp>();
    t.register_op::<tosa::WhileOp>();
    t.register_op::<tosa::YieldOp>();
    let mut d = Dialects::new();
    d.add(b);
    d.add(f);
    d.add(t);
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

#[test]
fn enum_and_region_forms() {
    round_trip(
        r#""builtin.module"() ({
  "tosa.variable"() <{sym_name = "v", type = i32, var_shape = dense<[2, -1, 8]> : tensor<3xindex>}> {foo = 1 : i32} : () -> ()
  "tosa.variable"() <{initial_value = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : tensor<4xf32>, sym_name = "w", type = f32, var_shape = dense<4> : tensor<1xindex>}> : () -> ()
  "func.func"() <{function_type = (tensor<14xi32>, tensor<14xi32>, tensor<14xi8>, tensor<1xi32>, tensor<1xi8>, tensor<i1>, tensor<4xf32>) -> tensor<4xf32>, sym_name = "f"}> ({
  ^bb0(%arg0: tensor<14xi32>, %arg1: tensor<14xi32>, %arg2: tensor<14xi8>, %arg3: tensor<1xi32>, %arg4: tensor<1xi8>, %arg5: tensor<i1>, %arg6: tensor<4xf32>):
    %0 = "tosa.rescale"(%arg0, %arg1, %arg2, %arg3, %arg4) <{input_unsigned = false, output_unsigned = false, per_channel = true, rounding_mode = #tosa.rounding_mode<SINGLE_ROUND>, scale32 = true}> : (tensor<14xi32>, tensor<14xi32>, tensor<14xi8>, tensor<1xi32>, tensor<1xi8>) -> tensor<14xi8>
    %1 = "tosa.clamp"(%arg6) <{max_val = 1.000000e+00 : f32, min_val = 0.000000e+00 : f32, nan_mode = #tosa.nan_mode<IGNORE>}> : (tensor<4xf32>) -> tensor<4xf32>
    %2 = "tosa.maximum"(%arg6, %1) <{nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<4xf32>, tensor<4xf32>) -> tensor<4xf32>
    %3 = "tosa.const"() <{values = dense<1.000000e+00> : tensor<4xf32>}> : () -> tensor<4xf32>
    %4 = "tosa.cond_if"(%arg5, %arg6) ({
    ^bb0(%arg10: tensor<4xf32>):
      "tosa.yield"(%arg10) : (tensor<4xf32>) -> ()
    }, {
    ^bb0(%arg9: tensor<4xf32>):
      "tosa.yield"(%arg9) : (tensor<4xf32>) -> ()
    }) {bar} : (tensor<i1>, tensor<4xf32>) -> tensor<4xf32>
    %5 = "tosa.while_loop"(%2) ({
    ^bb0(%arg8: tensor<4xf32>):
      "tosa.yield"(%arg5) : (tensor<i1>) -> ()
    }, {
    ^bb0(%arg7: tensor<4xf32>):
      "tosa.yield"(%arg7) : (tensor<4xf32>) -> ()
    }) {baz = 2 : i64} : (tensor<4xf32>) -> tensor<4xf32>
    %6 = "tosa.variable_read"() <{name = "v"}> : () -> tensor<2x?x8xi32>
    "tosa.variable_write"(%5) <{name = "w"}> : (tensor<4xf32>) -> ()
    "func.return"(%3) : (tensor<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  tosa.variable @v {foo = 1 : i32} : tensor<2x?x8xi32>
  tosa.variable @w = dense<[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00]> : tensor<4xf32>
  func.func @f(%arg0: tensor<14xi32>, %arg1: tensor<14xi32>, %arg2: tensor<14xi8>, %arg3: tensor<1xi32>, %arg4: tensor<1xi8>, %arg5: tensor<i1>, %arg6: tensor<4xf32>) -> tensor<4xf32> {
    %0 = tosa.rescale %arg0, %arg1, %arg2, %arg3, %arg4 {input_unsigned = false, output_unsigned = false, per_channel = true, rounding_mode = SINGLE_ROUND, scale32 = true} : (tensor<14xi32>, tensor<14xi32>, tensor<14xi8>, tensor<1xi32>, tensor<1xi8>) -> tensor<14xi8>
    %1 = tosa.clamp %arg6 {max_val = 1.000000e+00 : f32, min_val = 0.000000e+00 : f32, nan_mode = IGNORE} : (tensor<4xf32>) -> tensor<4xf32>
    %2 = tosa.maximum %arg6, %1 : (tensor<4xf32>, tensor<4xf32>) -> tensor<4xf32>
    %3 = "tosa.const"() <{values = dense<1.000000e+00> : tensor<4xf32>}> : () -> tensor<4xf32>
    %4 = tosa.cond_if %arg5 (%arg7 = %arg6) : tensor<i1> (tensor<4xf32>) -> tensor<4xf32> {
    ^bb0(%arg7: tensor<4xf32>):
      tosa.yield %arg7 : tensor<4xf32>
    } else {
    ^bb0(%arg7: tensor<4xf32>):
      tosa.yield %arg7 : tensor<4xf32>
    } {bar}
    %5 = tosa.while_loop (%arg7 = %2) : (tensor<4xf32>) -> tensor<4xf32> {
      tosa.yield %arg5 : tensor<i1>
    } do {
    ^bb0(%arg7: tensor<4xf32>):
      tosa.yield %arg7 : tensor<4xf32>
    } attributes {baz = 2 : i64}
    %6 = tosa.variable_read @v : tensor<2x?x8xi32>
    tosa.variable_write @w, %5 : tensor<4xf32>
    return %3 : tensor<4xf32>
  }
}
"#,
    );
}

/// custom 形式里枚举属性可以写完整形式，打印成裸关键字；`nan_mode` 省略时取 `PROPAGATE`
#[test]
fn enum_full_form() {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare(&mut ctx);
    let src = r#"func.func @f(%arg0: tensor<4xf32>) -> tensor<4xf32> {
  %0 = tosa.clamp %arg0 {max_val = 1.000000e+00 : f32, min_val = 0.000000e+00 : f32, nan_mode = #tosa.nan_mode<PROPAGATE>} : (tensor<4xf32>) -> tensor<4xf32>
  return %0 : tensor<4xf32>
}"#;
    let mut cfg = d.parse((&crate::test_exec(), &ctx), src).unwrap();
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let out = d.print((&crate::test_exec(), &ctx), &ssa, false);
    assert!(out.contains("tosa.clamp %arg0 {max_val = 1.000000e+00 : f32, min_val = 0.000000e+00 : f32} :"), "{out}");
}

/// 只有本 op 的枚举属性能写裸关键字（`rescale` 的 `nan_mode` 不行）
#[test]
fn bare_only_for_own_enum() {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare(&mut ctx);
    let src = r#"func.func @f(%arg0: tensor<4xf32>) -> tensor<4xf32> {
  %0 = tosa.maximum %arg0, %arg0 {rounding_mode = SINGLE_ROUND} : (tensor<4xf32>, tensor<4xf32>) -> tensor<4xf32>
  return %0 : tensor<4xf32>
}"#;
    assert!(d.parse((&crate::test_exec(), &ctx), src).is_err());
}
