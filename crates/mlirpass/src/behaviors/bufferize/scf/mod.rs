//! scf 方言的可缓冲化（上游 `SCF/Transforms/BufferizableOpInterfaceImpl.cpp`）。
//!
//! - `scf.for`：初值缓冲化后传进新循环，循环体里的迭代参数用 `to_tensor` 包回；结果与初值别名，迭代参数与
//!   yield 的值等价时等价。分析后要求各张量结果等价（`allow-return-allocs-from-loops` 时不要求）；插拷贝时，
//!   yield 的值与循环外的值别名的，改 yield 一份新分配。
//! - `scf.if`：两个分支的 yield 操作数都与结果可能别名；缓冲化时两边的缓冲区类型不同则取全动态布局。
//! - `scf.yield`：只读、必须原地；缓冲化时取缓冲区，按父 op 结果的缓冲区类型转换。
//! - `scf.forall`：共享输出读写、与结果等价；缓冲化成没有输出的循环，循环体里输出块参数换成输出缓冲区的
//!   `to_tensor`，结果换成输出缓冲区。至少两次迭代（界不是常量也算）时循环体重复且并行执行。
//! - `scf.forall.in_parallel`：没有张量，随 `tensor.parallel_insert_slice` 改写完。
//! - `scf.while` / `scf.condition`：见 `while_loop`。
//! - `scf.execute_region`：结果与唯一的 yield 的值等价；缓冲化时 region 整个挪到新 op，各块签名改成缓冲区类型。
//! - `scf.index_switch`：同 `scf.if`，各分支与默认分支 yield 的值都与结果可能别名。

mod execute_region;
mod for_loop;
mod forall;
mod loop_arg;
mod while_loop;

use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{OpId, RegionId, Ty, ValueId, Context};
use mlirformat::dialects::scf;
use mlircontext::Def;

use super::{Alias, AliasingOperand, BufferAnalysis, Bufferize, Bufferizer, Relation};
use loop_arg::LoopArg;

impl<'a> Bufferize<'a> for scf::If {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    /// 两个分支 yield 的对应操作数都与结果可能别名（等价但不一定）
    fn aliasing_operands(&self, _: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId) -> Vec<AliasingOperand> {
        let Def::Result(_, j) = a.ssa().value(v).def() else { return Vec::new() };
        let ssa = a.ssa();
        [self.then_region, self.else_region]
            .into_iter()
            .filter_map(|r| ssa.block(*ssa.region(r).blocks().first()?).last_op())
            .map(|y| AliasingOperand { op: y, index: j as usize, relation: Relation::Equivalent, definite: false })
            .collect()
    }

    /// 两个分支 yield 的值的缓冲区类型，不同时取全动态布局
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let Def::Result(_, j) = a.ssa().value(v).def() else { return Err(BufferizeError::from("'scf.if' 没有块参数")) };
        let ssa = a.ssa();
        let mut types = Vec::with_capacity(2);
        for r in [self.then_region, self.else_region] {
            let y = ssa.region(r).blocks().first().and_then(|&b| ssa.block(b).last_op()).ok_or_else(|| BufferizeError::from("'scf.if' 分支没有 yield"))?;
            let x = ssa.op(y).operands()[j as usize];
            types.push(LoopArg::yielded_type(ctx, a, x, stack)?);
        }
        if types[0] == types[1] {
            return Ok(types.swap_remove(0));
        }
        BufferAnalysis::reconcile(ctx, types[0], types[1]).ok_or_else(|| BufferizeError::from("incompatible buffer types on then/else branches"))
    }

    /// 建结果为缓冲区的新 `scf.if`，两个分支挪过去
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let results = b.ssa().op(op).results().to_vec();
        let mut types = Vec::with_capacity(results.len());
        for r in results {
            let ty = b.ssa().value(r).ty();
            types.push(if BufferAnalysis::is_tensor(ctx, ty) { b.buffer_type(ctx, r)? } else { ty });
        }
        let results_ty: Vec<Ty> = (&types).iter().map(|t| t).copied().collect();
        let new = b.rw().create(&scf::If { condition: self.condition, results: results_ty, ..Default::default() }, op);
        let (t, e) = (b.ssa().op(new).regions()[0], b.ssa().op(new).regions()[1]);
        b.rw().inline_region(self.then_region, t);
        b.rw().inline_region(self.else_region, e);
        let vs = b.ssa().op(new).results().to_vec();
        b.replace(ctx, op, &vs);
        Ok(())
    }
}

