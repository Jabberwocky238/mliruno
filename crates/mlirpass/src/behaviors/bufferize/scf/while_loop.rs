//! `scf.while` 与 `scf.condition` 的可缓冲化。
//!
//! - `scf.while`：初值读写；第 `j` 个初值与第 `j` 个结果（类型相同时）别名，before 块参数与 `scf.condition`
//!   送出的值、after 块参数与 yield 的值都等价时等价。before 块参数的类型按初值与 yield 的值求，after 块参数与
//!   结果的类型按 `scf.condition` 送出的值求。插拷贝时，两边不都等价的 `scf.condition` 参数改成新分配。
//! - `scf.condition`：只读、必须原地；缓冲化时按 after 块参数的缓冲区类型转换。

use crate::BufferizeError;
use alloc::format;
use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, Ty, ValueId, Context};
use mlirformat::dialects::{bufferization, scf};
use mlircontext::{At, Def, StaticSingleAssignment};

use crate::behaviors::bufferize::{Alias, BufferAnalysis, Bufferize, Bufferizer, Relation, TensorCopies};
use super::LoopArg;

/// `scf.while` 的两个块与终结符
struct WhileLoop {
    before: BlockId,
    after: BlockId,
    /// before 块末尾的 `scf.condition`
    condition: OpId,
    /// after 块末尾的 `scf.yield`
    yield_: OpId,
}

impl WhileLoop {
    fn new(ssa: &StaticSingleAssignment<'_>, w: &scf::While) -> Option<Self> {
        let &before = ssa.region(w.before).blocks().first()?;
        let &after = ssa.region(w.after).blocks().first()?;
        Some(Self { before, after, condition: ssa.block(before).last_op()?, yield_: ssa.block(after).last_op()? })
    }

    /// `scf.condition` 送出的第 `j` 个值（操作数 0 是条件）
    fn condition_arg(&self, ssa: &StaticSingleAssignment<'_>, j: usize) -> Option<ValueId> {
        ssa.op(self.condition).operands().get(j + 1).copied()
    }

    fn yielded(&self, ssa: &StaticSingleAssignment<'_>, j: usize) -> Option<ValueId> {
        ssa.op(self.yield_).operands().get(j).copied()
    }

    /// 第 `j` 个 before 块参数与 condition 送出的值等价、第 `j` 个 after 块参数与 yield 的值等价
    /// （上游 `getEquivalentBuffers` 两边都含 `j`）
    fn equivalent(&self, ctx: &Context, a: &BufferAnalysis<'_, '_>, j: usize) -> (bool, bool) {
        let ssa = a.ssa();
        let pair = |args: &[ValueId], v: Option<ValueId>| match (args.get(j), v) {
            (Some(&x), Some(y)) => BufferAnalysis::is_tensor(ctx, ssa.value(x).ty()) && BufferAnalysis::is_tensor(ctx, ssa.value(y).ty()) && a.equivalent(x, y),
            _ => false,
        };
        (pair(ssa.block(self.before).args(), self.condition_arg(ssa, j)), pair(ssa.block(self.after).args(), self.yielded(ssa, j)))
    }

    /// 结果 `j` 与初值的关系（上游 `bufferRelation`）
    fn relation(&self, a: &BufferAnalysis<'_, '_>, op: OpId, j: usize) -> Relation {
        let ssa = a.ssa();
        let (Some(&arg), Some(&r)) = (ssa.block(self.before).args().get(j), ssa.op(op).results().get(j)) else { return Relation::Unknown };
        if ssa.value(r).ty() != ssa.value(arg).ty() {
            return Relation::Unknown;
        }
        let eq = |x: ValueId, y: Option<ValueId>| y.is_some_and(|y| a.equivalent(x, y));
        let after = ssa.block(self.after).args().get(j).copied();
        if eq(arg, self.condition_arg(ssa, j)) && after.is_some_and(|x| eq(x, self.yielded(ssa, j))) { Relation::Equivalent } else { Relation::Unknown }
    }

