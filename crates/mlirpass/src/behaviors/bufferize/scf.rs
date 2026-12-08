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

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{MemRefType, OpId, Type, ValueId};
use mlirformat::dialects::{bufferization, scf};
use mlirformat::{At, Def, SsaCfg};

use super::{Alias, AliasingOperand, BufferAnalysis, Bufferize, Bufferizer, Relation, Slice, SliceDim, TensorCopies};

/// `scf.for` 的循环体查询；`j` 是迭代参数（结果）的序号
struct ForLoop<'f> {
    f: &'f scf::For,
}

impl ForLoop<'_> {
    /// 第 `j` 个迭代参数（循环体入口块的第 `j + 1` 个参数）
    fn iter_arg(&self, ssa: &SsaCfg<'_>, j: usize) -> Option<ValueId> {
        let &b = ssa.region(self.f.region).blocks().first()?;
        ssa.block(b).args().get(j + 1).copied()
    }

    /// 循环体的 `scf.yield`
    fn yield_op(&self, ssa: &SsaCfg<'_>) -> Option<OpId> {
        let &b = ssa.region(self.f.region).blocks().first()?;
        ssa.block(b).last_op()
    }

    /// yield 的第 `j` 个值
    fn yielded(&self, ssa: &SsaCfg<'_>, j: usize) -> Option<ValueId> {
        ssa.op(self.yield_op(ssa)?).operands().get(j).copied()
    }

    /// 可能一次也不迭代：上下界不都是常量，或上界不大于下界
    fn may_have_zero_iterations(&self, ssa: &SsaCfg<'_>) -> bool {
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

    /// 迭代参数的缓冲区类型：初值与 yield 的值的缓冲区类型，不同时取全动态布局（上游 `computeLoopRegionIterArgBufferType`）
    fn iter_arg_type(&self, a: &BufferAnalysis<'_, '_>, j: usize, stack: &mut Vec<ValueId>) -> Result<Type<'static>, String> {
        let ssa = a.ssa();
        let init = a.buffer_type_in(self.f.init_args[j], stack)?;
        let arg = self.iter_arg(ssa, j).ok_or_else(|| String::from("'scf.for' 没有迭代参数"))?;
        // 迭代参数已经在求了两次：取初值的类型，免得绕圈
        if stack.iter().filter(|&&v| v == arg).count() >= 2 {
            return Ok(init);
        }
        let y = self.yielded(ssa, j).ok_or_else(|| String::from("'scf.for' 没有 yield"))?;
        let yt = ssa.value(y).ty();
        let yielded = if MemRefType::try_from(yt).is_ok() { yt.owned() } else { a.buffer_type_in(y, stack)? };
        if init == yielded {
            return Ok(yielded);
        }
        BufferAnalysis::reconcile(&init, &yielded).ok_or_else(|| String::from("init_arg and yielded value bufferize to incompatible buffer types"))
    }

    /// `v` 除了 `except` 以外不与循环外的值别名：别名都定义在循环体里（块参数要在更里层）（上游 `doesNotAliasExternalValue`）
    fn internal(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId, except: ValueId) -> bool {
        let Some(s) = a.state() else { return false };
        let ssa = a.ssa();
        s.aliases_of(v).into_iter().filter(|&x| x != except).all(|x| match ssa.value(x).def() {
            Def::Arg(b, _) => ssa.block(b).parent_op().is_some_and(|p| p != op && ssa.op(p).ancestors().any(|q| q == op)),
            Def::Result(o, _) => ssa.op(o).ancestors().any(|q| q == op),
            Def::Forward => false,
        })
    }
}

impl<'a> Bufferize<'a> for scf::For {
    /// 可能不迭代时结果就是初值，算读；否则看迭代参数读不读
    fn reads(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, i: usize) -> bool {
        let l = ForLoop { f: self };
        if l.may_have_zero_iterations(a.ssa()) {
            return true;
        }
        i.checked_sub(3).and_then(|j| l.iter_arg(a.ssa(), j)).is_some_and(|v| a.value_read(v))
    }

