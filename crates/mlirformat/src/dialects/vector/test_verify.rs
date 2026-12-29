//! vector 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/Vector/invalid.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func, memref, vector};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(memref::MemrefDialect::all());
    d.add(vector::VectorDialect::all());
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
fn broadcast_extract_insert() {
    err::<vector::BroadcastOp>("func.func @f(%v: vector<4x3xf32>) { %0 = vector.broadcast %v : vector<4x3xf32> to vector<3xf32>  return }", "source rank higher than destination rank");
    err::<vector::BroadcastOp>("func.func @f(%v: vector<2xf32>) { %0 = vector.broadcast %v : vector<2xf32> to vector<4x3xf32>  return }", "dimension mismatch (2 vs. 3)");
    assert_eq!(verify::<vector::BroadcastOp>("func.func @f(%v: f32) { %0 = vector.broadcast %v : f32 to vector<4xf32>  return }"), Ok(()));
    err::<vector::ExtractOp>("func.func @f(%v: vector<4x8xf32>) { %0 = vector.extract %v[0, 0, 0] : f32 from vector<4x8xf32>  return }", "expected position attribute of rank no greater than vector rank");
    err::<vector::ExtractOp>("func.func @f(%v: vector<4x8xf32>) { %0 = vector.extract %v[0, 8] : f32 from vector<4x8xf32>  return }", "expected position attribute #2 to be a non-negative integer smaller than the corresponding vector dimension");
    err::<vector::InsertOp>("func.func @f(%a: f32, %v: vector<4x8xf32>) { %0 = vector.insert %a, %v[0] : f32 into vector<4x8xf32>  return }", "expected position attribute rank to match the dest vector rank");
}

#[test]
fn shuffle_and_slices() {
    err::<vector::Shuffle>("func.func @f(%a: vector<2xf32>, %b: vector<2xf32>) { %0 = vector.shuffle %a, %b [0, 4] : vector<2xf32>, vector<2xf32>  return }", "mask index #2 out of range");
    err::<vector::ExtractStridedSliceOp>("func.func @f(%v: vector<4x8xf32>) { %0 = vector.extract_strided_slice %v {offsets = [3], sizes = [2], strides = [1]} : vector<4x8xf32> to vector<2x8xf32>  return }", "expected sum(offsets, sizes) dimension 0 to be confined to [0, 5)");
    err::<vector::ExtractStridedSliceOp>("func.func @f(%v: vector<4x8xf32>) { %0 = vector.extract_strided_slice %v {offsets = [1], sizes = [2], strides = [1]} : vector<4x8xf32> to vector<2x4xf32>  return }", "expected result type to be 'vector<2x8xf32>'");
    err::<vector::InsertStridedSliceOp>("func.func @f(%a: vector<4xf32>, %v: vector<4x8xf32>) { %0 = vector.insert_strided_slice %a, %v {offsets = [0, 6], strides = [1]} : vector<4xf32> into vector<4x8xf32>  return }", "expected sum(offsets, source vector shape) dimension 1 to be confined to [1, 9)");
}

#[test]
fn casts_masks_reductions() {
    err::<vector::ShapeCastOp>("func.func @f(%v: vector<5x6xf32>) { %0 = vector.shape_cast %v : vector<5x6xf32> to vector<4x5xf32>  return }", "has different number of elements at source (30) and result (20)");
    err::<vector::BitCastOp>("func.func @f(%v: vector<4xf32>) { %0 = vector.bitcast %v : vector<4xf32> to vector<3xi64>  return }", "source/result bitwidth of the minor 1-D vectors must be equal");
    err::<vector::TransposeOp>("func.func @f(%v: vector<4x7xf32>) { %0 = vector.transpose %v, [1, 1] : vector<4x7xf32> to vector<7x4xf32>  return }", "duplicate position index: 1");
    err::<vector::ConstantMaskOp>("func.func @f() { %0 = vector.constant_mask [3, 0] : vector<4x3xi1>  return }", "expected all mask dim sizes to be zeros");
    err::<vector::MultiDimReductionOp>("func.func @f(%v: vector<4x16xf32>, %a: vector<16xf32>) { %0 = vector.multi_reduction <add>, %v, %a [1] : vector<4x16xf32> to vector<16xf32>  return }", "destination type 'vector<16xf32>' is incompatible with source type 'vector<4x16xf32>'");
    err::<vector::ReductionOp>("func.func @f(%v: vector<16xf32>) { %0 = vector.reduction <xor>, %v : vector<16xf32> into f32  return }", "unsupported reduction type 'f32' for kind 'xor'");
}

#[test]
fn load_store() {
    err::<vector::LoadOp>("func.func @f(%m: memref<?x?xf32>, %i: index) { %0 = vector.load %m[%i] : memref<?x?xf32>, vector<8xf32>  return }", "requires 2 indices");
    err::<vector::StoreOp>("func.func @f(%v: vector<8xf32>, %m: memref<?xi32>, %i: index) { vector.store %v, %m[%i] : memref<?xi32>, vector<8xf32>  return }", "base and valueToStore element type should match");
    assert_eq!(verify::<vector::LoadOp>("func.func @f(%m: memref<?x?xf32>, %i: index) { %0 = vector.load %m[%i, %i] : memref<?x?xf32>, vector<8xf32>  return }"), Ok(()));
}