impl<'a> Bufferize<'a> for scf::YieldOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    /// 在 `scf.if` 里与对应结果可能别名，在 `scf.execute_region` 里等价
    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        let ssa = a.ssa();
        let Some(p) = ssa.op(op).parent_op() else { return Vec::new() };
        let Some(&value) = ssa.op(p).results().get(i) else { return Vec::new() };
        if ssa.op(p).is::<scf::If>() {
            alloc::vec![Alias { value, relation: Relation::Equivalent, definite: false }]
        } else if ssa.op(p).is::<scf::ExecuteRegion>() {
            alloc::vec![Alias::equivalent(value)]
        } else {
            Vec::new()
        }
    }

    /// 总是原地，免得在块里分配再 yield 出去
    fn must_in_place(&self, _: &Context, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    /// 张量换成缓冲区，按父 op 对应结果（`scf.while` 为 before 块参数）的缓冲区类型转换
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let Some(p) = b.ssa().op(op).parent_op() else { return Err(BufferizeError::from("unsupported scf::YieldOp parent")) };
        let parent = b.ssa().op(p);
        let (casts, while_) = (parent.is::<scf::For>() || parent.is::<scf::If>() || parent.is::<scf::IndexSwitch>(), parent.is::<scf::While>());
        if !casts && !while_ && !parent.is::<scf::ExecuteRegion>() {
            return Err(BufferizeError::from("unsupported scf::YieldOp parent"));
        }
        let mut results = Vec::with_capacity(self.results.len());
        for (j, &v) in self.results.iter().enumerate() {
            if !BufferAnalysis::is_tensor(ctx, b.ssa().value(v).ty()) {
                results.push(v);
                continue;
            }
            let mut buffer = b.buffer(ctx, v)?;
            let target = if casts {
                Some(b.ssa().op(p).results()[j])
            } else if while_ {
                let before = b.ssa().op(p).regions()[0];
                b.ssa().region(before).blocks().first().and_then(|&e| b.ssa().block(e).args().get(j).copied())
            } else {
                None
            };
            if let Some(t) = target {
                let ty = b.buffer_type(ctx, t)?;
                if b.ssa().value(buffer).ty() != ty {
                    buffer = b.cast(ty, buffer, op);
                }
            }
            results.push(buffer);
        }
        b.replace_with(ctx, op, &scf::YieldOp { results, ..Default::default() });
        Ok(())
    }
}

impl<'a> Bufferize<'a> for scf::IndexSwitch {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    /// 各分支、默认分支 yield 的对应值都与结果可能别名（等价但不一定）
    fn aliasing_operands(&self, _: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId) -> Vec<AliasingOperand> {
        let Def::Result(_, j) = a.ssa().value(v).def() else { return Vec::new() };
        let ssa = a.ssa();
        self.case_regions
            .iter()
            .chain(core::iter::once(&self.default_region))
            .filter_map(|&r| ssa.block(*ssa.region(r).blocks().first()?).last_op())
            .map(|y| AliasingOperand { op: y, index: j as usize, relation: Relation::Equivalent, definite: false })
            .collect()
    }

    /// 默认分支起，依次与各分支 yield 的值的缓冲区类型合并
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let Def::Result(_, j) = a.ssa().value(v).def() else { return Err(BufferizeError::from("'scf.index_switch' 没有块参数")) };
        let ssa = a.ssa();
        let yielded = |r: RegionId, stack: &mut Vec<ValueId>| {
            let y = ssa.region(r).blocks().first().and_then(|&blk| ssa.block(blk).last_op()).ok_or_else(|| BufferizeError::from("'scf.index_switch' 分支没有 yield"))?;
            LoopArg::yielded_type(ctx, a, ssa.op(y).operands()[j as usize], stack)
        };
        let mut ty = yielded(self.default_region, stack)?;
        for &r in &self.case_regions {
            let t = yielded(r, stack)?;
            if t != ty {
                ty = BufferAnalysis::reconcile(ctx, ty, t).ok_or_else(|| BufferizeError::from("incompatible buffer types on switch cases"))?;
            }
        }
        Ok(ty)
    }

    /// 建结果为缓冲区的新 `scf.index_switch`，各分支挪过去
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let results = b.ssa().op(op).results().to_vec();
        let mut types = Vec::with_capacity(results.len());
        for r in results {
            let ty = b.ssa().value(r).ty();
            types.push(if BufferAnalysis::is_tensor(ctx, ty) { b.buffer_type(ctx, r)? } else { ty });
        }
        let t = scf::IndexSwitch {
            arg: self.arg,
            cases: self.cases.clone(),
            results: types.iter().map(|t| t).copied().collect(),
            case_regions: alloc::vec![RegionId::default(); self.case_regions.len()],
            ..Default::default()
        };
        let new = b.rw().create(&t, op);
        let regions = b.ssa().op(new).regions().to_vec();
        // 新 op 的 region 次序：默认分支在前
        b.rw().inline_region(self.default_region, regions[0]);
        for (&src, &dst) in self.case_regions.iter().zip(&regions[1..]) {
            b.rw().inline_region(src, dst);
        }
        let vs = b.ssa().op(new).results().to_vec();
        b.replace(ctx, op, &vs);
        Ok(())
    }
}
