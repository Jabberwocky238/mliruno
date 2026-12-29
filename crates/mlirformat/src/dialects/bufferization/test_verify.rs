//! bufferization 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：报错文字同上游 `Dialect/Bufferization/invalid.mlir`
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{builtin, bufferization, func};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(bufferization::BufferizationDialect::all());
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
fn materialize_in_destination() {
    use bufferization::MaterializeInDestinationOp as M;
    let f = |body: &str| format!("func.func @f(%a: tensor<?xf32>, %t: tensor<?xf32>, %m: memref<?xf32>, %a4: tensor<4xf32>, %t5: tensor<5xf32>, %a55: tensor<5x5xf32>, %v: vector<5xf32>, %a5: tensor<5xf32>) {{ {body}  return }}");
    err::<M>(&f("bufferization.materialize_in_destination %a4 in %t5 : (tensor<4xf32>, tensor<5xf32>) -> tensor<5xf32>"), "source/destination shapes are incompatible");
    err::<M>(&f("bufferization.materialize_in_destination %a55 in %t5 : (tensor<5x5xf32>, tensor<5xf32>) -> tensor<5xf32>"), "source rank (2) does not match destination rank (1)");
    err::<M>(&f("bufferization.materialize_in_destination %a5 in %v : (tensor<5xf32>, vector<5xf32>) -> ()"), "'dest' must be a tensor or a memref");
    err::<M>(&f("bufferization.materialize_in_destination %a in restrict %m : (tensor<?xf32>, memref<?xf32>) -> (tensor<?xf32>)"), "memref 'dest' implies zero results");
    err::<M>(&f("bufferization.materialize_in_destination %a in %t : (tensor<?xf32>, tensor<?xf32>) -> ()"), "tensor 'dest' implies exactly one tensor result");
    err::<M>(&f("bufferization.materialize_in_destination %a in restrict %t : (tensor<?xf32>, tensor<?xf32>) -> (tensor<?xf32>)"), "'restrict' is valid only for memref destinations");
    err::<M>(&f("bufferization.materialize_in_destination %a in writable %t : (tensor<?xf32>, tensor<?xf32>) -> (tensor<?xf32>)"), "'writable' must be specified if and only if the destination is of memref type");
    err::<M>(&f("bufferization.materialize_in_destination %a in %t : (tensor<?xf32>, tensor<?xf32>) -> (tensor<6xf32>)"), "result and 'dest' types must match");
    assert_eq!(verify::<M>(&f("bufferization.materialize_in_destination %a in restrict writable %m : (tensor<?xf32>, memref<?xf32>) -> ()")), Ok(()));
}
