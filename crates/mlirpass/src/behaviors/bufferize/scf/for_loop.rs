//! `scf.for` 的可缓冲化。

use crate::BufferizeError;
use alloc::format;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, ValueId, Context};
use mlirformat::dialects::{bufferization, scf};
use mlircontext::{At, Def, StaticSingleAssignment};

use crate::behaviors::bufferize::{Alias, BufferAnalysis, Bufferize, Bufferizer, Relation, Slice, SliceDim, TensorCopies};
use super::LoopArg;

/// `scf.for` 的循环体查询；`j` 是迭代参数（结果）的序号
struct ForLoop<'f> {
    f: &'f scf::For,
}

impl ForLoop<'_> {
    /// 第 `j` 个迭代参数（循环体入口块的第 `j + 1` 个参数）
    fn iter_arg(&self, ssa: &StaticSingleAssignment<'_>, j: usize) -> Option<ValueId> {
        let &b = ssa.region(self.f.region).blocks().first()?;
        ssa.block(b).args().get(j + 1).copied()
    }

    /// 循环体的 `scf.yield`
    fn yield_op(&self, ssa: &StaticSingleAssignment<'_>) -> Option<OpId> {
        let &b = ssa.region(self.f.region).blocks().first()?;
        ssa.block(b).last_op()
    }

    /// yield 的第 `j` 个值
    fn yielded(&self, ssa: &StaticSingleAssignment<'_>, j: usize) -> Option<ValueId> {
        ssa.op(self.yield_op(ssa)?).operands().get(j).copied()
    }

    /// 可能一次也不迭代：上下界不都是常量，或上界不大于下界
    fn may_have_zero_iterations(&self, ssa: &StaticSingleAssignment<'_>) -> bool {
        match (Slice::constant(ssa, SliceDim::Value(self.f.lower_bound)), Slice::constant(ssa, SliceDim::Value(self.f.upper_bound))) {
            (Some(lb), Some(ub)) => ub <= lb,
            _ => true,
        }
    }

    /// 第 `j` 个迭代参数与 yield 的值等价（上游 `bufferRelation`）
    fn relation(&self, a: &BufferAnalysis<'_, '_>, j: usize) -> Relation {
        let ssa = a.ssa();
        match (self.iter_arg(ssa, j), self.yielded(ssa, j)) {
            (Some(x), Some(y)) if a.equivalent(x, y) => Relation::Equivalent,
            _ => Relation::Unknown,
        }
    }

    /// 迭代参数的缓冲区类型：按初值与 yield 的值
    fn iter_arg_type(&self, ctx: &Context, a: &BufferAnalysis<'_, '_>, j: usize, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let ssa = a.ssa();
        let arg = self.iter_arg(ssa, j).ok_or_else(|| BufferizeError::from("'scf.for' 没有迭代参数"))?;
        let yielded = self.yielded(ssa, j).ok_or_else(|| BufferizeError::from("'scf.for' 没有 yield"))?;
        LoopArg { arg, init: self.f.init_args[j], yielded }.buffer_type(ctx, a, stack)
    }

    /// `v` 除了 `except` 以外不与循环外的值别名：别名都定义在循环体里（块参数要在更里层）（上游 `doesNotAliasExternalValue`）
    fn internal(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId, except: ValueId) -> bool {
        let Some(s) = a.state() else { return false };
        let ssa = a.ssa();
        s.aliases_of(v).into_iter().filter(|&x| x != except).all(|x| match ssa.value(x).def() {
            Def::Arg(b, _) => ssa.block(b).parent_op().is_some_and(|p| p != op && ssa.op(p).ancestors().any(|q| q == op)),
            Def::Result(o, _) => ssa.op(o).ancestors().any(|q| q == op),
            Def::Forward(_) => false,
        })
    }
}

impl<'a> Bufferize<'a> for scf::For {
    /// 可能不迭代时结果就是初值，算读；否则看迭代参数读不读
    fn reads(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        let ctx = a.ssa().ctx();
        let l = ForLoop { f: self };
        if l.may_have_zero_iterations(a.ssa()) {
            return true;
        }
        i.checked_sub(3).and_then(|j| l.iter_arg(a.ssa(), j)).is_some_and(|v| a.value_read(ctx, v))
    }

