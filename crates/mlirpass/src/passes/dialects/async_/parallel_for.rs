//! `AsyncParallelFor`（`async-parallel-for`）：没有归约的 `scf.parallel` 拆成多块，交给 async 任务并行执行
//! （上游 `AsyncParallelFor.cpp`）。
//!
//! - 各维迭代次数 `ceildiv(ub - lb, step)`（能折就折），总数为 0 时什么都不做；否则按工作线程数（`num-workers`，
//!   -1 时问运行时）乘超分系数定块数，块大小不小于 `min-task-size`。
//! - 循环体外提成私有函数 `@parallel_compute_fn(块号, 块大小, 各维次数, 各维 lb / ub / step, 捕获的值..)`：
//!   把块号线性化范围还原成各维坐标，逐维 `scf.for` 走完这一块。内层迭代总数不超过 512 的维（"可展开"）另有一个
//!   块对齐的版本 `@parallel_compute_fn_with_aligned_loops`，块大小是内层总数的倍数时走它（内层循环跑满）。
//! - 派发：`async-dispatch=true` 时一块就直接调用，否则建组、调 `@async_dispatch_fn` 递归对半拆分提交
//!   （`scf.while` + `async.execute`），再 `async.await_all`；`false` 时顺序循环提交第 1 块起的各块，第 0 块在本线程算。
//! - 同上游的贪心驱动：改写后整个模块做一遍折叠（常量合并、提到作用域开头，删掉死 op）。

use functable::Executor;
use mlirformat::{ApInt, Const, Scalar};
use crate::analysis::used_values_defined_above;
use crate::consts::{ConstQuery, CtxBuild, Signature};
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{BlockId, FloatKind, TypeData, OpId, RegionId, Ty, ValueId};
use mlirformat::dialects::{arith, async_, func, scf};
use mlircontext::{At, Mapping, StaticSingleAssignment};
use mlirformat::Cursor;

use super::to_runtime::{clone_constants_into, module_body, token_ty, Names};
use crate::passes::transforms::Canonicalize;
use crate::{Pass, PassError, RuleTable, PassRewriter};

/// 内层迭代总数不超过它的维可以块对齐（上游 `maxUnrollableIterations`）
const MAX_UNROLLABLE_ITERATIONS: i64 = 512;

/// `async-parallel-for`
pub struct AsyncParallelFor {
    async_dispatch: bool,
    num_workers: i32,
    min_task_size: i32,
    driver: Canonicalize,
}

impl Default for AsyncParallelFor {
    fn default() -> Self {
        Self::new(true, 8, 1000)
    }
}

impl AsyncParallelFor {
    /// 选项 `async-dispatch`、`num-workers`、`min-task-size`
    pub fn new(async_dispatch: bool, num_workers: i32, min_task_size: i32) -> Self {
        let driver = Canonicalize::with_rules(RuleTable::new());
        Self { async_dispatch, num_workers, min_task_size, driver }
    }
}

impl<E: Executor + Sync> Pass<E> for AsyncParallelFor {
    fn name(&self) -> &str {
        "async-parallel-for"
    }

    fn run(&self, exec: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        let Some(body) = module_body(rw.ssa(), root) else { return Ok(()) };
        let mut r = Rewrite { pass: self, module: body, names: Names::new(rw.ssa(), body) };
        let ops: Vec<OpId> = rw.ssa().op(root).postorder().into_iter().filter(|&o| rw.ssa().op(o).is::<scf::ParallelOp>()).collect();
        for op in ops {
            if rw.ssa().op(op).exists() {
                r.rewrite(rw, op);
            }
        }
        self.driver.run(exec, rw, root)
    }
}

/// 生成的计算函数
struct Compute {
    func: String,
    captures: Vec<ValueId>,
}

/// 静态已知的界（上游 `ParallelComputeFunctionBounds`）
struct Bounds {
    trip_counts: Vec<Option<i64>>,
    lower: Vec<Option<i64>>,
    steps: Vec<Option<i64>>,
}

struct Rewrite<'p> {
    pass: &'p AsyncParallelFor,
    module: BlockId,
    names: Names,
}