    /// 把块 `blk` 的张量参数改成 `types` 里的缓冲区类型，块开头依次用 `to_tensor` 包回
    fn retype_args(ctx: &Context, b: &mut Bufferizer<'_, '_, '_>, blk: BlockId, types: &[Ty]) {
        let args = b.ssa().block(blk).args().to_vec();
        let mut at = At::Start(blk);
        for (&v, ty) in args.iter().zip(types) {
            let tensor_id = b.ssa().value(v).ty();
            let tensor = b.ssa().value(v).ty();
            if !BufferAnalysis::is_tensor(ctx, tensor) {
                continue;
            }
            let uses: Vec<(OpId, usize)> = b.ssa().value(v).uses().iter().map(|u| (u.op, u.index as usize)).collect();
            let h1 = ty;
            b.rw().set_arg_type(v, *h1);
            let t = b.rw().create_at(&bufferization::ToTensorOp { buffer: v, result: tensor_id, ..Default::default() }, at);
            at = At::After(t);
            let t = b.ssa().op(t).results()[0];
            for (u, i) in uses {
                b.rw().set_operand(u, i, t);
            }
        }
    }
}

impl<'a> Bufferize<'a> for scf::While {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    /// 与同序号、同类型的结果别名；等价时一定等价
    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        let ssa = a.ssa();
        let Some(&value) = ssa.op(op).results().get(i) else { return Vec::new() };
        if ssa.value(ssa.op(op).operands()[i]).ty() != ssa.value(value).ty() {
            return Vec::new();
        }
        let Some(w) = WhileLoop::new(ssa, self) else { return Vec::new() };
        let relation = w.relation(a, op, i);
        alloc::vec![Alias { value, relation, definite: relation == Relation::Equivalent }]
    }

    fn writable(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        true
    }

    /// before 块参数按初值与 yield 的值；after 块参数与结果按 `scf.condition` 送出的值
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let ssa = a.ssa();
        let w = WhileLoop::new(ssa, self).ok_or_else(|| BufferizeError::from("'scf.while' 缺块或终结符"))?;
        let j = match ssa.value(v).def() {
            Def::Arg(blk, k) if blk == w.before => {
                let yielded = w.yielded(ssa, k as usize).ok_or_else(|| BufferizeError::from("'scf.while' 的 yield 缺值"))?;
                return LoopArg { arg: v, init: self.inits[k as usize], yielded }.buffer_type(ctx, a, stack);
            }
            Def::Arg(_, k) | Def::Result(_, k) => k as usize,
            Def::Forward(_) => return Err(BufferizeError::from("值还没有定义")),
        };
        let c = w.condition_arg(ssa, j).ok_or_else(|| BufferizeError::from("'scf.condition' 缺值"))?;
        LoopArg::yielded_type(ctx, a, c, stack)
    }

    /// 各张量 `scf.condition` 参数、yield 的值要与对应块参数等价（`allow-return-allocs-from-loops` 时不要求）
    fn verify_analysis(&self, a: &BufferAnalysis<'_, 'a>, _: OpId) -> Result<(), BufferizeError> {
        let ctx = a.ssa().ctx();
        if a.options().allow_return_allocs_from_loops {
            return Ok(());
        }
        let ssa = a.ssa();
        let Some(w) = WhileLoop::new(ssa, self) else { return Ok(()) };
        let check = |blk: BlockId, vals: &[ValueId], what: &str| {
            for (j, &v) in vals.iter().enumerate() {
                if !BufferAnalysis::is_tensor(ctx, ssa.value(v).ty()) {
                    continue;
                }
                if ssa.block(blk).args().get(j).is_none_or(|&x| !a.equivalent(v, x)) {
                    return Err(BufferizeError::from(format!("{what} #{j} is not equivalent to the corresponding iter bbArg")));
                }
            }
            Ok(())
        };
        check(w.before, &ssa.op(w.condition).operands()[1..], "Condition arg")?;
        check(w.after, ssa.op(w.yield_).operands(), "Yield operand")
    }

    /// 先默认插拷贝；再把两边不都等价的张量 `scf.condition` 参数换成新分配的拷贝
    fn resolve_conflicts(&self, ctx: &Context, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        TensorCopies::new(b).resolve(ctx, op)?;
        if b.options().copy_before_write {
            return Ok(());
        }
        let Some(w) = WhileLoop::new(b.ssa(), self) else { return Ok(()) };
        let n = b.ssa().op(w.condition).operands().len() - 1;
        for j in 0..n {
            let (v, copy) = {
                let a = b.analysis();
                let v = a.ssa().op(w.condition).operands()[j + 1];
                (v, BufferAnalysis::is_tensor(ctx, a.ssa().value(v).ty()) && w.equivalent(ctx, &a, j) != (true, true))
            };
            if copy {
                let new = b.allocate_tensor(ctx, v, true, w.condition)?;
                b.rw().set_operand(w.condition, j + 1, new);
            }
        }
        Ok(())
    }

    /// 初值换成缓冲区（按 before 块参数的类型转换），建在缓冲区上迭代的新循环，两个块挪过去，块参数用 `to_tensor` 包回
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let w = WhileLoop::new(b.ssa(), self).ok_or_else(|| BufferizeError::from("'scf.while' 缺块或终结符"))?;
        let before_args = b.ssa().block(w.before).args().to_vec();
        let after_args = b.ssa().block(w.after).args().to_vec();
        let mut inits = Vec::with_capacity(self.inits.len());
        for (&v, &arg) in self.inits.iter().zip(&before_args) {
            if !BufferAnalysis::is_tensor(ctx, b.ssa().value(arg).ty()) {
                inits.push(v);
                continue;
            }
            let buffer = if BufferAnalysis::is_tensor(ctx, b.ssa().value(v).ty()) { b.buffer(ctx, v)? } else { v };
            let ty = b.buffer_type(ctx, arg)?;
            inits.push(if b.ssa().value(buffer).ty() == ty { buffer } else { b.cast(ty, buffer, op) });
        }
        let before_types: Vec<Ty> = inits.iter().map(|&v| b.ssa().value(v).ty()).collect();
        let mut after_types = Vec::with_capacity(after_args.len());
        for &v in &after_args {
            let ty = b.ssa().value(v).ty();
            after_types.push(if BufferAnalysis::is_tensor(ctx, ty) { b.buffer_type(ctx, v)? } else { ty });
        }
        let results_ty: Vec<Ty> = (&after_types).iter().map(|t| t).copied().collect();
        let new = b.rw().create(&scf::While { inits, results: results_ty, ..Default::default() }, op);
        let (nb, na) = (b.ssa().op(new).regions()[0], b.ssa().op(new).regions()[1]);
        b.rw().inline_region(self.before, nb);
        b.rw().inline_region(self.after, na);
        WhileLoop::retype_args(ctx, b, w.before, &before_types);
        WhileLoop::retype_args(ctx, b, w.after, &after_types);
        let vs = b.ssa().op(new).results().to_vec();
        b.replace(ctx, op, &vs);
        Ok(())
    }
}