    /// 张量迭代参数总算写
    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    /// 初值与对应结果别名；迭代参数与 yield 的值等价时一定等价
    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        let Some(j) = i.checked_sub(3) else { return Vec::new() };
        let relation = ForLoop { f: self }.relation(a, j);
        let value = a.ssa().op(op).results()[j];
        alloc::vec![Alias { value, relation, definite: relation == Relation::Equivalent }]
    }

    /// 迭代参数从里面看总是可写：要么初值原地，要么初值已换成新分配
    fn writable(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        true
    }

    /// 结果取对应迭代参数的类型；迭代参数按初值与 yield 的值求
    fn buffer_type(&self, ctx: &Context, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Ty, BufferizeError> {
        let l = ForLoop { f: self };
        match a.ssa().value(v).def() {
            Def::Result(_, j) => {
                let arg = l.iter_arg(a.ssa(), j as usize).ok_or_else(|| BufferizeError::from("'scf.for' 没有迭代参数"))?;
                a.buffer_type_in(ctx, arg, stack)
            }
            Def::Arg(_, k) if k > 0 => l.iter_arg_type(ctx, a, k as usize - 1, stack),
            _ => Err(BufferizeError::from("'scf.for' 的归纳变量不是张量")),
        }
    }

    /// 各张量结果必须与初值等价，否则循环每次要返回新分配（上游 `verifyAnalysis`）
    fn verify_analysis(&self, a: &BufferAnalysis<'_, 'a>, op: OpId) -> Result<(), BufferizeError> {
        let ctx = a.ssa().ctx();
        if a.options().allow_return_allocs_from_loops {
            return Ok(());
        }
        let l = ForLoop { f: self };
        for (j, &r) in a.ssa().op(op).results().iter().enumerate() {
            if BufferAnalysis::is_tensor(ctx, a.ssa().value(r).ty()) && l.relation(a, j) != Relation::Equivalent {
                return Err(BufferizeError::from(format!("Yield operand #{j} is not equivalent to the corresponding iter bbArg")));
            }
        }
        Ok(())
    }

    /// 先默认插拷贝；再在 yield 的张量与循环外的值（对应迭代参数除外）可能别名时，改 yield 一份新分配的拷贝
    fn resolve_conflicts(&self, ctx: &Context, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        TensorCopies::new(b).resolve(ctx, op)?;
        if b.options().copy_before_write {
            return Ok(());
        }
        let l = ForLoop { f: self };
        let Some(y) = l.yield_op(b.ssa()) else { return Ok(()) };
        let n = b.ssa().op(y).operands().len();
        for j in 0..n {
            let (v, copy) = {
                let a = b.analysis();
                let v = a.ssa().op(y).operands()[j];
                let tensor = self.init_args.get(j).is_some_and(|&x| BufferAnalysis::is_tensor(ctx, a.ssa().value(x).ty()));
                let Some(arg) = l.iter_arg(a.ssa(), j) else { continue };
                (v, tensor && !l.internal(&a, op, v, arg))
            };
            if copy {
                let new = b.allocate_tensor(ctx, v, true, y)?;
                b.rw().set_operand(y, j, new);
            }
        }
        Ok(())
    }

    /// 初值换成缓冲区（按结果的缓冲区类型转换），建在缓冲区上迭代的新循环，循环体挪过去，迭代参数用 `to_tensor` 包回
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), BufferizeError> {
        let ctx = b.rw().ctx();
        let results = b.ssa().op(op).results().to_vec();
        let mut init_args = Vec::with_capacity(self.init_args.len());
        let mut types = Vec::with_capacity(results.len());
        for (&v, &r) in self.init_args.iter().zip(&results) {
            if !BufferAnalysis::is_tensor(ctx, b.ssa().value(r).ty()) {
                init_args.push(v);
                types.push(b.ssa().value(r).ty());
                continue;
            }
            let buffer = b.buffer(ctx, v)?;
            let ty = b.buffer_type(ctx, r)?;
            init_args.push(if b.ssa().value(buffer).ty() == ty { buffer } else { b.cast(ty.clone(), buffer, op) });
            types.push(ty);
        }
        let results_ty: Vec<Ty> = (&types).iter().map(|t| t).copied().collect();
        let new = b.rw().create(&scf::For { init_args, results: results_ty, region: Default::default(), ..self.clone() }, op);
        let dst = b.ssa().op(new).regions()[0];
        b.rw().inline_region(self.region, dst);
        let Some(&body) = b.ssa().region(dst).blocks().first() else { return Err(BufferizeError::from("'scf.for' 没有循环体")) };
        let args = b.ssa().block(body).args().to_vec();
        let mut at = At::Start(body);
        for (j, ty) in types.into_iter().enumerate() {
            let Some(&v) = args.get(j + 1) else { break };
            let tensor_id = b.ssa().value(v).ty();
            let tensor = b.ssa().value(v).ty();
            if !BufferAnalysis::is_tensor(ctx, tensor) {
                continue;
            }
            let uses: Vec<(OpId, usize)> = b.ssa().value(v).uses().iter().map(|u| (u.op, u.index as usize)).collect();
            let h1 = ty;
            b.rw().set_arg_type(v, h1);
            let t = b.rw().create_at(&bufferization::ToTensorOp { buffer: v, result: tensor_id, ..Default::default() }, at);
            at = At::After(t);
            let t = b.ssa().op(t).results()[0];
            for (u, i) in uses {
                b.rw().set_operand(u, i, t);
            }
        }
        let vs = b.ssa().op(new).results().to_vec();
        b.replace(ctx, op, &vs);
        Ok(())
    }
}
