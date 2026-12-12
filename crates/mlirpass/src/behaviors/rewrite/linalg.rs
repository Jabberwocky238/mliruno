//! linalg 方言的规范化规则（MLIR `LinalgOps.cpp`）：
//!
//! - `linalg.copy` 输入就是输出时：缓冲区语义下删掉，张量语义下换成输入（`EraseSelfCopy`）；
//! - `collapse_shape` / `expand_shape` 的源是 `linalg.fill`：先重排 init 再填（`FoldFillWithTensorReshape`）；
//! - `tensor.extract` 取 `linalg.fill` 的结果：就是填充值（`FoldFillWithTensorExtract`）。

use alloc::vec;

use mlircontext::{IntoStatic, OpId, ValueId};
use mlirformat::dialects::linalg::{self, NamedStructured};
use mlirformat::dialects::tensor;

use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(EraseSelfCopy);
    register_fill(t);
}

/// `linalg.fill` 的规范化规则（MLIR `FillOp::getCanonicalizationPatterns` 里已实现的部分）
pub(super) fn register_fill(t: &mut RuleTable) {
    t.add(FoldFillWithCollapse).add(FoldFillWithExpand).add(FoldFillWithTensorExtract);
}

/// `v` 由 `linalg.fill` 给出时取（填充值, init）
fn fill_of(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<(ValueId, ValueId)> {
    let f = rw.ssa().value(v).defining_op().and_then(|d| rw.ssa().op(d).get::<linalg::Fill>())?;
    let p = f.parts(rw.ssa());
    Some((*p.inputs.first()?, *p.outputs.first()?))
}

/// 重排后的 init 上新建 `linalg.fill` 替换重排
fn refill<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, value: ValueId, init: ValueId) -> bool {
    let ty = rw.ssa().value(init).ty().clone().into_static();
    rw.replace_with(op, &linalg::Fill { inputs: vec![value], outputs: vec![init], result_tensors: vec![ty], ..Default::default() })
}

struct FoldFillWithCollapse;

impl<'a> Rule<'a> for FoldFillWithCollapse {
    type Root = tensor::CollapseShapeOp;

    fn rewrite(&self, r: &tensor::CollapseShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((value, init)) = fill_of(rw, r.src) else { return false };
        let new_init = rw.create_value(&tensor::CollapseShapeOp { src: init, ..r.clone() }, op);
        refill(rw, op, value, new_init)
    }
}

struct FoldFillWithExpand;

impl<'a> Rule<'a> for FoldFillWithExpand {
    type Root = tensor::ExpandShapeOp;

    fn rewrite(&self, r: &tensor::ExpandShapeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((value, init)) = fill_of(rw, r.src) else { return false };
        let new_init = rw.create_value(&tensor::ExpandShapeOp { src: init, ..r.clone() }, op);
        refill(rw, op, value, new_init)
    }
}

struct FoldFillWithTensorExtract;

impl<'a> Rule<'a> for FoldFillWithTensorExtract {
    type Root = tensor::ExtractOp;

    fn rewrite(&self, r: &tensor::ExtractOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((value, _)) = fill_of(rw, r.tensor) else { return false };
        rw.replace(op, &[value]);
        true
    }
}

struct EraseSelfCopy;

impl<'a> Rule<'a> for EraseSelfCopy {
    type Root = linalg::Copy;

    fn rewrite(&self, r: &linalg::Copy, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (inputs, outputs, tensors) = {
            let p = r.parts(rw.ssa());
            (p.inputs.to_vec(), p.outputs.to_vec(), !p.result_tensors.is_empty())
        };
        if inputs != outputs {
            return false;
        }
        if tensors {
            rw.replace(op, &inputs);
        } else {
            rw.erase(op);
        }
        true
    }
}