    /// 张量迭代参数总算写
    fn writes(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    /// 初值与对应结果别名；迭代参数与 yield 的值等价时一定等价
    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias> {
        let Some(j) = i.checked_sub(3) else { return Vec::new() };
        let relation = ForLoop { f: self }.relation(a, j);
        let value = a.ssa().op(op).result(j);
        alloc::vec![Alias { value, relation, definite: relation == Relation::Equivalent }]
    }

    /// 迭代参数从里面看总是可写：要么初值原地，要么初值已换成新分配
    fn writable(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: ValueId) -> bool {
        true
    }

    /// 结果取对应迭代参数的类型；迭代参数按初值与 yield 的值求
    fn buffer_type(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'static>, String> {
        let l = ForLoop { f: self };
        match a.ssa().value(v).def() {
            Def::Result(_, j) => {
                let arg = l.iter_arg(a.ssa(), j as usize).ok_or_else(|| String::from("'scf.for' 没有迭代参数"))?;
                a.buffer_type_in(arg, stack)
            }
            Def::Arg(_, k) if k > 0 => l.iter_arg_type(a, k as usize - 1, stack),
            _ => Err(String::from("'scf.for' 的归纳变量不是张量")),
        }
    }

    /// 各张量结果必须与初值等价，否则循环每次要返回新分配（上游 `verifyAnalysis`）
    fn verify_analysis(&self, a: &BufferAnalysis<'_, 'a>, op: OpId) -> Result<(), String> {
        if a.options().allow_return_allocs_from_loops {
            return Ok(());
        }
        let l = ForLoop { f: self };
        for (j, &r) in a.ssa().op(op).results().iter().enumerate() {
            if BufferAnalysis::is_tensor(a.ssa().value(r).ty()) && l.relation(a, j) != Relation::Equivalent {
                return Err(format!("Yield operand #{j} is not equivalent to the corresponding iter bbArg"));
            }
        }
        Ok(())
    }

    /// 先默认插拷贝；再在 yield 的张量与循环外的值（对应迭代参数除外）可能别名时，改 yield 一份新分配的拷贝
    fn resolve_conflicts(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        TensorCopies::new(b).resolve(op)?;
        if b.options().copy_before_write {
            return Ok(());
        }
        let l = ForLoop { f: self };
        let Some(y) = l.yield_op(b.ssa()) else { return Ok(()) };
        let n = b.ssa().op(y).operands().len();
        for j in 0..n {
            let (v, copy) = {
                let a = b.analysis();
                let v = a.ssa().op(y).operand(j);
                let tensor = self.init_args.get(j).is_some_and(|&x| BufferAnalysis::is_tensor(a.ssa().value(x).ty()));
                let Some(arg) = l.iter_arg(a.ssa(), j) else { continue };
                (v, tensor && !l.internal(&a, op, v, arg))
            };
            if copy {
                let new = b.allocate_tensor(v, true, y)?;
                b.rw().set_operand(y, j, new);
            }
        }
        Ok(())
    }

    /// 初值换成缓冲区（按结果的缓冲区类型转换），建在缓冲区上迭代的新循环，循环体挪过去，迭代参数用 `to_tensor` 包回
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        let results = b.ssa().op(op).results().to_vec();
        let mut init_args = Vec::with_capacity(self.init_args.len());
        let mut types = Vec::with_capacity(results.len());
        for (&v, &r) in self.init_args.iter().zip(&results) {
            if !BufferAnalysis::is_tensor(b.ssa().value(r).ty()) {
                init_args.push(v);
                types.push(b.ssa().value(r).ty().owned());
                continue;
            }
            let buffer = b.buffer(v)?;
            let ty = b.buffer_type(r)?;
            init_args.push(if b.ssa().value(buffer).ty() == &ty { buffer } else { b.cast(ty.clone(), buffer, op) });
            types.push(ty);
        }
        let new = b.rw().create(&scf::For { init_args, results: types.clone(), region: Default::default(), ..self.clone() }, op);
        let dst = b.ssa().op(new).region(0);
        b.rw().inline_region(self.region, dst);
        let Some(&body) = b.ssa().region(dst).blocks().first() else { return Err(String::from("'scf.for' 没有循环体")) };
        let args = b.ssa().block(body).args().to_vec();
        let mut at = At::Start(body);
        for (j, ty) in types.into_iter().enumerate() {
            let Some(&v) = args.get(j + 1) else { break };
            let tensor = b.ssa().value(v).ty().owned();
            if !BufferAnalysis::is_tensor(&tensor) {
                continue;
            }
            let uses: Vec<(OpId, usize)> = b.ssa().value(v).uses().iter().map(|u| (u.op, u.index as usize)).collect();
            b.rw().set_arg_type(v, ty);
            let t = b.rw().create_at(&bufferization::ToTensorOp { buffer: v, result: tensor, ..Default::default() }, at);
            at = At::After(t);
            let t = b.ssa().op(t).result(0);
            for (u, i) in uses {
                b.rw().set_operand(u, i, t);
            }
        }
        let vs = b.ssa().op(new).results().to_vec();
        b.replace(op, &vs);
        Ok(())
    }
}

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
    fn aliasing_operands(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId) -> Vec<AliasingOperand> {
        let Def::Result(_, j) = a.ssa().value(v).def() else { return Vec::new() };
        let ssa = a.ssa();
        [self.then_region, self.else_region]
            .into_iter()
            .filter_map(|r| ssa.block(*ssa.region(r).blocks().first()?).last_op())
            .map(|y| AliasingOperand { op: y, index: j as usize, relation: Relation::Equivalent, definite: false })
            .collect()
    }

    /// 两个分支 yield 的值的缓冲区类型，不同时取全动态布局
    fn buffer_type(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'static>, String> {
        let Def::Result(_, j) = a.ssa().value(v).def() else { return Err(String::from("'scf.if' 没有块参数")) };
        let ssa = a.ssa();
        let mut types = Vec::with_capacity(2);
        for r in [self.then_region, self.else_region] {
            let y = ssa.region(r).blocks().first().and_then(|&b| ssa.block(b).last_op()).ok_or_else(|| String::from("'scf.if' 分支没有 yield"))?;
            let x = ssa.op(y).operand(j as usize);
            let ty = ssa.value(x).ty();
            types.push(if MemRefType::try_from(ty).is_ok() { ty.owned() } else { a.buffer_type_in(x, stack)? });
        }
        if types[0] == types[1] {
            return Ok(types.swap_remove(0));
        }
        BufferAnalysis::reconcile(&types[0], &types[1]).ok_or_else(|| String::from("incompatible buffer types on then/else branches"))
    }

    /// 建结果为缓冲区的新 `scf.if`，两个分支挪过去
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        let results = b.ssa().op(op).results().to_vec();
        let mut types = Vec::with_capacity(results.len());
        for r in results {
            let ty = b.ssa().value(r).ty();
            types.push(if BufferAnalysis::is_tensor(ty) { b.buffer_type(r)? } else { ty.owned() });
        }
        let new = b.rw().create(&scf::If { condition: self.condition, results: types, ..Default::default() }, op);
        let (t, e) = (b.ssa().op(new).region(0), b.ssa().op(new).region(1));
        b.rw().inline_region(self.then_region, t);
        b.rw().inline_region(self.else_region, e);
        let vs = b.ssa().op(new).results().to_vec();
        b.replace(op, &vs);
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
    fn must_in_place(&self, _: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        true
    }

    /// 张量换成缓冲区，按父 op 对应结果（`scf.while` 为 before 块参数）的缓冲区类型转换
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        let Some(p) = b.ssa().op(op).parent_op() else { return Err(String::from("unsupported scf::YieldOp parent")) };
        let parent = b.ssa().op(p);
        let (casts, while_) = (parent.is::<scf::For>() || parent.is::<scf::If>() || parent.is::<scf::IndexSwitch>(), parent.is::<scf::While>());
        if !casts && !while_ && !parent.is::<scf::ExecuteRegion>() {
            return Err(String::from("unsupported scf::YieldOp parent"));
        }
        let mut results = Vec::with_capacity(self.results.len());
        for (j, &v) in self.results.iter().enumerate() {
            if !BufferAnalysis::is_tensor(b.ssa().value(v).ty()) {
                results.push(v);
                continue;
            }
            let mut buffer = b.buffer(v)?;
            let target = if casts {
                Some(b.ssa().op(p).result(j))
            } else if while_ {
                let before = b.ssa().op(p).region(0);
                b.ssa().region(before).blocks().first().and_then(|&e| b.ssa().block(e).args().get(j).copied())
            } else {
                None
            };
            if let Some(t) = target {
                let ty = b.buffer_type(t)?;
                if b.ssa().value(buffer).ty() != &ty {
                    buffer = b.cast(ty, buffer, op);
                }
            }
            results.push(buffer);
        }
        b.replace_with(op, &scf::YieldOp { results, ..Default::default() });
        Ok(())
    }
}