impl Rewrite<'_> {
    fn index(&self, rw: &mut PassRewriter<'_, '_>, v: i64, at: At) -> ValueId {
        rw.index_const(rw.ctx(), v, at)
    }

    fn f32(&self, rw: &mut PassRewriter<'_, '_>, v: f32, at: At) -> ValueId {
        let ctx = rw.ctx();
        let value = Const::scalar(Scalar::Float(mlirformat::ApFloat { kind: FloatKind::F32, bits: u64::from(v.to_bits()) }), Ty::F32).into_attr(ctx);
        rw.new_value(&arith::Constant { value, result: Ty::F32, ..Default::default() }, at)
    }

    fn sub(&self, rw: &mut PassRewriter<'_, '_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        rw.new_value(&arith::SubI { lhs, rhs, result: Ty::INDEX, ..Default::default() }, at)
    }

    fn add(&self, rw: &mut PassRewriter<'_, '_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        rw.new_value(&arith::AddI { lhs, rhs, result: Ty::INDEX, ..Default::default() }, at)
    }

    fn mul(&self, rw: &mut PassRewriter<'_, '_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        rw.new_value(&arith::MulI { lhs, rhs, result: Ty::INDEX, ..Default::default() }, at)
    }

    fn cmp(&self, rw: &mut PassRewriter<'_, '_>, predicate: arith::CmpIPredicate, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        rw.new_value(&arith::CmpI { predicate, lhs, rhs, result: Ty::I1, ..Default::default() }, at)
    }

    fn ceildiv(&self, rw: &mut PassRewriter<'_, '_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        rw.new_value(&arith::CeilDivSI { lhs, rhs, result: Ty::INDEX, ..Default::default() }, at)
    }

    /// `createOrFold<arith::SubIOp>`
    fn sub_or_fold(&self, rw: &mut PassRewriter<'_, '_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        match (rw.ssa().const_int(lhs).and_then(ApInt::as_i64), rw.ssa().const_int(rhs).and_then(ApInt::as_i64)) {
            (Some(a), Some(b)) => self.index(rw, a - b, at),
            (_, Some(0)) => lhs,
            _ if lhs == rhs => self.index(rw, 0, at),
            _ => self.sub(rw, lhs, rhs, at),
        }
    }

    /// `createOrFold<arith::CeilDivSIOp>`
    fn ceildiv_or_fold(&self, rw: &mut PassRewriter<'_, '_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        match (rw.ssa().const_int(lhs).and_then(ApInt::as_i64), rw.ssa().const_int(rhs).and_then(ApInt::as_i64)) {
            (Some(a), Some(b)) if b != 0 => {
                let q = a / b + i64::from(a % b != 0 && ((a < 0) == (b < 0)));
                self.index(rw, q, at)
            }
            (_, Some(1)) => lhs,
            _ => self.ceildiv(rw, lhs, rhs, at),
        }
    }

    /// 只有 `scf.yield` 的块
    fn yield_at(&self, rw: &mut PassRewriter<'_, '_>, results: Vec<ValueId>, at: At) {
        rw.create_at(&scf::YieldOp { results, ..Default::default() }, at);
    }

    /// `scf.if cond`，两个 region 各有一个空块；返回（then 块，else 块）
    fn if_op(&self, rw: &mut PassRewriter<'_, '_>, condition: ValueId, at: At) -> (BlockId, BlockId) {
        let o = rw.create_at(&scf::If { condition, ..Default::default() }, at);
        let rs = rw.ssa().op(o).regions().to_vec();
        let t = rw.add_block(rs[0]);
        let e = rw.add_block(rs[1]);
        (t, e)
    }

    /// `scf.for lb to ub step s`（无迭代参数）；返回（体块，归纳变量）
    fn for_op(&self, rw: &mut PassRewriter<'_, '_>, lower_bound: ValueId, upper_bound: ValueId, step: ValueId, at: At) -> (BlockId, ValueId) {
        let o = rw.create_at(&scf::For { lower_bound, upper_bound, step, ..Default::default() }, at);
        let r = rw.ssa().op(o).regions()[0];
        let body = rw.add_block(r);
        let iv = rw.add_arg(body, mlircontext::Ty::INDEX);
        (body, iv)
    }

    /// `async.execute { call @callee(operands); async.yield }`，并加进 `group`
    fn execute_call(&self, rw: &mut PassRewriter<'_, '_>, callee: &str, operands: Vec<ValueId>, group: ValueId, at: At) {
        let ctx = rw.ctx();
        let h3 = token_ty(ctx);
        let e = rw.create_at(&async_::ExecuteOp { token: h3, ..Default::default() }, at);
        let r = rw.ssa().op(e).regions()[0];
        let body = rw.add_block(r);
        rw.create_at(&func::Call { callee: ctx.symbol_ref(callee), operands, ..Default::default() }, At::End(body));
        rw.create_at(&async_::YieldOp::default(), At::End(body));
        let token = rw.ssa().op(e).results()[0];
        rw.create_at(&async_::AddToGroupOp { operand: token, group, rank: Ty::INDEX, ..Default::default() }, at);
    }

    /// 私有函数 `@name(inputs)`（不重名），放在模块末尾；返回（名字，入口块，参数）
    fn new_func(&mut self, rw: &mut PassRewriter<'_, '_>, name: &str, inputs: Vec<Ty>) -> (String, BlockId, Vec<ValueId>) {
        let ctx = rw.ctx();
        let name = self.names.unique(name);
        let f = rw.create_at(
            &func::FuncOp { sym_name: name.clone(), function_type: ctx.ty(TypeData::Function { inputs: inputs.clone().into(), results: Vec::new().into() }), sym_visibility: Some(String::from("private")), ..Default::default() },
            At::End(self.module),
        );
        let r: RegionId = rw.ssa().op(f).regions()[0];
        let entry = rw.add_block(r);
        let args = inputs.into_iter().map(|t| rw.add_arg(entry, t)).collect();
        (name, entry, args)
    }

    /// 上游 `delinearize`：从后往前取余、整除
    fn delinearize(&self, rw: &mut PassRewriter<'_, '_>, mut index: ValueId, trip_counts: &[ValueId], at: At) -> Vec<ValueId> {
        let mut coords = alloc::vec![index; trip_counts.len()];
        for i in (0..trip_counts.len()).rev() {
            coords[i] = rw.new_value(&arith::RemSI { lhs: index, rhs: trip_counts[i], result: Ty::INDEX, ..Default::default() }, at);
            index = rw.new_value(&arith::DivSI { lhs: index, rhs: trip_counts[i], result: Ty::INDEX, ..Default::default() }, at);
        }
        coords
    }

    /// 上游 `createParallelComputeFunction`
    fn compute_function(&mut self, rw: &mut PassRewriter<'_, '_>, op: OpId, bounds: &Bounds, aligned: usize) -> Compute {
        let p = rw.ssa().op(op).get::<scf::ParallelOp>().expect("scf.parallel");
        let n = p.lower_bound.len();
        let captures = used_values_defined_above(rw.ssa(), p.region);
        let mut inputs = alloc::vec![Ty::INDEX; 2 + 4 * n];
        inputs.extend(captures.iter().map(|&v| rw.ssa().value(v).ty()));
        let name = if aligned > 0 { "parallel_compute_fn_with_aligned_loops" } else { "parallel_compute_fn" };
        let (name, entry, args) = self.new_func(rw, name, inputs);
        let at = At::End(entry);
        let (block_index, block_size) = (args[0], args[1]);
        let c0 = self.index(rw, 0, at);
        let c1 = self.index(rw, 1, at);
        let values = |r: &Self, rw: &mut PassRewriter<'_, '_>, args: &[ValueId], attrs: &[Option<i64>]| -> Vec<ValueId> {
            args.iter().zip(attrs).map(|(&a, k)| k.map_or(a, |k| r.index(rw, k, at))).collect()
        };
        let trip_counts = values(self, rw, &args[2..2 + n], &bounds.trip_counts);
        let lower = values(self, rw, &args[2 + n..2 + 2 * n], &bounds.lower);
        let steps = values(self, rw, &args[2 + 3 * n..2 + 4 * n], &bounds.steps);
        let capture_args = args[2 + 4 * n..].to_vec();
        let mut trip_count = trip_counts[0];
        for &t in &trip_counts[1..] {
            trip_count = self.mul(rw, trip_count, t, at);
        }
        let first_index = self.mul(rw, block_index, block_size, at);
        let end0 = self.add(rw, first_index, block_size, at);
        let end1 = rw.new_value(&arith::MinSI { lhs: end0, rhs: trip_count, result: Ty::INDEX, ..Default::default() }, at);
        let last_index = self.sub(rw, end1, c1, at);
        let first = self.delinearize(rw, first_index, &trip_counts, at);
        let last = self.delinearize(rw, last_index, &trip_counts, at);
        let end: Vec<ValueId> = last.iter().map(|&l| self.add(rw, l, c1, at)).collect();
        let ctx = Nest { n, aligned, c0, c1, trip_counts, lower, steps, first, last, end, captures: captures.clone(), capture_args, body: p.region };
        let (body, iv) = self.for_op(rw, ctx.first[0], ctx.end[0], c1, at);
        let mut ivs = alloc::vec![iv; n];
        let mut is_first = alloc::vec![iv; n];
        let mut is_last = alloc::vec![iv; n];
        self.work_loop(rw, &ctx, 0, body, iv, &mut ivs, &mut is_first, &mut is_last);
        rw.create_at(&func::Return::default(), at);
        Compute { func: name, captures }
    }

    /// 上游 `workLoopBuilder` 的第 `i` 层循环体
    #[allow(clippy::too_many_arguments)]
    fn work_loop(&self, rw: &mut PassRewriter<'_, '_>, c: &Nest, i: usize, body: BlockId, iv: ValueId, ivs: &mut [ValueId], is_first: &mut [ValueId], is_last: &mut [ValueId]) {
        let at = At::End(body);
        let scaled = self.mul(rw, iv, c.steps[i], at);
        ivs[i] = self.add(rw, c.lower[i], scaled, at);
        is_first[i] = self.cmp(rw, arith::CmpIPredicate::eq, iv, c.first[i], at);
        is_last[i] = self.cmp(rw, arith::CmpIPredicate::eq, iv, c.last[i], at);
        if i > 0 {
            is_first[i] = rw.new_value(&arith::AndI { lhs: is_first[i], rhs: is_first[i - 1], result: Ty::I1, ..Default::default() }, at);
            is_last[i] = rw.new_value(&arith::AndI { lhs: is_last[i], rhs: is_last[i - 1], result: Ty::I1, ..Default::default() }, at);
        }
        if i + 1 < c.n {
            let (inner, inner_iv) = if i + 1 >= c.n - c.aligned {
                self.for_op(rw, c.c0, c.trip_counts[i + 1], c.c1, at)
            } else {
                let lb = rw.new_value(&arith::Select { condition: is_first[i], true_value: c.first[i + 1], false_value: c.c0, result: Ty::INDEX, ..Default::default() }, at);
                let ub = rw.new_value(&arith::Select { condition: is_last[i], true_value: c.end[i + 1], false_value: c.trip_counts[i + 1], result: Ty::INDEX, ..Default::default() }, at);
                self.for_op(rw, lb, ub, c.c1, at)
            };
            self.work_loop(rw, c, i + 1, inner, inner_iv, ivs, is_first, is_last);
            self.yield_at(rw, Vec::new(), at);
            return;
        }
        // 最内层：复制原循环体
        let mut map = Mapping::new();
        let src = rw.ssa().region(c.body).blocks()[0];
        for (&a, &v) in rw.ssa().block(src).args().to_vec().iter().zip(ivs.iter()) {
            map.map_value(a, v);
        }
        for (&a, &v) in c.captures.iter().zip(&c.capture_args) {
            map.map_value(a, v);
        }
        let ops: Vec<OpId> = rw.ssa().block(src).ops().collect();
        for &o in &ops[..ops.len().saturating_sub(1)] {
            rw.clone(o, &mut map, at);
        }
        self.yield_at(rw, Vec::new(), at);
    }

    /// 上游 `createAsyncDispatchFunction`
    fn dispatch_function(&mut self, rw: &mut PassRewriter<'_, '_>, compute: &Compute) -> String {
        let ctx = rw.ctx();
        // 组、起始块号，接着是计算函数的参数（块号作为结束块号）
        let mut inputs = alloc::vec![Cursor::fixed_type(ctx, "!async.group"), Ty::INDEX];
        inputs.extend(self.compute_types(rw.ssa(), &compute.func));
        let (name, entry, args) = self.new_func(rw, "async_dispatch_fn", inputs);
        let at = At::End(entry);
        let c1 = self.index(rw, 1, at);
        let c2 = self.index(rw, 2, at);
        let (group, start, end) = (args[0], args[1], args[2]);
        let w = rw.create_at(&scf::While { inits: alloc::vec![start, end], results: alloc::vec![Ty::INDEX, Ty::INDEX], ..Default::default() }, at);
        let rs = rw.ssa().op(w).regions().to_vec();
        let before = rw.add_block(rs[0]);
        let (s0, e0) = (rw.add_arg(before, mlircontext::Ty::INDEX), rw.add_arg(before, mlircontext::Ty::INDEX));
        let after = rw.add_block(rs[1]);
        let (s1, e1) = (rw.add_arg(after, mlircontext::Ty::INDEX), rw.add_arg(after, mlircontext::Ty::INDEX));
        let bt = At::End(before);
        let d0 = self.sub(rw, e0, s0, bt);
        let go = self.cmp(rw, arith::CmpIPredicate::sgt, d0, c1, bt);
        rw.create_at(&scf::ConditionOp { condition: go, args: alloc::vec![s0, e0], ..Default::default() }, bt);
        let a = At::End(after);
        let d1 = self.sub(rw, e1, s1, a);
        let half = rw.new_value(&arith::DivSI { lhs: d1, rhs: c2, result: Ty::INDEX, ..Default::default() }, a);
        let mid = self.add(rw, s1, half, a);
        let mut operands = args.clone();
        operands[1] = mid;
        operands[2] = e1;
        self.execute_call(rw, &name, operands, group, a);
        self.yield_at(rw, alloc::vec![s1, mid], a);
        let mut call_operands = alloc::vec![start];
        call_operands.extend_from_slice(&args[3..]);
        rw.create_at(&func::Call { callee: ctx.symbol_ref(&compute.func), operands: call_operands, ..Default::default() }, at);
        rw.create_at(&func::Return::default(), at);
        name
    }

    /// 函数 `name` 的参数类型
    fn compute_types(&self, ssa: &StaticSingleAssignment<'_>, name: &str) -> Vec<Ty> {
        let ctx = ssa.ctx();
        for o in ssa.block(self.module).ops() {
            if let Some(f) = ssa.op(o).get::<func::FuncOp>() {
                if f.sym_name == name {
                    if let Some(t) = Signature::of(ctx, f.function_type) {
                        return t.inputs;
                    }
                }
            }
        }
        Vec::new()
    }

    /// 计算函数的块参数之后的操作数：各维次数、lb、ub、step、捕获的值
    fn block_operands(p: &scf::ParallelOp, trip_counts: &[ValueId], compute: &Compute) -> Vec<ValueId> {
        let mut v = trip_counts.to_vec();
        v.extend_from_slice(&p.lower_bound);
        v.extend_from_slice(&p.upper_bound);
        v.extend_from_slice(&p.step);
        v.extend_from_slice(&compute.captures);
        v
    }

    /// 上游 `doAsyncDispatch`
    fn async_dispatch(&mut self, rw: &mut PassRewriter<'_, '_>, p: &scf::ParallelOp, compute: &Compute, block_size: ValueId, block_count: ValueId, trip_counts: &[ValueId], at: At) {
        let ctx = rw.ctx();
        let dispatch = self.dispatch_function(rw, compute);
        let c0 = self.index(rw, 0, at);
        let c1 = self.index(rw, 1, at);
        let single = self.cmp(rw, arith::CmpIPredicate::eq, block_count, c1, at);
        let (t, e) = self.if_op(rw, single, at);
        let mut operands = alloc::vec![c0, block_size];
        operands.extend(Self::block_operands(p, trip_counts, compute));
        rw.create_at(&func::Call { callee: ctx.symbol_ref(&compute.func), operands, ..Default::default() }, At::End(t));
        self.yield_at(rw, Vec::new(), At::End(t));
        let ea = At::End(e);
        let size = self.sub(rw, block_count, c1, ea);
        let h2 = Cursor::fixed_type(ctx, "!async.group");
        let group = rw.new_value(&async_::CreateGroupOp { size, result: h2, ..Default::default() }, ea);
        let mut operands = alloc::vec![group, c0, block_count, block_size];
        operands.extend(Self::block_operands(p, trip_counts, compute));
        rw.create_at(&func::Call { callee: ctx.symbol_ref(&dispatch), operands, ..Default::default() }, ea);
        rw.create_at(&async_::AwaitAllOp { operand: group, ..Default::default() }, ea);
        self.yield_at(rw, Vec::new(), ea);
    }

    /// 上游 `doSequentialDispatch`
    fn sequential_dispatch(&mut self, rw: &mut PassRewriter<'_, '_>, p: &scf::ParallelOp, compute: &Compute, block_size: ValueId, block_count: ValueId, trip_counts: &[ValueId], at: At) {
        let ctx = rw.ctx();
        let c0 = self.index(rw, 0, at);
        let c1 = self.index(rw, 1, at);
        let size = self.sub(rw, block_count, c1, at);
        let h1 = Cursor::fixed_type(ctx, "!async.group");
        let group = rw.new_value(&async_::CreateGroupOp { size, result: h1, ..Default::default() }, at);
        let (body, iv) = self.for_op(rw, c1, block_count, c1, at);
        let mut operands = alloc::vec![iv, block_size];
        operands.extend(Self::block_operands(p, trip_counts, compute));
        self.execute_call(rw, &compute.func, operands, group, At::End(body));
        self.yield_at(rw, Vec::new(), At::End(body));
        let mut operands = alloc::vec![c0, block_size];
        operands.extend(Self::block_operands(p, trip_counts, compute));
        rw.create_at(&func::Call { callee: ctx.symbol_ref(&compute.func), operands, ..Default::default() }, at);
        rw.create_at(&async_::AwaitAllOp { operand: group, ..Default::default() }, at);
    }

    #[allow(clippy::too_many_arguments)]
    fn dispatch(&mut self, rw: &mut PassRewriter<'_, '_>, p: &scf::ParallelOp, compute: &Compute, block_size: ValueId, block_count: ValueId, trip_counts: &[ValueId], at: At) {
        if self.pass.async_dispatch {
            self.async_dispatch(rw, p, compute, block_size, block_count, trip_counts, at);
        } else {
            self.sequential_dispatch(rw, p, compute, block_size, block_count, trip_counts, at);
        }
    }

    /// 上游 `AsyncParallelForRewrite::matchAndRewrite`
    fn rewrite(&mut self, rw: &mut PassRewriter<'_, '_>, op: OpId) {
        let Some(p) = rw.ssa().op(op).get::<scf::ParallelOp>() else { return };
        if !p.init_vals.is_empty() {
            return;
        }
        let n = p.lower_bound.len();
        let before = At::Before(op);
        let min_task = self.index(rw, i64::from(self.pass.min_task_size), before);
        clone_constants_into(rw, p.region);
        let mut trip_counts = Vec::with_capacity(n);
        for i in 0..n {
            let range = self.sub_or_fold(rw, p.upper_bound[i], p.lower_bound[i], before);
            trip_counts.push(self.ceildiv_or_fold(rw, range, p.step[i], before));
        }
        let mut trip_count = trip_counts[0];
        for &t in &trip_counts[1..] {
            trip_count = self.mul(rw, trip_count, t, before);
        }
        let c0 = self.index(rw, 0, before);
        let is_zero = self.cmp(rw, arith::CmpIPredicate::eq, trip_count, c0, before);
        let (noop, dispatch) = self.if_op(rw, is_zero, before);
        self.yield_at(rw, Vec::new(), At::End(noop));
        let at = At::End(dispatch);
        let bounds = Bounds {
            trip_counts: trip_counts.iter().map(|&v| rw.ssa().const_int(v).and_then(ApInt::as_i64)).collect(),
            lower: p.lower_bound.iter().map(|&v| rw.ssa().const_int(v).and_then(ApInt::as_i64)).collect(),
            steps: p.step.iter().map(|&v| rw.ssa().const_int(v).and_then(ApInt::as_i64)).collect(),
        };
        let mut num_iterations = alloc::vec![0i64; n];
        num_iterations[n - 1] = bounds.trip_counts[n - 1].unwrap_or(0);
        let mut unrollable = 0usize;
        for i in (0..n.saturating_sub(1)).rev() {
            let inner = num_iterations[i + 1];
            num_iterations[i] = bounds.trip_counts[i].unwrap_or(0) * inner;
            if inner > 0 && inner <= MAX_UNROLLABLE_ITERATIONS {
                unrollable += 1;
            }
        }
        let workers = if self.pass.num_workers >= 0 {
            self.index(rw, i64::from(self.pass.num_workers), at)
        } else {
            rw.new_value(&async_::RuntimeNumWorkerThreadsOp { result: Ty::INDEX, ..Default::default() }, at)
        };
        let mut scaling = self.f32(rw, 8.0, at);
        for (begin, factor) in [(4, 4.0f32), (8, 2.0), (16, 1.0), (32, 0.8), (64, 0.6)] {
            let b0 = self.index(rw, begin, at);
            let in_bracket = self.cmp(rw, arith::CmpIPredicate::sgt, workers, b0, at);
            let f = self.f32(rw, factor, at);
            scaling = rw.new_value(&arith::Select { condition: in_bracket, true_value: f, false_value: scaling, result: Ty::F32, ..Default::default() }, at);
        }
        let wi = rw.new_value(&arith::IndexCast { input: workers, out: Ty::I32, ..Default::default() }, at);
        let wf = rw.new_value(&arith::SIToFP { input: wi, out: Ty::F32, ..Default::default() }, at);
        let scaled = rw.new_value(&arith::MulF { lhs: scaling, rhs: wf, result: Ty::F32, ..Default::default() }, at);
        let scaled_i = rw.new_value(&arith::FPToSI { input: scaled, out: Ty::I32, ..Default::default() }, at);
        let scaled_workers = rw.new_value(&arith::IndexCast { input: scaled_i, out: Ty::INDEX, ..Default::default() }, at);
        let one = self.index(rw, 1, at);
        let max_blocks = rw.new_value(&arith::MaxSI { lhs: one, rhs: scaled_workers, result: Ty::INDEX, ..Default::default() }, at);
        let bs0 = self.ceildiv(rw, trip_count, max_blocks, at);
        let bs1 = rw.new_value(&arith::MaxSI { lhs: bs0, rhs: min_task, result: Ty::INDEX, ..Default::default() }, at);
        let block_size = rw.new_value(&arith::MinSI { lhs: trip_count, rhs: bs1, result: Ty::INDEX, ..Default::default() }, at);
        let block_count = self.ceildiv(rw, trip_count, block_size, at);
        if unrollable > 0 {
            let iters = self.index(rw, num_iterations[n - unrollable], at);
            let use_aligned = self.cmp(rw, arith::CmpIPredicate::sge, block_size, iters, at);
            let (aligned_blk, default_blk) = self.if_op(rw, use_aligned, at);
            // 块对齐版本
            let compute = self.compute_function(rw, op, &bounds, unrollable);
            let aa = At::End(aligned_blk);
            let iters = self.index(rw, num_iterations[n - unrollable], aa);
            let q = self.ceildiv(rw, block_size, iters, aa);
            let aligned_size = self.mul(rw, q, iters, aa);
            self.dispatch(rw, &p, &compute, aligned_size, block_count, &trip_counts, aa);
            self.yield_at(rw, Vec::new(), aa);
            // 缺省版本
            let compute = self.compute_function(rw, op, &bounds, 0);
            let da = At::End(default_blk);
            self.dispatch(rw, &p, &compute, block_size, block_count, &trip_counts, da);
            self.yield_at(rw, Vec::new(), da);
            self.yield_at(rw, Vec::new(), at);
        } else {
            let compute = self.compute_function(rw, op, &bounds, 0);
            self.dispatch(rw, &p, &compute, block_size, block_count, &trip_counts, at);
            self.yield_at(rw, Vec::new(), at);
        }
        rw.erase(op);
    }
}

/// 计算函数里逐层循环要用的值
struct Nest {
    n: usize,
    aligned: usize,
    c0: ValueId,
    c1: ValueId,
    trip_counts: Vec<ValueId>,
    lower: Vec<ValueId>,
    steps: Vec<ValueId>,
    first: Vec<ValueId>,
    last: Vec<ValueId>,
    end: Vec<ValueId>,
    captures: Vec<ValueId>,
    capture_args: Vec<ValueId>,
    body: RegionId,
}
