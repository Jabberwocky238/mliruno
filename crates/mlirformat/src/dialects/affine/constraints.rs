//! affine 方言的手写校验（`AffineOps.cpp` 的 `AffineDmaStartOp` / `AffineDmaWaitOp` / `AffineYieldOp::verify`），写在各 op 的
//! `traits(..)` 里（SPEC 6.4 / 12.17.3）。报错同上游。下标"是合法的维 / 符号"（`isValidAffineIndexOperand`，要看 affine 作用域）
//! 与 affine.load / store 一样不在这里查，只查下标是 `index`。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AffineMap, Attribute, Context, MemRefType, OpId, Type, ValueId};

use super::{ForOp, IfOp, ParallelOp};
use crate::{Constraint, SsaCfg, VerifyMsg};

fn is_memref(ssa: &SsaCfg<'_>, v: ValueId) -> bool {
    MemRefType::try_from(ssa.value(v).ty()).is_ok()
}

fn all_index(ssa: &SsaCfg<'_>, vs: &[ValueId]) -> bool {
    vs.iter().all(|&v| matches!(ssa.value(v).ty(), Type::Index))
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

impl Constraint<(&Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for DmaStart {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (ops, src, dst, tag): (&Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)) -> Result<(), VerifyMsg> {
        let (ns, nd, nt) = (inputs(src), inputs(dst), inputs(tag));
        let (d, t) = (1 + ns, 2 + ns + nd);
        // 先按上游次序查三个 memref（个数不够时取不到的不查，留给个数检查）
        if ops.first().is_some_and(|&v| !is_memref(ssa, v)) {
            return err("expected DMA source to be of memref type");
        }
        if ops.get(d).is_some_and(|&v| !is_memref(ssa, v)) {
            return err("expected DMA destination to be of memref type");
        }
        if ops.get(t).is_some_and(|&v| !is_memref(ssa, v)) {
            return err("expected DMA tag to be of memref type");
        }
        let all = ns + nd + nt;
        if ops.len() != all + 3 + 1 && ops.len() != all + 3 + 1 + 2 {
            return err("incorrect number of operands");
        }
        if !all_index(ssa, &ops[1..d]) {
            return err("src index to dma_start must have 'index' type");
        }
        if !all_index(ssa, &ops[d + 1..t]) {
            return err("dst index to dma_start must have 'index' type");
        }
        if !all_index(ssa, &ops[t + 1..t + 1 + nt]) {
            return err("tag index to dma_start must have 'index' type");
        }
        Ok(())
    }
}

/// `affine.dma_wait`：tag 是 memref、下标是 `index`
pub struct DmaWait;

impl Constraint<(&Vec<ValueId>, &Attribute<'static>)> for DmaWait {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (ops, tag): (&Vec<ValueId>, &Attribute<'static>)) -> Result<(), VerifyMsg> {
        if ops.first().is_some_and(|&v| !is_memref(ssa, v)) {
            return err("expected DMA tag to be of memref type");
        }
        let n = inputs(tag).min(ops.len().saturating_sub(1));
        if !all_index(ssa, &ops[1.min(ops.len())..1.min(ops.len()) + n]) {
            return err("index to dma_wait must have 'index' type");
        }
        Ok(())
    }
}

/// `affine.yield`：父 op 是 affine.if / for / parallel，个数、类型同父 op 的结果
pub struct YieldParent;

impl Constraint<(&Vec<ValueId>,)> for YieldParent {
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
        let mismatch = results.iter().zip(operands).any(|(&r, &v)| {
            let (want, got) = (ssa.value(r).ty(), ssa.value(v).ty());
            want != got
        });
        if mismatch {
            return err("types mismatch between yield op and its parent");
        }
        Ok(())
    }
}