impl<'a> Bufferize<'a> for scf::ConditionOp {
    fn reads(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        false
    }

    fn aliases(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> Vec<Alias> {
        Vec::new()
    }

    /// 总是原地，免得在块里分配再送出去
    fn must_in_place(&self, _: &Context, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    /// 张量换成缓冲区，按对应 after 块参数的缓冲区类型转换
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let w = b.ssa().op(op).parent_op().ok_or_else(|| BufferizeError::from("'scf.condition' 不在 scf.while 里"))?;
        let after = b.ssa().op(w).regions()[1];
        let after_args = b.ssa().region(after).blocks().first().map(|&blk| b.ssa().block(blk).args().to_vec()).unwrap_or_default();
        let mut args = Vec::with_capacity(self.args.len());
        for (j, &v) in self.args.iter().enumerate() {
            if !BufferAnalysis::is_tensor(ctx, b.ssa().value(v).ty()) {
                args.push(v);
                continue;
            }
            let mut buffer = b.buffer(ctx, v)?;
            let target = *after_args.get(j).ok_or_else(|| BufferizeError::from("'scf.condition' 的值多于 after 块参数"))?;
            let ty = b.buffer_type(ctx, target)?;
            if b.ssa().value(buffer).ty() != ty {
                buffer = b.cast(ty, buffer, op);
            }
            args.push(buffer);
        }
        b.replace_with(ctx, op, &scf::ConditionOp { condition: self.condition, args, ..Default::default() });
        Ok(())
    }
}
