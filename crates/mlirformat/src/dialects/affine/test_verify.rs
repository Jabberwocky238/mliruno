//! affine 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `AffineOps.cpp`，用例取自
//! `Dialect/Affine/invalid.mlir`（有的用原文）
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{affine, arith, builtin, func, memref};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(memref::MemrefDialect::all());
    d.add(affine::AffineDialect::all());
    d
}

/// 读入 `src`，对第一个 `T` 跑校验
fn verify<T: Op + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare_traits(&mut ctx);
    let mut cfg = d.parse(&ctx, src, &crate::test_exec()).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.block(ssa.cfg().top()).ops().next().expect("有顶层 op");
    let id = ssa.op(top).preorder().find(|o| ssa.op(*o).is::<T>()).expect("找到 op");
    ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id).map_err(|m| m.line(<T as Op>::NAME))
}

fn err<T: Op + IRVerify>(src: &str, want: &str) {
    match verify::<T>(src) {
        Err(m) => assert!(m.contains(want), "报错 {m:?} 不含 {want:?}"),
        Ok(()) => panic!("应报错：{want}"),
    }
}

/// 上游 invalid.mlir 原文：affine.parallel 归约 f32、yield 给 i32
#[test]
fn yield_types_match_parent() {
    err::<affine::YieldOp>(
        "func.func @affine_parallel(%arg0 : index, %arg1 : index, %arg2 : index) {
  %0 = memref.alloc() : memref<100x100xi32>
  %1 = affine.parallel (%i, %j) = (0, 0) to (100, 100) step (10, 10) reduce (\"minimumf\") -> (f32) {
    %2 = affine.load %0[%i, %j] : memref<100x100xi32>
    affine.yield %2 : i32
  }
  return
}",
        "types mismatch between yield op and its parent",
    );
}

/// 个数对不上：带一个迭代参数的 affine.for，yield 什么都不给
#[test]
fn yield_count_matches_parent() {
    err::<affine::YieldOp>(
        "func.func @f(%x: i32) -> i32 {
  %r = affine.for %i = 0 to 10 iter_args(%a = %x) -> (i32) {
    affine.yield
  }
  return %r : i32
}",
        "parent of yield must have same number of results as the yield operands",
    );
    assert_eq!(
        verify::<affine::YieldOp>(
            "func.func @f(%x: i32) -> i32 {
  %r = affine.for %i = 0 to 10 iter_args(%a = %x) -> (i32) {
    affine.yield %a : i32
  }
  return %r : i32
}"
        ),
        Ok(())
    );
}
