//! scf 方言级往返测试：custom / generic 两种写法互相读写都要逐字节等于 mlir-opt 的输出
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

/// for：无迭代参数（省略 yield）、unsigned、i32 归纳变量、多个迭代参数、自由属性
#[test]
fn for_loops() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, i32, i32, f32) -> (f32, i32), sym_name = "for_cases"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: i32, %arg4: i32, %arg5: f32):
    "scf.for"(%arg0, %arg1, %arg2) ({
    ^bb0(%arg11: index):
      %3 = "arith.addi"(%arg11, %arg11) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "scf.yield"() : () -> ()
    }) {some.attr = 1 : i64} : (index, index, index) -> ()
    %0:2 = "scf.for"(%arg3, %arg4, %arg3, %arg5, %arg3) <{unsignedCmp}> ({
    ^bb0(%arg8: i32, %arg9: f32, %arg10: i32):
      %2 = "arith.addf"(%arg9, %arg9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "scf.yield"(%2, %arg8) : (f32, i32) -> ()
    }) : (i32, i32, i32, f32, i32) -> (f32, i32)
    %1 = "scf.for"(%arg0, %arg1, %arg2, %arg5) ({
    ^bb0(%arg6: index, %arg7: f32):
      "scf.yield"(%arg7) : (f32) -> ()
    }) : (index, index, index, f32) -> f32
    "func.return"(%1, %0#1) : (f32, i32) -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @for_cases(%arg0: index, %arg1: index, %arg2: index, %arg3: i32, %arg4: i32, %arg5: f32) -> (f32, i32) {
    scf.for %arg6 = %arg0 to %arg1 step %arg2 {
      %2 = arith.addi %arg6, %arg6 : index
    } {some.attr = 1 : i64}
    %0:2 = scf.for unsigned %arg6 = %arg3 to %arg4 step %arg3 iter_args(%arg7 = %arg5, %arg8 = %arg3) -> (f32, i32)  : i32 {
      %2 = arith.addf %arg7, %arg7 : f32
      scf.yield %2, %arg6 : f32, i32
    }
    %1 = scf.for %arg6 = %arg0 to %arg1 step %arg2 iter_args(%arg7 = %arg5) -> (f32) {
      scf.yield %arg7 : f32
    }
    return %1, %0#1 : f32, i32
  }
}
"#,
    );
}

/// if：无结果、空 then、带结果的 else、多结果、自由属性
#[test]
fn if_else() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, i32) -> i32, sym_name = "if_cases"}> ({
  ^bb0(%arg0: i1, %arg1: i32):
    "scf.if"(%arg0) ({
      %4 = "arith.addi"(%arg1, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "scf.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "scf.if"(%arg0) ({
      "scf.yield"() : () -> ()
    }, {
      %3 = "arith.addi"(%arg1, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "scf.yield"() : () -> ()
    }) : (i1) -> ()
    %0 = "scf.if"(%arg0) ({
      "scf.yield"(%arg1) : (i32) -> ()
    }, {
      %2 = "arith.muli"(%arg1, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "scf.yield"(%2) : (i32) -> ()
    }) {tag} : (i1) -> i32
    %1:2 = "scf.if"(%arg0) ({
      "scf.yield"(%arg1, %arg1) : (i32, i32) -> ()
    }, {
      "scf.yield"(%0, %0) : (i32, i32) -> ()
    }) : (i1) -> (i32, i32)
    "func.return"(%1#1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @if_cases(%arg0: i1, %arg1: i32) -> i32 {
    scf.if %arg0 {
      %2 = arith.addi %arg1, %arg1 : i32
    }
    scf.if %arg0 {
    } else {
      %2 = arith.addi %arg1, %arg1 : i32
    }
    %0 = scf.if %arg0 -> (i32) {
      scf.yield %arg1 : i32
    } else {
      %2 = arith.muli %arg1, %arg1 : i32
      scf.yield %2 : i32
    } {tag}
    %1:2 = scf.if %arg0 -> (i32, i32) {
      scf.yield %arg1, %arg1 : i32, i32
    } else {
      scf.yield %0, %0 : i32, i32
    }
    return %1#1 : i32
  }
}
"#,
    );
}

/// while：前后两段类型不同、无参数、attributes
#[test]
fn while_loops() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, f32) -> (i64, f32), sym_name = "while_cases"}> ({
  ^bb0(%arg0: i32, %arg1: f32):
    %0:2 = "scf.while"(%arg0, %arg1) ({
    ^bb0(%arg4: i32, %arg5: f32):
      %3 = "arith.cmpi"(%arg4, %arg4) <{predicate = 2 : i64}> : (i32, i32) -> i1
      %4 = "arith.extsi"(%arg4) : (i32) -> i64
      "scf.condition"(%3, %4, %arg5) : (i1, i64, f32) -> ()
    }, {
    ^bb0(%arg2: i64, %arg3: f32):
      %2 = "arith.trunci"(%arg2) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i32
      "scf.yield"(%2, %arg3) : (i32, f32) -> ()
    }) {foo = "bar"} : (i32, f32) -> (i64, f32)
    "scf.while"() ({
      %1 = "arith.constant"() <{value = true}> : () -> i1
      "scf.condition"(%1) : (i1) -> ()
    }, {
      "scf.yield"() : () -> ()
    }) : () -> ()
    "func.return"(%0#0, %0#1) : (i64, f32) -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @while_cases(%arg0: i32, %arg1: f32) -> (i64, f32) {
    %0:2 = scf.while (%arg2 = %arg0, %arg3 = %arg1) : (i32, f32) -> (i64, f32) {
      %1 = arith.cmpi slt, %arg2, %arg2 : i32
      %2 = arith.extsi %arg2 : i32 to i64
      scf.condition(%1) %2, %arg3 : i64, f32
    } do {
    ^bb0(%arg2: i64, %arg3: f32):
      %1 = arith.trunci %arg2 : i64 to i32
      scf.yield %1, %arg3 : i32, f32
    } attributes {foo = "bar"}
    scf.while : () -> () {
      %true = arith.constant true
      scf.condition(%true)
    } do {
      scf.yield
    }
    return %0#0, %0#1 : i64, f32
  }
}
"#,
    );
}