/// `scf.forall` 的查询
struct Forall<'f> {
    f: &'f scf::ForallOp,
}

impl Forall<'_> {
    /// 归纳变量个数
    fn rank(&self) -> usize {
        self.f.static_upper_bound.dense_values().map_or(0, |v| v.len())
    }

    /// 输出前的操作数个数（下界、上界、步长的动态值）
    fn outputs_at(&self) -> usize {
        self.f.dynamic_lower_bound.len() + self.f.dynamic_upper_bound.len() + self.f.dynamic_step.len()
    }

    /// 至少迭代两次，或界不是常量（上游 `isRepetitiveRegion`）
    fn repetitive(&self, ssa: &SsaCfg<'_>) -> bool {
        let lb = Slice::mixed(&self.f.static_lower_bound, &self.f.dynamic_lower_bound);
        let ub = Slice::mixed(&self.f.static_upper_bound, &self.f.dynamic_upper_bound);
        let step = Slice::mixed(&self.f.static_step, &self.f.dynamic_step);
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
    fn buffer_type(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'static>, String> {
        let k = match a.ssa().value(v).def() {
            Def::Result(_, j) => j as usize,
            Def::Arg(_, k) => (k as usize).checked_sub(Forall { f: self }.rank()).ok_or_else(|| String::from("'scf.forall' 的归纳变量不是张量"))?,
            Def::Forward => return Err(String::from("值还没有定义")),
        };
        let out = *self.outputs.get(k).ok_or_else(|| String::from("'scf.forall' 没有对应的输出"))?;
        a.buffer_type_in(out, stack)
    }

    fn repetitive(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        Forall { f: self }.repetitive(a.ssa())
    }

    fn parallel(&self, a: &BufferAnalysis<'_, 'a>, _: OpId, _: usize) -> bool {
        Forall { f: self }.repetitive(a.ssa())
    }

    /// 输出换成缓冲区，循环体里输出块参数换成它们的 `to_tensor`；建没有输出的新循环，循环体挪过去
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        let mut buffers = Vec::with_capacity(self.outputs.len());
        for &v in &self.outputs {
            buffers.push(b.buffer(v)?);
        }
        let rank = Forall { f: self }.rank();
        let Some(&body) = b.ssa().region(self.region).blocks().first() else { return Err(String::from("'scf.forall' 没有循环体")) };
        let args = b.ssa().block(body).args().to_vec();
        let mut at = At::Start(body);
        for (&v, &buffer) in args.iter().skip(rank).zip(&buffers) {
            let tensor = b.ssa().value(v).ty().owned();
            let t = b.rw().create_at(&bufferization::ToTensorOp { buffer, result: tensor, ..Default::default() }, at);
            at = At::After(t);
            let t = b.ssa().op(t).result(0);
            b.rw().replace_all_uses(v, t);
        }
        let new = b.rw().create(&scf::ForallOp { outputs: Vec::new(), results: Vec::new(), region: Default::default(), ..self.clone() }, op);
        let dst = b.ssa().op(new).region(0);
        b.rw().inline_region(self.region, dst);
        let drop: Vec<usize> = (rank..args.len()).collect();
        b.rw().erase_block_args(body, &drop);
        b.replace(op, &buffers);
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
    fn bufferize(&self, _: OpId, _: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String> {
        Err(String::from("op does not have any tensor OpOperands / OpResults"))
    }
}
