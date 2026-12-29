//! 非结构化控制流（上游 `UnstructuredControlFlow.h`、`bufferizeBlockSignature`、cf 方言的 `BufferizableOpInterfaceImpl.cpp`）：
//!
//! - 分支 op（`cf.br` / `cf.cond_br`）：不读不写，传给后继的操作数与后继的块参数可能等价；缓冲化什么都不做；
//! - 含多个块的 op（`func.func`、`scf.execute_region`）：非入口块的块参数与各前驱分支传来的操作数可能等价，
//!   缓冲区类型取这些操作数的（不一致时用全动态布局）；缓冲化时块参数改成缓冲区类型（[`Bufferizer::bufferize_block_signature`]）。

use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{bufferization, cf, memref};
use mlircontext::{At, Def, StaticSingleAssignment};

use super::{Alias, AliasingOperand, BufferAnalysis, Bufferize, Bufferizer, LayoutMap, Relation};
use crate::{BranchTable, BufferizeError};

/// 分支 op 给各后继传的操作数在 op 操作数里的（起点, 个数）：按后继顺序在操作数里依次往后找
fn forwarded_ranges(ssa: &StaticSingleAssignment<'_>, branch: &BranchTable, op: OpId) -> Vec<(usize, usize)> {
    let operands = ssa.op(op).operands();
    let mut from = 0;
    let mut out = Vec::new();
    for k in 0..ssa.op(op).successors().len() {
        let vs = branch.operands(ssa, op, k).unwrap_or_default();
        let n = vs.len();
        let start = (from..=operands.len().saturating_sub(n)).find(|&s| operands[s..s + n] == vs[..]).unwrap_or(from);
        out.push((start, n));
        from = start + n;
    }
    out
}

/// 块参数 `v` 的各个调用者操作数：前驱分支传给它的（分支 op, 操作数下标）（上游 `getCallerOpOperands`）
pub(super) fn caller_operands(ssa: &StaticSingleAssignment<'_>, branch: &BranchTable, v: ValueId) -> Vec<(OpId, usize)> {
    let Def::Arg(b, j) = ssa.value(v).def() else { return Vec::new() };
    let mut out = Vec::new();
    for u in ssa.block(b).preds() {
        let ranges = forwarded_ranges(ssa, branch, u.op);
        if let Some(&(start, n)) = ranges.get(u.index as usize)
            && (j as usize) < n
        {
            out.push((u.op, start + j as usize));
        }
    }
    out
}

