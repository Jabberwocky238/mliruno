//! `scf.forall` 与 `scf.forall.in_parallel` 的可缓冲化。

use mlirformat::Const;
use crate::BufferizeError;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, ValueId, Context};
use mlirformat::dialects::{bufferization, scf};
use mlircontext::{At, Def, StaticSingleAssignment};

use crate::behaviors::bufferize::{Alias, BufferAnalysis, Bufferize, Bufferizer, Slice};

/// `scf.forall` 的查询
struct Forall<'f> {
    f: &'f scf::ForallOp,
}

impl Forall<'_> {
    /// 归纳变量个数
    fn rank(&self, ctx: &Context) -> usize {
        Const::ints_of(ctx, self.f.static_upper_bound).map_or(0, |v| v.len())
    }

    /// 输出前的操作数个数（下界、上界、步长的动态值）
    fn outputs_at(&self) -> usize {
        self.f.dynamic_lower_bound.len() + self.f.dynamic_upper_bound.len() + self.f.dynamic_step.len()
    }

    /// 至少迭代两次，或界不是常量（上游 `isRepetitiveRegion`）
    fn repetitive(&self, ssa: &StaticSingleAssignment<'_>) -> bool {
        let ctx = ssa.ctx();
        let lb = Slice::mixed(ctx, self.f.static_lower_bound, &self.f.dynamic_lower_bound);
        let ub = Slice::mixed(ctx, self.f.static_upper_bound, &self.f.dynamic_upper_bound);
        let step = Slice::mixed(ctx, self.f.static_step, &self.f.dynamic_step);
        lb.into_iter().zip(ub).zip(step).any(|((l, u), s)| match (Slice::constant(ssa, l), Slice::constant(ssa, u), Slice::constant(ssa, s)) {
            (Some(l), Some(u), Some(s)) => l + s < u,
            _ => true,
        })
    }
}

impl<'a> Bufferize<'a> for scf::ForallOp {
    /// 共享输出都算读（整个被覆盖的情形不细分）
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    /// 输出与对应结果等价
    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        let Some(k) = i.checked_sub(Forall { f: self }.outputs_at()) else { return Vec::new() };
        a.ssa().op(op).results().get(k).map(|&r| alloc::vec![Alias::equivalent(r)]).unwrap_or_default()
    }

    fn writable(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        true
    }

    /// 输出块参数与结果都取对应输出的类型
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let k = match a.ssa().value(v).def() {
            Def::Result(_, j) => j as usize,
            Def::Arg(_, k) => (k as usize).checked_sub(Forall { f: self }.rank(ctx)).ok_or_else(|| BufferizeError::from("'scf.forall' 的归纳变量不是张量"))?,
            Def::Forward(_) => return Err(BufferizeError::from("值还没有定义")),
        };
        let out = *self.outputs.get(k).ok_or_else(|| BufferizeError::from("'scf.forall' 没有对应的输出"))?;
        a.buffer_type_in(ctx, out, stack)
    }

    fn repetitive(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        Forall { f: self }.repetitive(a.ssa())
    }

    fn parallel(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        Forall { f: self }.repetitive(a.ssa())
    }

    /// 输出换成缓冲区，循环体里输出块参数换成它们的 `to_tensor`；建没有输出的新循环，循环体挪过去
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let mut buffers = Vec::with_capacity(self.outputs.len());
        for &v in &self.outputs {
            buffers.push(b.buffer(ctx, v)?);
        }
        let rank = Forall { f: self }.rank(ctx);
        let Some(&body) = b.ssa().region(self.region).blocks().first() else { return Err(BufferizeError::from("'scf.forall' 没有循环体")) };
        let args = b.ssa().block(body).args().to_vec();
        let mut at = At::Start(body);
        for (&v, &buffer) in args.iter().skip(rank).zip(&buffers) {
            let tensor = b.ssa().value(v).ty();
            let t = b.rw().create_at(&bufferization::ToTensorOp { buffer, result: tensor, ..Default::default() }, at);
            at = At::After(t);
            let t = b.ssa().op(t).results()[0];
            b.rw().replace_all_uses(v, t);
        }
        let new = b.rw().create(&scf::ForallOp { outputs: Vec::new(), results: Vec::new(), region: Default::default(), ..self.clone() }, op);
        let dst = b.ssa().op(new).regions()[0];
        b.rw().inline_region(self.region, dst);
        let drop: Vec<usize> = (rank..args.len()).collect();
        b.rw().erase_block_args(body, &drop);
        b.replace(ctx, op, &buffers);
        Ok(())
    }
}

impl<'a> Bufferize<'a> for scf::InParallelOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    /// 没有张量，不会被要求改写
    fn bufferize(&self, _: OpId, _: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        Err(BufferizeError::from("op does not have any tensor OpOperands / OpResults"))
    }
}
