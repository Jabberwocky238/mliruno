//! memref 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/MemRef/invalid.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func, memref};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(memref::MemrefDialect::all());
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

#[test]
fn access_and_alloc() {
    err::<memref::LoadOp>("func.func @f(%m: memref<4xf32>, %i: index) { %0 = memref.load %m[%i, %i] : memref<4xf32>  return }", "invalid number of indices for accessed memref, expected 1 but got 2");
    err::<memref::AllocOp>("func.func @f(%i: index) { %0 = memref.alloc(%i) : memref<4xf32>  return }", "incorrect number of dynamic sizes, has 1, expected 0");
    err::<memref::AllocOp>("func.func @f(%i: index) { %0 = memref.alloc()[%i] : memref<4xf32>  return }", "symbol operand count does not equal memref symbol count: expected 0, got 1");
    assert_eq!(verify::<memref::AllocaOp>("func.func @f(%i: index) { %0 = memref.alloca(%i) : memref<?xf32>  return }"), Ok(()));
    // strided 布局的符号数 = 动态的步长与偏移个数（上游 Affine/memref-stride-calculation.mlir）
    assert_eq!(verify::<memref::AllocOp>("func.func @f(%i: index) { %0 = memref.alloc(%i)[%i, %i] : memref<3x4x?xf32, strided<[?, ?, 1], offset: 0>>  return }"), Ok(()));
    err::<memref::AtomicRMWOp>("func.func @f(%m: memref<4xi32>, %v: i32, %i: index) { %0 = memref.atomic_rmw addf %v, %m[%i] : (i32, memref<4xi32>) -> i32  return }", "with kind 'addf' expects a floating-point type");
}

#[test]
fn casts_and_views() {
    err::<memref::CastOp>("func.func @f(%m: memref<2x5xf32>) { %0 = memref.cast %m : memref<2x5xf32> to memref<*xi32>  return }", "operand type 'memref<2x5xf32>' and result type 'memref<*xi32>' are cast incompatible");
    err::<memref::CastOp>("func.func @f(%m: memref<12x4x16xf32, strided<[64, 16, 1]>>) { %0 = memref.cast %m : memref<12x4x16xf32, strided<[64, 16, 1]>> to memref<12x4x16xf32, strided<[128, 32, 2]>>  return }", "are cast incompatible");
    assert_eq!(verify::<memref::CastOp>("func.func @f(%m: memref<4xf32>) { %0 = memref.cast %m : memref<4xf32> to memref<?xf32>  return }"), Ok(()));
    err::<memref::ReshapeOp>("func.func @f(%m: memref<4xf32>, %s: memref<1xi32>) { %0 = memref.reshape %m(%s) : (memref<4xf32>, memref<1xi32>) -> memref<4xi32>  return }", "element types of source and destination memref types should be the same");
    err::<memref::ReshapeOp>("func.func @f(%m: memref<4xf32>, %s: memref<1xi32>) { %0 = memref.reshape %m(%s) : (memref<4xf32>, memref<1xi32>) -> memref<2x2xf32>  return }", "length of shape operand differs from the result's memref rank");
    err::<memref::ViewOp>("func.func @f(%m: memref<2048xi8>, %i: index) { %0 = memref.view %m[%i][%i] : memref<2048xi8> to memref<?x?xf32>  return }", "incorrect number of dynamic sizes, has 1, expected 2");
}