/// 非入口块的块参数
pub(super) fn non_entry_arg(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> bool {
    let Def::Arg(b, _) = ssa.value(v).def() else { return false };
    ssa.block(b).parent().is_some_and(|r| ssa.region(r).blocks().first() != Some(&b))
}

/// 与块参数 `v` 可能等价的调用者操作数
pub(super) fn arg_aliasing_operands(a: &BufferAnalysis<'_, '_>, v: ValueId) -> Vec<AliasingOperand> {
    caller_operands(a.ssa(), a.branch(), v).into_iter().map(|(op, index)| AliasingOperand { op, index, relation: Relation::Equivalent, definite: false }).collect()
}

/// 块参数 `v` 的缓冲区类型：调用者操作数的缓冲区类型，不一致时取全动态布局（上游默认的 `reconcileBufferTypeMismatchFn`）
pub(super) fn arg_buffer_type(a: &BufferAnalysis<'_, '_>, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
    let ssa = a.ssa();
    let mut out: Option<Ty> = None;
    for (op, i) in caller_operands(ssa, a.branch(), v) {
        let x = ssa.op(op).operand(i);
        if stack.contains(&x) {
            continue;
        }
        let ty = ssa.value(x).ty();
        let caller = if BufferAnalysis::is_tensor(ty) { a.buffer_type_in(x, stack)? } else { ty.owned() };
        match &out {
            None => out = Some(caller),
            Some(t) if *t == caller => {}
            Some(t) => {
                let space = t.shaped().and_then(|s| s.memory_space()).map(Attribute::owned);
                out = Some(BufferAnalysis::memref_of(&BufferAnalysis::tensor_of(t), LayoutMap::FullyDynamic, space));
            }
        }
    }
    out.ok_or_else(|| BufferizeError::from("could not infer buffer type of block argument"))
}

impl<'s, 'a> Bufferizer<'_, 's, 'a> {
    /// 块 `blk` 的张量参数改成缓冲区类型（有使用时在块首 `to_tensor` 包回），前驱分支传来的张量改传 `to_buffer`
    /// （类型不同再 `memref.cast`）（上游 `bufferizeBlockSignature`）
    pub(super) fn bufferize_block_signature(&mut self, blk: mlircontext::BlockId) -> Result<(), BufferizeError> {
        let args = self.ssa().block(blk).args().to_vec();
        let mut types = Vec::with_capacity(args.len());
        for &v in &args {
            let ty = self.ssa().value(v).ty().owned();
            types.push(if BufferAnalysis::is_tensor(&ty) { self.buffer_type(v)? } else { ty });
        }
        for (&v, ty) in args.iter().zip(&types) {
            let tensor_id = self.ssa().value(v).ty();
            let tensor = self.ssa().value(v).ty().owned();
            if tensor == *ty {
                continue;
            }
            let uses: Vec<(OpId, usize)> = self.ssa().value(v).uses().iter().map(|u| (u.op, u.index as usize)).collect();
            let h1 = self.rw().ssa().cfg().interners().legacy_ty(&ty);
            self.rw().set_arg_type(v, h1);
            if uses.is_empty() {
                continue;
            }
            let t = self.rw().create_at(&bufferization::ToTensorOp { buffer: v, result: tensor_id, ..Default::default() }, At::Start(blk));
            let t = self.ssa().op(t).result(0);
            for (u, i) in uses {
                self.rw().set_operand(u, i, t);
            }
        }
        let preds: Vec<(OpId, usize)> = self.ssa().block(blk).preds().iter().map(|u| (u.op, u.index as usize)).collect();
        for (op, k) in preds {
            let branch = self.rw().behaviors().branch();
            let Some(vs) = branch.operands(self.ssa(), op, k) else {
                return Err(BufferizeError::from("cannot bufferize ops with block references that do not implement BranchOpInterface"));
            };
            let mut new = Vec::with_capacity(vs.len());
            for (&x, ty) in vs.iter().zip(&types) {
                if self.ssa().value(x).ty() == ty {
                    new.push(x);
                    continue;
                }
                let buf_ty = self.buffer_type(x)?;
                let at = match self.ssa().value(x).def() {
                    Def::Result(d, _) => At::After(d),
                    Def::Arg(b, _) => At::Start(b),
                    Def::Forward => return Err(BufferizeError::from("")),
                };
                let buffer_ty = self.rw().ssa().cfg().interners().legacy_ty(&buf_ty);
                let tb = self.rw().create_at(&bufferization::ToBufferOp { tensor: x, buffer: buffer_ty, ..Default::default() }, at);
                let mut y = self.ssa().op(tb).result(0);
                if buf_ty != *ty {
                    let dest_ty = self.rw().ssa().cfg().interners().legacy_ty(&ty);
                    let c = self.rw().create_at(&memref::CastOp { source: y, dest: dest_ty, ..Default::default() }, At::After(tb));
                    y = self.ssa().op(c).result(0);
                }
                new.push(y);
            }
            let branch = self.rw().behaviors().branch();
            if !self.rw().set_branch_operands(branch, op, k, new) {
                return Err(BufferizeError::from("改不了分支传给后继的操作数"));
            }
        }
        Ok(())
    }
}

/// 分支传给后继的操作数与后继块参数可能等价
fn branch_aliases(a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> Vec<Alias> {
    let ssa = a.ssa();
    let ranges = forwarded_ranges(ssa, a.branch(), op);
    let mut out = Vec::new();
    for (k, &(start, n)) in ranges.iter().enumerate() {
        if i < start || i >= start + n {
            continue;
        }
        let Some(&blk) = ssa.op(op).successors().get(k) else { continue };
        if let Some(&arg) = ssa.block(blk).args().get(i - start) {
            out.push(Alias { value: arg, relation: Relation::Equivalent, definite: false });
        }
    }
    out
}

impl<'a> Bufferize<'a> for cf::Br {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        branch_aliases(a, op, i)
    }

    /// 块签名改写时一并处理
    fn bufferize(&self, _: OpId, _: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        Ok(())
    }
}

impl<'a> Bufferize<'a> for cf::CondBr {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        branch_aliases(a, op, i)
    }

    fn bufferize(&self, _: OpId, _: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        Ok(())
    }
}
