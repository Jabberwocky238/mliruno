//! affine 方言的手写校验（`AffineOps.cpp` 的 `AffineDmaStartOp` / `AffineDmaWaitOp` / `AffineYieldOp::verify`），写在各 op 的
//! `traits(..)` 里（SPEC 6.4 / 12.17.3）。报错同上游。下标"是合法的维 / 符号"（`isValidAffineIndexOperand`，要看 affine 作用域）
//! 与 affine.load / store 一样不在这里查，只查下标是 `index`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AffineMap, Attribute, Context, Interners, OpId, Ty, TypeData, ValueId};

use super::{ForOp, IfOp, ParallelOp};
use crate::shaped::Shaped;
use crate::{Constraint, ContextConstraint, SsaCfg, VerifyMsg};

fn is_memref(itn: &Interners, v: Ty) -> bool {
    Shaped::memref(v, itn).is_some()
}

fn all_index(itn: &Interners, vs: &[Ty]) -> bool {
    vs.iter().all(|&v| matches!(itn.ty_data(v), TypeData::Index))
}

/// 映射的输入个数（维 + 符号）
fn inputs(m: &Attribute<'_>) -> usize {
    AffineMap::try_from(m).map_or(0, |m| (m.dims + m.syms) as usize)
}

fn err(s: &str) -> Result<(), VerifyMsg> {
    Err(String::from(s).into())
}

/// `affine.dma_start`：三个 memref、操作数个数、各组下标是 `index`
pub struct DmaStart;

impl Constraint<(&[Ty], &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for DmaStart {
    fn check(itn: &Interners, (ops, src, dst, tag): (&[Ty], &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), VerifyMsg> {
        let (ns, nd, nt) = (inputs(src), inputs(dst), inputs(tag));
        let (d, t) = (1 + ns, 2 + ns + nd);
        // 先按上游次序查三个 memref（个数不够时取不到的不查，留给个数检查）
        if ops.first().is_some_and(|&v| !is_memref(itn, v)) {
            return err("expected DMA source to be of memref type");
        }
        if ops.get(d).is_some_and(|&v| !is_memref(itn, v)) {
            return err("expected DMA destination to be of memref type");
        }
        if ops.get(t).is_some_and(|&v| !is_memref(itn, v)) {
            return err("expected DMA tag to be of memref type");
        }
        let all = ns + nd + nt;
        if ops.len() != all + 3 + 1 && ops.len() != all + 3 + 1 + 2 {
            return err("incorrect number of operands");
        }
        if !all_index(itn, &ops[1..d]) {
            return err("src index to dma_start must have 'index' type");
        }
        if !all_index(itn, &ops[d + 1..t]) {
            return err("dst index to dma_start must have 'index' type");
        }
        if !all_index(itn, &ops[t + 1..t + 1 + nt]) {
            return err("tag index to dma_start must have 'index' type");
        }
        Ok(())
    }
}

/// `affine.dma_wait`：tag 是 memref、下标是 `index`
pub struct DmaWait;

impl Constraint<(&[Ty], &Attribute<'static>)> for DmaWait {
    fn check(itn: &Interners, (ops, tag): (&[Ty], &Attribute<'static>)) -> Result<(), VerifyMsg> {
        if ops.first().is_some_and(|&v| !is_memref(itn, v)) {
            return err("expected DMA tag to be of memref type");
        }
        let n = inputs(tag).min(ops.len().saturating_sub(1));
        if !all_index(itn, &ops[1.min(ops.len())..1.min(ops.len()) + n]) {
            return err("index to dma_wait must have 'index' type");
        }
        Ok(())
    }
}

/// `affine.yield`：父 op 是 affine.if / for / parallel，个数、类型同父 op 的结果
pub struct YieldParent;

impl ContextConstraint<(&Vec<ValueId>,)> for YieldParent {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (operands,): (&Vec<ValueId>,)) -> Result<(), VerifyMsg> {
        let Some(p) = ssa.op(op).parent_op() else { return Ok(()) };
        let parent = ssa.op(p);
        if !(parent.is::<ParallelOp>() || parent.is::<IfOp>() || parent.is::<ForOp>()) {
            return err("only terminates affine.if/for/parallel regions");
        }
        let results = parent.results();
        if results.len() != operands.len() {
            return err("parent of yield must have same number of results as the yield operands");
        }
        if results.iter().zip(operands).any(|(&r, &v)| ssa.value(r).ty_id() != ssa.value(v).ty_id()) {
            return err("types mismatch between yield op and its parent");
        }
        Ok(())
    }
}
