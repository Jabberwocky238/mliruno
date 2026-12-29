//! tensor 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/Tensor/invalid.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func, scf, tensor};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(scf::ScfDialect::all());
    d.add(tensor::TensorDialect::all());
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
fn simple_ops() {
    err::<tensor::CastOp>("func.func @f(%t: tensor<1xf32>) { %0 = tensor.cast %t : tensor<1xf32> to tensor<2xf32>  return }", "operand type 'tensor<1xf32>' and result type 'tensor<2xf32>' are cast incompatible");
    err::<tensor::ExtractOp>(r#"func.func @f(%t: tensor<4xf32>, %i: index) { %0 = "tensor.extract"(%t, %i, %i) : (tensor<4xf32>, index, index) -> f32  return }"#, "incorrect number of indices for extract_element");
    err::<tensor::EmptyOp>("func.func @f(%i: index) { %0 = tensor.empty(%i) : tensor<?x?xf32>  return }", "incorrect number of dynamic sizes, has 1, expected 2");
    err::<tensor::ConcatOp>("func.func @f(%a: tensor<3xf32>, %b: tensor<3xf32>) { %0 = tensor.concat dim(0) %a, %b : (tensor<3xf32>, tensor<3xf32>) -> tensor<7xf32>  return }", "result type 'tensor<7xf32>'does not match inferred shape 'tensor<6xf32>' static sizes");
    err::<tensor::ReshapeOp>("func.func @f(%t: tensor<4xf32>, %s: tensor<1xi32>) { %0 = tensor.reshape %t(%s) : (tensor<4xf32>, tensor<1xi32>) -> tensor<8xf32>  return }", "source and destination tensor should have the same number of elements");
}

#[test]
fn slices() {
    err::<tensor::ExtractSliceOp>("func.func @f(%t: tensor<8x16x4xf32>) { %0 = tensor.extract_slice %t[0, 0, 0][2, 2, 2][1, 1, 1] : tensor<8x16x4xf32> to tensor<4x4x4xf32>  return }", "expected type to be 'tensor<2x2x2xf32>' or a rank-reduced version. (size mismatch)");
    err::<tensor::ExtractSliceOp>("func.func @f(%t: tensor<10xf32>) { %0 = tensor.extract_slice %t[10][1][1] : tensor<10xf32> to tensor<1xf32>  return }", "offset 0 is out-of-bounds: 10 >= 10");
    err::<tensor::ExtractSliceOp>("func.func @f(%t: tensor<8x16x4xf32>) { %0 = tensor.extract_slice %t[0, 0][2, 2][1, 1] : tensor<8x16x4xf32> to tensor<2x2xf32>  return }", "expected 3 offset values");
    assert_eq!(verify::<tensor::ExtractSliceOp>("func.func @f(%t: tensor<8x16x4xf32>) { %0 = tensor.extract_slice %t[0, 0, 0][1, 16, 4][1, 1, 1] : tensor<8x16x4xf32> to tensor<16x4xf32>  return }"), Ok(()));
    err::<tensor::InsertSliceOp>("func.func @f(%s: tensor<4x4xi32>, %t: tensor<8x16x4xf32>) { %0 = tensor.insert_slice %s into %t[0, 0, 0][4, 4, 1][1, 1, 1] : tensor<4x4xi32> into tensor<8x16x4xf32>  return }", "expected element type to be 'f32'");
}

#[test]
fn reshapes_and_pad() {
    err::<tensor::CollapseShapeOp>("func.func @f(%t: tensor<2x3x4xf32>) { %0 = tensor.collapse_shape %t [[0, 1], [2]] : tensor<2x3x4xf32> into tensor<5x4xf32>  return }", "expected dimension 0 of collapsed type to be static value of 6");
    err::<tensor::ExpandShapeOp>("func.func @f(%t: tensor<6xf32>) { %0 = tensor.expand_shape %t [[0, 1]] output_shape [2, 4] : tensor<6xf32> into tensor<2x4xf32>  return }", "expected dimension 0 of collapsed type to be static value of 8");
    assert_eq!(verify::<tensor::CollapseShapeOp>("func.func @f(%t: tensor<2x3x4xf32>) { %0 = tensor.collapse_shape %t [[0, 1], [2]] : tensor<2x3x4xf32> into tensor<6x4xf32>  return }"), Ok(()));
    err::<tensor::PadOp>("func.func @f(%t: tensor<4xf32>, %p: f32) { %0 = tensor.pad %t low[1] high[1] { ^bb0(%i: index): tensor.yield %p : f32 } : tensor<4xf32> to tensor<7xf32>  return }", "specified type 'tensor<7xf32>' does not match the inferred type 'tensor<6xf32>'");
}

#[test]
fn gather_scatter() {
    err::<tensor::GatherOp>("func.func @f(%s: tensor<4x5xf32>, %i: tensor<1x2x1xindex>) { %0 = tensor.gather %s[%i] gather_dims([]) : (tensor<4x5xf32>, tensor<1x2x1xindex>) -> tensor<1x2x5xf32>  return }", "gather_dims must be non-empty");
    assert_eq!(verify::<tensor::GatherOp>("func.func @f(%s: tensor<4x5xf32>, %i: tensor<1x2x1xindex>) { %0 = tensor.gather %s[%i] gather_dims([0]) : (tensor<4x5xf32>, tensor<1x2x1xindex>) -> tensor<1x2x5xf32>  return }"), Ok(()));
}

/// 类型约束与 from_elements / bitcast / yield 的检查（上游 Dialect/Tensor/invalid.mlir）
#[test]
fn type_constraints() {
    err::<tensor::DimOp>("func.func @f(%a: tensor<f32>, %i: index) { %0 = tensor.dim %a, %i : tensor<f32>  return }", "operand #0 must be non-0-ranked or unranked tensor, but got 'tensor<f32>'");
    err::<tensor::RankOp>("func.func @f(%a: f32) { %0 = \"tensor.rank\"(%a) : (f32) -> index  return }", "operand #0 must be tensor of any non-token type values");
    err::<tensor::BitcastOp>(
        "func.func @f(%a: tensor<?xi64>) { %0 = tensor.bitcast %a : tensor<?xi64> to tensor<?xindex>  return }",
        "result #0 must be tensor of signless integer or unsigned integer or signed integer or floating-point values, but got 'tensor<?xindex>'",
    );
    err::<tensor::BitcastOp>("func.func @f(%a: tensor<4xi32>) { %0 = tensor.bitcast %a : tensor<4xi32> to tensor<4xi64>  return }", "operand type 'tensor<4xi32>' and result type 'tensor<4xi64>' are cast incompatible");
    err::<tensor::FromElementsOp>(
        "func.func @f(%a: i32) { %0 = \"tensor.from_elements\"(%a) : (i32) -> tensor<2xi32>  return }",
        "failed to verify that operand types match result element type",
    );
    assert_eq!(verify::<tensor::FromElementsOp>("func.func @f(%a: i32) { %0 = tensor.from_elements %a, %a : tensor<2xi32>  return }"), Ok(()));
    assert_eq!(verify::<tensor::BitcastOp>("func.func @f(%a: tensor<4xi32>) { %0 = tensor.bitcast %a : tensor<4xi32> to tensor<4xf32>  return }"), Ok(()));
}