/// execute_region：多块、no_inline、无结果；index_switch：多 case、只有 default
#[test]
fn execute_region_and_index_switch() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (index, i32) -> i32, sym_name = "exec_switch"}> ({
  ^bb0(%arg0: index, %arg1: i32):
    %0 = "scf.execute_region"() ({
      "cf.br"()[^bb1] : () -> ()
    ^bb1:  // pred: ^bb0
      "scf.yield"(%arg1) : (i32) -> ()
    }) : () -> i32
    %1 = "scf.execute_region"() <{no_inline}> ({
      "scf.yield"(%0) : (i32) -> ()
    }) : () -> i32
    "scf.execute_region"() ({
      "scf.yield"() : () -> ()
    }) : () -> ()
    %2 = "scf.index_switch"(%arg0) <{cases = array<i64: 2, 5>}> ({
      "scf.yield"(%arg1) : (i32) -> ()
    }, {
      "scf.yield"(%0) : (i32) -> ()
    }, {
      "scf.yield"(%1) : (i32) -> ()
    }) : (index) -> i32
    "scf.index_switch"(%arg0) <{cases = array<i64>}> ({
      "scf.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @exec_switch(%arg0: index, %arg1: i32) -> i32 {
    %0 = scf.execute_region -> i32 {
      cf.br ^bb1
    ^bb1:  // pred: ^bb0
      scf.yield %arg1 : i32
    }
    %1 = scf.execute_region -> i32 no_inline {
      scf.yield %0 : i32
    }
    scf.execute_region {
      scf.yield
    }
    %2 = scf.index_switch %arg0 -> i32 
    case 2 {
      scf.yield %0 : i32
    }
    case 5 {
      scf.yield %1 : i32
    }
    default {
      scf.yield %arg1 : i32
    }
    scf.index_switch %arg0 
    default {
    }
    return %2 : i32
  }
}
"#,
    );
}