#[test]
fn global_and_misc() {
    err::<memref::GlobalOp>("memref.global \"private\" @g : memref<?xf32>", "type should be static shaped memref, but got 'memref<?xf32>'");
    err::<memref::GlobalOp>(r#""memref.global"() <{constant, initial_value = dense<1.000000e+00> : tensor<1xf32>, sym_name = "g", sym_visibility = "private", type = memref<1xf16>}> : () -> ()"#, "initial value element expected to be of type 'f16', but was of type 'f32'");
    err::<memref::DistinctObjectsOp>(r#"func.func @f() { "memref.distinct_objects"() : () -> ()  return }"#, "expected at least one operand");
}

#[test]
fn subview_and_reinterpret() {
    err::<memref::SubViewOp>("func.func @f(%m: memref<8x16x4xf32>) { %0 = memref.subview %m[0, 0, 0][8, 16, 4][1, 1, 1] : memref<8x16x4xf32> to memref<8x16x4xf32, strided<[64, 4, 1], offset: 8>>  return }", "expected result type to be 'memref<8x16x4xf32, strided<[64, 4, 1]>>' or a rank-reduced version. (mismatch of result layout)");
    err::<memref::SubViewOp>("func.func @f(%m: memref<8x16x4xf32>) { %0 = memref.subview %m[0, 0, 0][8, 16, 4][1, 1, 1] : memref<8x16x4xf32> to memref<8x16x4xi32>  return }", "expected result element type to be 'f32', but got 'memref<8x16x4xi32>'");
    err::<memref::SubViewOp>("func.func @f(%m: memref<10xf32>) { %0 = memref.subview %m[10][1][1] : memref<10xf32> to memref<1xf32, strided<[1], offset: 10>>  return }", "offset 0 is out-of-bounds: 10 >= 10");
    err::<memref::SubViewOp>("func.func @f(%m: memref<10xf32>) { %0 = memref.subview %m[-1][1][1] : memref<10xf32> to memref<1xf32, strided<[1], offset: ?>>  return }", "expected offsets to be non-negative, but got -1");
    assert_eq!(verify::<memref::SubViewOp>("func.func @f(%m: memref<8x16x4xf32>) { %0 = memref.subview %m[0, 2, 0][8, 1, 4][1, 1, 1] : memref<8x16x4xf32> to memref<8x4xf32, strided<[64, 1], offset: 8>>  return }"), Ok(()));
    // 静态偏移 0 乘动态步长得 0（上游 SaturatedInteger；Transforms/compose-subview.mlir、Vector/vector-transferop-opt.mlir）
    assert_eq!(verify::<memref::SubViewOp>("func.func @f(%m: memref<256x?xf32>, %s: index) { %0 = memref.subview %m[0, 0][8, %s][1, 1] : memref<256x?xf32> to memref<8x?xf32>  return }"), Ok(()));
    assert_eq!(verify::<memref::SubViewOp>("func.func @f(%m: memref<?x?xf32>, %s: index) { %0 = memref.subview %m[0, 0][%s, %s][1, 1] : memref<?x?xf32> to memref<?x?xf32, strided<[?, 1]>>  return }"), Ok(()));
    err::<memref::ReinterpretCastOp>("func.func @f(%m: memref<?xf32>) { %0 = memref.reinterpret_cast %m to offset: [2], sizes: [10], strides: [1] : memref<?xf32> to memref<10xf32, strided<[1], offset: 1>>  return }", "expected result type with offset = 2 instead of 1");
    err::<memref::ReinterpretCastOp>("func.func @f(%m: memref<?xf32>) { %0 = memref.reinterpret_cast %m to offset: [0], sizes: [10], strides: [1] : memref<?xf32> to memref<10xi32>  return }", "source element type ('f32') does not match result element type ('i32')");
}

#[test]
fn expand_and_collapse() {
    err::<memref::CollapseShapeOp>("func.func @f(%m: memref<2x3xf32>) { %0 = memref.collapse_shape %m [[0, 1]] : memref<2x3xf32> into memref<5xf32>  return }", "collapsed dim size (5) must equal reassociation group size (6)");
    err::<memref::CollapseShapeOp>("func.func @f(%m: memref<?x?xf32, strided<[?, 1], offset: ?>>) { %0 = memref.collapse_shape %m [[0], [1]] : memref<?x?xf32, strided<[?, 1], offset: ?>> into memref<?x?xf32>  return }", "expected collapsed type to be 'memref<?x?xf32, strided<[?, 1], offset: ?>>' but found 'memref<?x?xf32>'");
    err::<memref::ExpandShapeOp>("func.func @f(%m: memref<6xf32>) { %0 = memref.expand_shape %m [[0, 1]] output_shape [2, 4] : memref<6xf32> into memref<2x4xf32>  return }", "collapsed dim size (6) must equal reassociation group size (8)");
    err::<memref::ExpandShapeOp>("func.func @f(%m: memref<6xf32>) { %0 = memref.expand_shape %m [[0, 1]] output_shape [2, 2] : memref<6xf32> into memref<2x3xf32>  return }", "invalid output shape provided at pos 1");
    assert_eq!(verify::<memref::ExpandShapeOp>("func.func @f(%m: memref<6xf32>) { %0 = memref.expand_shape %m [[0, 1]] output_shape [2, 3] : memref<6xf32> into memref<2x3xf32>  return }"), Ok(()));
    assert_eq!(verify::<memref::CollapseShapeOp>("func.func @f(%m: memref<2x3xf32>) { %0 = memref.collapse_shape %m [[0, 1]] : memref<2x3xf32> into memref<6xf32>  return }"), Ok(()));
}

/// dma_start 的操作数布局与几个 op 的类型约束（上游 Dialect/MemRef/invalid.mlir）
#[test]
fn dma_start_and_types() {
    err::<memref::DmaStartOp>("func.func @f() { \"memref.dma_start\"() : () -> ()  return }", "expected at least 4 operands");
    err::<memref::DmaStartOp>(
        "func.func @f(%src: memref<2x2x2xf32>, %idx: index) { \"memref.dma_start\"(%src, %idx, %idx, %idx) : (memref<2x2x2xf32>, index, index, index) -> ()  return }",
        "expected at least 7 operands",
    );
    err::<memref::DmaStartOp>(
        "func.func @f(%src: memref<2x2xf32>, %idx: index, %dst: memref<2xf32, 1>, %tag: memref<i32, 2>, %flt: f32) { \"memref.dma_start\"(%src, %idx, %flt, %dst, %idx, %tag, %idx) : (memref<2x2xf32>, index, f32, memref<2xf32, 1>, index, memref<i32, 2>, index) -> ()  return }",
        "expected source indices to be of index type",
    );
    err::<memref::DmaStartOp>(
        "func.func @f(%src: memref<2x2xf32>, %idx: index, %dst: memref<2xf32, 1>, %tag: memref<i32, 2>) { \"memref.dma_start\"(%src, %idx, %idx, %dst, %idx, %idx, %tag, %idx, %idx, %idx) : (memref<2x2xf32>, index, index, memref<2xf32, 1>, index, index, memref<i32, 2>, index, index, index) -> ()  return }",
        "incorrect number of operands",
    );
    err::<memref::DmaStartOp>(
        "func.func @f(%src: memref<2x2xf32>, %idx: index, %dst: memref<2xf32, 1>, %tag: memref<i32, 2>, %flt: f32) { \"memref.dma_start\"(%src, %idx, %idx, %dst, %idx, %idx, %tag, %idx, %flt) : (memref<2x2xf32>, index, index, memref<2xf32, 1>, index, index, memref<i32, 2>, index, f32) -> ()  return }",
        "expected stride and num elements per stride to be of type index",
    );
    err::<memref::RankOp>("func.func @f(%a: f32) { %0 = \"memref.rank\"(%a) : (f32) -> index  return }", "operand #0 must be ranked or unranked memref of any non-token type values");
    err::<memref::DimOp>(
        "func.func @f(%a: memref<f32>, %i: index) { %0 = memref.dim %a, %i : memref<f32>  return }",
        "operand #0 must be unranked.memref of any non-token type values or non-0-ranked.memref of any non-token type values, but got 'memref<f32>'",
    );
}
