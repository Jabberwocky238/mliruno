//! affine 方言级往返测试：custom / generic 两种写法互相读写都要逐字节等于 mlir-opt 的输出
//! （用例由本地 mlir-opt 生成）。覆盖 fixtures 里没有的写法：同一个值既作维度又作 `symbol(..)`、
//! parallel 跨组去重与 `max` / `min` 组、prefetch、`disjoint` 为真、reduce。
use mlircontext::{Context, StaticSingleAssignment};

use crate::dialects::{affine, builtin, func};
use crate::{Dialect, Dialects};

fn dialects() -> Dialects {
    let mut b = builtin::BuiltinDialect::default();
    b.register_op::<builtin::ModuleOp>();
    let mut f = func::FuncDialect::default();
    f.register_op::<func::FuncOp>();
    f.register_op::<func::Return>();
    let mut a = affine::AffineDialect::default();
    a.register_op::<affine::DelinearizeIndexOp>();
    a.register_op::<affine::LinearizeIndexOp>();
    a.register_op::<affine::LoadOp>();
    a.register_op::<affine::ParallelOp>();
    a.register_op::<affine::PrefetchOp>();
    a.register_op::<affine::StoreOp>();
    a.register_op::<affine::VectorStoreOp>();
    a.register_op::<affine::YieldOp>();
    let mut d = Dialects::new();
    d.add(b);
    d.add(f);
    d.add(a);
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
fn ssa_forms() {
    round_trip(
        r#"#map = affine_map<(d0)[s0] -> (d0 + s0, d0 * 2)>
#map1 = affine_map<(d0)[s0] -> (s0, d0 floordiv 3)>
#map2 = affine_map<(d0, d1) -> (d0, d1 + 1)>
#map3 = affine_map<(d0) -> (d0, 0)>
#map4 = affine_map<(d0, d1) -> (d0, d1, d0 + 1)>
#map5 = affine_map<(d0, d1) -> (d0 + 10, 20, d0 + d1)>
#map6 = affine_map<() -> (0)>
#map7 = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<10x10xf32>, index, index, vector<4xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: memref<10x10xf32>, %arg1: index, %arg2: index, %arg3: vector<4xf32>):
    %0 = "affine.load"(%arg0, %arg1, %arg2) <{map = #map}> : (memref<10x10xf32>, index, index) -> f32
    "affine.store"(%0, %arg0, %arg1, %arg2) <{map = #map1}> : (f32, memref<10x10xf32>, index, index) -> ()
    "affine.prefetch"(%arg0, %arg1, %arg2) <{isDataCache = false, isWrite = true, localityHint = 2 : i32, map = #map2}> : (memref<10x10xf32>, index, index) -> ()
    "affine.vector_store"(%arg3, %arg0, %arg1) <{map = #map3}> : (vector<4xf32>, memref<10x10xf32>, index) -> ()
    "affine.parallel"(%arg1, %arg2, %arg2, %arg1) <{lowerBoundsGroups = dense<[1, 2]> : tensor<2xi32>, lowerBoundsMap = #map4, reductions = [], steps = [2, 3], upperBoundsGroups = dense<[2, 1]> : tensor<2xi32>, upperBoundsMap = #map5}> ({
    ^bb0(%arg5: index, %arg6: index):
      %3 = "affine.linearize_index"(%arg5, %arg6, %arg2) <{disjoint, operandSegmentSizes = array<i32: 2, 1>, static_basis = array<i64: -9223372036854775808, 4>}> : (index, index, index) -> index
      "affine.yield"() : () -> ()
    }) : (index, index, index, index) -> ()
    %1 = "affine.parallel"(%arg2) <{lowerBoundsGroups = dense<1> : tensor<1xi32>, lowerBoundsMap = #map6, reductions = [0], steps = [1], upperBoundsGroups = dense<1> : tensor<1xi32>, upperBoundsMap = #map7}> ({
    ^bb0(%arg4: index):
      "affine.yield"(%0) : (f32) -> ()
    }) : (index) -> f32
    %2:2 = "affine.delinearize_index"(%arg1, %arg2) <{static_basis = array<i64: -9223372036854775808, 4>}> : (index, index) -> (index, index)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
"#,
        r#"module {
  func.func @f(%arg0: memref<10x10xf32>, %arg1: index, %arg2: index, %arg3: vector<4xf32>) {
    %0 = affine.load %arg0[%arg1 + symbol(%arg2), %arg1 * 2] : memref<10x10xf32>
    affine.store %0, %arg0[symbol(%arg2), %arg1 floordiv 3] : memref<10x10xf32>
    affine.prefetch %arg0[%arg1, %arg2 + 1], write, locality<2>, instr : memref<10x10xf32>
    affine.vector_store %arg3, %arg0[%arg1, 0] : memref<10x10xf32>, vector<4xf32>
    affine.parallel (%arg4, %arg5) = (%arg1, max(%arg2, %arg1 + 1)) to (min(%arg2 + 10, 20), %arg2 + %arg1) step (2, 3) {
      %3 = affine.linearize_index disjoint [%arg4, %arg5] by (%arg2, 4) : index
    }
    %1 = affine.parallel (%arg4) = (0) to (%arg2) reduce ("addf") -> (f32) {
      affine.yield %0 : f32
    }
    %2:2 = affine.delinearize_index %arg1 into (%arg2, 4) : index, index
    return
  }
}
"#,
    );
}