/// parallel：多维、init + 多个 reduce region、自由属性
#[test]
fn parallel_reduce() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, f32, i32) -> (f32, i32), sym_name = "parallel_cases"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: f32, %arg4: i32):
    "scf.parallel"(%arg0, %arg0, %arg1, %arg1, %arg2, %arg2) <{operandSegmentSizes = array<i32: 2, 2, 2, 0>}> ({
    ^bb0(%arg10: index, %arg11: index):
      %3 = "arith.addi"(%arg10, %arg11) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "scf.reduce"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    %0:2 = "scf.parallel"(%arg0, %arg1, %arg2, %arg3, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 1, 2>}> ({
    ^bb0(%arg5: index):
      "scf.reduce"(%arg3, %arg4) ({
      ^bb0(%arg8: f32, %arg9: f32):
        %2 = "arith.addf"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "scf.reduce.return"(%2) : (f32) -> ()
      }, {
      ^bb0(%arg6: i32, %arg7: i32):
        %1 = "arith.addi"(%arg6, %arg7) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        "scf.reduce.return"(%1) : (i32) -> ()
      }) : (f32, i32) -> ()
    }) {mapping = "x"} : (index, index, index, f32, i32) -> (f32, i32)
    "func.return"(%0#0, %0#1) : (f32, i32) -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @parallel_cases(%arg0: index, %arg1: index, %arg2: index, %arg3: f32, %arg4: i32) -> (f32, i32) {
    scf.parallel (%arg5, %arg6) = (%arg0, %arg0) to (%arg1, %arg1) step (%arg2, %arg2) {
      %1 = arith.addi %arg5, %arg6 : index
      scf.reduce 
    }
    %0:2 = scf.parallel (%arg5) = (%arg0) to (%arg1) step (%arg2) init (%arg3, %arg4) -> (f32, i32) {
      scf.reduce(%arg3, %arg4 : f32, i32) {
      ^bb0(%arg6: f32, %arg7: f32):
        %1 = arith.addf %arg6, %arg7 : f32
        scf.reduce.return %1 : f32
      }, {
      ^bb0(%arg6: i32, %arg7: i32):
        %1 = arith.addi %arg6, %arg7 : i32
        scf.reduce.return %1 : i32
      }
    } {mapping = "x"}
    return %0#0, %0#1 : f32, i32
  }
}
"#,
    );
}

/// forall：in 形式、lb/ub/step 混合静态动态、mapping、in_parallel
#[test]
fn forall_forms() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "forall_cases"}> ({
  ^bb0(%arg0: index):
    "scf.forall"(%arg0) <{operandSegmentSizes = array<i32: 0, 1, 0, 0>, staticLowerBound = array<i64: 0, 0>, staticStep = array<i64: 1, 1>, staticUpperBound = array<i64: -9223372036854775808, 8>}> ({
    ^bb0(%arg4: index, %arg5: index):
      %0 = "arith.addi"(%arg4, %arg5) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index) -> ()
    "scf.forall"(%arg0) <{mapping = [#gpu.thread<x>], operandSegmentSizes = array<i32: 0, 1, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 2>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg3: index):
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index) -> ()
    "scf.forall"(%arg0, %arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>, staticLowerBound = array<i64: -9223372036854775808, 1>, staticStep = array<i64: -9223372036854775808, 3>, staticUpperBound = array<i64: 100, -9223372036854775808>}> ({
    ^bb0(%arg1: index, %arg2: index):
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @forall_cases(%arg0: index) {
    scf.forall (%arg1, %arg2) in (%arg0, 8) {
      %0 = arith.addi %arg1, %arg2 : index
    }
    scf.forall (%arg1) = (0) to (%arg0) step (2) {
    } {mapping = [#gpu.thread<x>]}
    scf.forall (%arg1, %arg2) = (%arg0, 1) to (100, %arg0) step (%arg0, 3) {
    }
    return
  }
}
"#,
    );
}

/// 空 reduce、单结果 while、for 里套 if / execute_region、空 iter_args
#[test]
fn nested_and_empty() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, i1, f32) -> f32, sym_name = "scf2"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: i1, %arg3: f32):
    "scf.parallel"(%arg0, %arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg12: index):
      "scf.reduce"() : () -> ()
    }) : (index, index, index) -> ()
    %0 = "scf.while"(%arg3) ({
    ^bb0(%arg11: f32):
      "scf.condition"(%arg2, %arg11) : (i1, f32) -> ()
    }, {
    ^bb0(%arg10: f32):
      "scf.yield"(%arg10) : (f32) -> ()
    }) : (f32) -> f32
    %1 = "scf.for"(%arg0, %arg1, %arg0, %0) ({
    ^bb0(%arg8: index, %arg9: f32):
      %3 = "scf.if"(%arg2) ({
        "scf.yield"(%arg9) : (f32) -> ()
      }, {
        %4 = "scf.execute_region"() ({
          "scf.yield"(%arg9) : (f32) -> ()
        }) : () -> f32
        "scf.yield"(%4) : (f32) -> ()
      }) : (i1) -> f32
      "scf.yield"(%3) : (f32) -> ()
    }) : (index, index, index, f32) -> f32
    %2:2 = "scf.for"(%arg0, %arg1, %arg0, %arg0, %arg2) ({
    ^bb0(%arg5: index, %arg6: index, %arg7: i1):
      "scf.yield"(%arg6, %arg7) : (index, i1) -> ()
    }) : (index, index, index, index, i1) -> (index, i1)
    "scf.for"(%arg0, %arg1, %arg0) ({
    ^bb0(%arg4: index):
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @scf2(%arg0: index, %arg1: index, %arg2: i1, %arg3: f32) -> f32 {
    scf.parallel (%arg4) = (%arg0) to (%arg1) step (%arg0) {
      scf.reduce 
    }
    %0 = scf.while (%arg4 = %arg3) : (f32) -> f32 {
      scf.condition(%arg2) %arg4 : f32
    } do {
    ^bb0(%arg4: f32):
      scf.yield %arg4 : f32
    }
    %1 = scf.for %arg4 = %arg0 to %arg1 step %arg0 iter_args(%arg5 = %0) -> (f32) {
      %3 = scf.if %arg2 -> (f32) {
        scf.yield %arg5 : f32
      } else {
        %4 = scf.execute_region -> f32 {
          scf.yield %arg5 : f32
        }
        scf.yield %4 : f32
      }
      scf.yield %3 : f32
    }
    %2:2 = scf.for %arg4 = %arg0 to %arg1 step %arg0 iter_args(%arg5 = %arg0, %arg6 = %arg2) -> (index, i1) {
      scf.yield %arg5, %arg6 : index, i1
    }
    scf.for %arg4 = %arg0 to %arg1 step %arg0 {
    }
    return %1 : f32
  }
}
"#,
    );
}

/// 嵌套 forall 的 mapping、index_switch 负 case
#[test]
fn nested_forall_and_negative_case() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "nested"}> ({
  ^bb0(%arg0: index):
    "scf.forall"(%arg0) <{mapping = [#gpu.block<x>], operandSegmentSizes = array<i32: 0, 1, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg1: index):
      "scf.forall"() <{mapping = [#gpu.thread<y>], operandSegmentSizes = array<i32: 0, 0, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: 4>}> ({
      ^bb0(%arg2: index):
        %1 = "arith.muli"(%arg1, %arg2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        "scf.forall.in_parallel"() ({
        ^bb0:
        }) : () -> ()
      }) : () -> ()
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index) -> ()
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "scf.index_switch"(%arg0) <{cases = array<i64: 0, -1>}> ({
      "scf.yield"() : () -> ()
    }, {
      "scf.yield"() : () -> ()
    }, {
      "scf.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @nested(%arg0: index) {
    scf.forall (%arg1) in (%arg0) {
      scf.forall (%arg2) in (4) {
        %0 = arith.muli %arg1, %arg2 : index
      } {mapping = [#gpu.thread<y>]}
    } {mapping = [#gpu.block<x>]}
    %c0 = arith.constant 0 : index
    scf.index_switch %arg0 
    case 0 {
      scf.yield
    }
    case -1 {
      scf.yield
    }
    default {
    }
    return
  }
}
"#,
    );
}

/// execute_region 内 cond_br 到两个 yield 块、多结果
#[test]
fn execute_region_branches() {
    round_trip(
        r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> i32, sym_name = "execmulti"}> ({
  ^bb0(%arg0: i1):
    %0:2 = "scf.execute_region"() ({
      "cf.cond_br"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb1:  // pred: ^bb0
      %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %2 = "arith.constant"() <{value = 2 : i64}> : () -> i64
      "scf.yield"(%1, %2) : (i32, i64) -> ()
    ^bb2:  // pred: ^bb0
      %3 = "arith.constant"() <{value = 3 : i32}> : () -> i32
      %4 = "arith.constant"() <{value = 4 : i64}> : () -> i64
      "scf.yield"(%3, %4) : (i32, i64) -> ()
    }) : () -> (i32, i64)
    "func.return"(%0#0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @execmulti(%arg0: i1) -> i32 {
    %0:2 = scf.execute_region -> (i32, i64) {
      cf.cond_br %arg0, ^bb1, ^bb2
    ^bb1:  // pred: ^bb0
      %c1_i32 = arith.constant 1 : i32
      %c2_i64 = arith.constant 2 : i64
      scf.yield %c1_i32, %c2_i64 : i32, i64
    ^bb2:  // pred: ^bb0
      %c3_i32 = arith.constant 3 : i32
      %c4_i64 = arith.constant 4 : i64
      scf.yield %c3_i32, %c4_i64 : i32, i64
    }
    return %0#0 : i32
  }
}
"#,
    );
}
