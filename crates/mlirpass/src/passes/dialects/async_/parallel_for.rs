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

use functable::MultiThreadExecutor;
use mlirformat::{ApInt, Const, Scalar};
use crate::analysis::used_values_defined_above;
use crate::consts::{ConstQuery, Signature};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, BlockId, FloatKind, TypeData, OpId, RegionId, Sym, Ty, ValueId, Context};
use mlirformat::dialects::{arith, async_, func, scf};
use mlircontext::{At, Mapping, StaticSingleAssignment};
use mlirformat::Cursor;

use super::to_runtime::{clone_constants_into, module_body, token_ty, Names};
use crate::passes::conversions::Build;
use crate::passes::transforms::Canonicalize;
use crate::{Pass, PassCx, PassError, RuleTable};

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
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = RuleTable::new();
        Self { async_dispatch, num_workers, min_task_size, driver }
    }
}

impl Pass for AsyncParallelFor {
    fn name(&self) -> &str {
        "async-parallel-for"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let Some(body) = module_body(ssa, root) else { return Ok(()) };
        let mut r = Rewrite { cx, pass: self, module: body, names: Names::new(ssa, body) };
        let ops: Vec<OpId> = ssa.op(root).postorder().into_iter().filter(|&o| ssa.op(o).is::<scf::ParallelOp>()).collect();
        for op in ops {
            if ssa.op(op).exists() {
                r.rewrite(ssa, op);
            }
        }
        self.driver.run(cx, ssa, root, exec)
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

struct Rewrite<'c, 'p> {
    cx: PassCx<'c>,
    pass: &'p AsyncParallelFor,
    module: BlockId,
    names: Names,
}

impl<'c> Rewrite<'c, '_> {
    fn b<'s, 'a>(&self, ssa: &'s mut StaticSingleAssignment<'a>) -> Build<'s, 'a>
    where
        'c: 's,
    {
        Build::new(ssa, self.cx.dialects())
    }

    fn index(&self, ssa: &mut StaticSingleAssignment<'_>, v: i64, at: At) -> ValueId {
        let ctx = &ssa.ctx().clone();
        self.b(ssa).value(&arith::Constant { value: ctx.attr(AttrData::int(v.into(), Some(Ty::INDEX))), result: Ty::INDEX, ..Default::default() }, at)
    }

    fn f32(&self, ssa: &mut StaticSingleAssignment<'_>, v: f32, at: At) -> ValueId {
        let ctx = &ssa.ctx().clone();
        let value = Const::scalar(Scalar::Float(mlirformat::ApFloat { kind: FloatKind::F32, bits: u64::from(v.to_bits()) }), Ty::F32).into_attr(ctx);
        let h1 = Ty::F32;
        self.b(ssa).value(&arith::Constant { value, result: h1, ..Default::default() }, at)
    }

    fn bin<T: for<'x> mlircontext::Op>(&self, ssa: &mut StaticSingleAssignment<'_>, t: &T, at: At) -> ValueId {
        self.b(ssa).value(t, at)
    }

    fn sub(&self, ssa: &mut StaticSingleAssignment<'_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        self.bin(ssa, &arith::SubI { lhs, rhs, result: Ty::INDEX, ..Default::default() }, at)
    }

    fn add(&self, ssa: &mut StaticSingleAssignment<'_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        self.bin(ssa, &arith::AddI { lhs, rhs, result: Ty::INDEX, ..Default::default() }, at)
    }

    fn mul(&self, ssa: &mut StaticSingleAssignment<'_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        self.bin(ssa, &arith::MulI { lhs, rhs, result: Ty::INDEX, ..Default::default() }, at)
    }

    fn cmp(&self, ssa: &mut StaticSingleAssignment<'_>, predicate: arith::CmpIPredicate, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        self.bin(ssa, &arith::CmpI { predicate, lhs, rhs, result: Ty::I1, ..Default::default() }, at)
    }

    fn ceildiv(&self, ssa: &mut StaticSingleAssignment<'_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        self.bin(ssa, &arith::CeilDivSI { lhs, rhs, result: Ty::INDEX, ..Default::default() }, at)
    }

    /// `createOrFold<arith::SubIOp>`
    fn sub_or_fold(&self, ssa: &mut StaticSingleAssignment<'_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        match (ssa.const_int(lhs).and_then(ApInt::as_i64), ssa.const_int(rhs).and_then(ApInt::as_i64)) {
            (Some(a), Some(b)) => self.index(ssa, a - b, at),
            (_, Some(0)) => lhs,
            _ if lhs == rhs => self.index(ssa, 0, at),
            _ => self.sub(ssa, lhs, rhs, at),
        }
    }

    /// `createOrFold<arith::CeilDivSIOp>`
    fn ceildiv_or_fold(&self, ssa: &mut StaticSingleAssignment<'_>, lhs: ValueId, rhs: ValueId, at: At) -> ValueId {
        match (ssa.const_int(lhs).and_then(ApInt::as_i64), ssa.const_int(rhs).and_then(ApInt::as_i64)) {
            (Some(a), Some(b)) if b != 0 => {
                let q = a / b + i64::from(a % b != 0 && ((a < 0) == (b < 0)));
                self.index(ssa, q, at)
            }
            (_, Some(1)) => lhs,
            _ => self.ceildiv(ssa, lhs, rhs, at),
        }
    }

    /// 只有 `scf.yield` 的块
    fn yield_at(&self, ssa: &mut StaticSingleAssignment<'_>, results: Vec<ValueId>, at: At) {
        self.b(ssa).op(&scf::YieldOp { results, ..Default::default() }, at);
    }

    /// `scf.if cond`，两个 region 各有一个空块；返回（then 块，else 块）
    fn if_op(&self, ssa: &mut StaticSingleAssignment<'_>, condition: ValueId, at: At) -> (BlockId, BlockId) {
        let o = self.b(ssa).op(&scf::If { condition, ..Default::default() }, at);
        let rs = ssa.op(o).regions().to_vec();
        let t = ssa.region_mut(rs[0]).add_block();
        let e = ssa.region_mut(rs[1]).add_block();
        (t, e)
    }

    /// `scf.for lb to ub step s`（无迭代参数）；返回（体块，归纳变量）
    fn for_op(&self, ssa: &mut StaticSingleAssignment<'_>, lower_bound: ValueId, upper_bound: ValueId, step: ValueId, at: At) -> (BlockId, ValueId) {
        let o = self.b(ssa).op(&scf::For { lower_bound, upper_bound, step, ..Default::default() }, at);
        let r = ssa.op(o).regions()[0];
        let body = ssa.region_mut(r).add_block();
        let iv = ssa.block_mut(body).add_arg(mlircontext::Ty::INDEX, None);
        (body, iv)
    }

    /// `async.execute { call @callee(operands); async.yield }`，并加进 `group`
    fn execute_call(&self, ssa: &mut StaticSingleAssignment<'_>, callee: &str, operands: Vec<ValueId>, group: ValueId, at: At) {
        let ctx = &ssa.ctx().clone();
        let h3 = token_ty(ctx);
        let e = self.b(ssa).op(&async_::ExecuteOp { token: h3, ..Default::default() }, at);
        let r = ssa.op(e).regions()[0];
        let body = ssa.region_mut(r).add_block();
        let mut b = self.b(ssa);
        b.op(&func::Call { callee: sym(ctx, callee), operands, ..Default::default() }, At::End(body));
        b.op(&async_::YieldOp::default(), At::End(body));
        let token = ssa.op(e).results()[0];
        self.b(ssa).op(&async_::AddToGroupOp { operand: token, group, rank: Ty::INDEX, ..Default::default() }, at);
    }

    /// 私有函数 `@name(inputs)`（不重名），放在模块末尾；返回（名字，入口块，参数）
    fn new_func(&mut self, ssa: &mut StaticSingleAssignment<'_>, name: &str, inputs: Vec<Ty>) -> (String, BlockId, Vec<ValueId>) {
        let ctx = &ssa.ctx().clone();
        let name = self.names.unique(name);
        let f = self.b(ssa).op(
            &func::FuncOp { sym_name: name.clone(), function_type: ctx.ty(TypeData::Function { inputs: inputs.clone().into(), results: Vec::new().into() }), sym_visibility: Some(String::from("private")), ..Default::default() },
            At::End(self.module),
        );
        let r: RegionId = ssa.op(f).regions()[0];
        let entry = ssa.region_mut(r).add_block();
        let args = inputs.into_iter().map(|t| { let h_ty = t; ssa.block_mut(entry).add_arg(h_ty, None) }).collect();
        (name, entry, args)
    }

    /// 上游 `delinearize`：从后往前取余、整除
    fn delinearize(&self, ssa: &mut StaticSingleAssignment<'_>, mut index: ValueId, trip_counts: &[ValueId], at: At) -> Vec<ValueId> {
        let mut coords = alloc::vec![index; trip_counts.len()];
        for i in (0..trip_counts.len()).rev() {
            coords[i] = self.bin(ssa, &arith::RemSI { lhs: index, rhs: trip_counts[i], result: Ty::INDEX, ..Default::default() }, at);
            index = self.bin(ssa, &arith::DivSI { lhs: index, rhs: trip_counts[i], result: Ty::INDEX, ..Default::default() }, at);
        }
        coords
    }

    /// 上游 `createParallelComputeFunction`
    fn compute_function(&mut self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, bounds: &Bounds, aligned: usize) -> Compute {
        let p = ssa.op(op).get::<scf::ParallelOp>().expect("scf.parallel");
        let n = p.lower_bound.len();
        let captures = used_values_defined_above(ssa, p.region);
        let mut inputs = alloc::vec![Ty::INDEX; 2 + 4 * n];
        inputs.extend(captures.iter().map(|&v| ssa.value(v).ty().clone()));
        let name = if aligned > 0 { "parallel_compute_fn_with_aligned_loops" } else { "parallel_compute_fn" };
        let (name, entry, args) = self.new_func(ssa, name, inputs);
        let at = At::End(entry);
        let (block_index, block_size) = (args[0], args[1]);
        let c0 = self.index(ssa, 0, at);
        let c1 = self.index(ssa, 1, at);
        let values = |r: &Self, ssa: &mut StaticSingleAssignment<'_>, args: &[ValueId], attrs: &[Option<i64>]| -> Vec<ValueId> {
            args.iter().zip(attrs).map(|(&a, k)| k.map_or(a, |k| r.index(ssa, k, at))).collect()
        };
        let trip_counts = values(self, ssa, &args[2..2 + n], &bounds.trip_counts);
        let lower = values(self, ssa, &args[2 + n..2 + 2 * n], &bounds.lower);
        let steps = values(self, ssa, &args[2 + 3 * n..2 + 4 * n], &bounds.steps);
        let capture_args = args[2 + 4 * n..].to_vec();
        let mut trip_count = trip_counts[0];
        for &t in &trip_counts[1..] {
            trip_count = self.mul(ssa, trip_count, t, at);
        }
        let first_index = self.mul(ssa, block_index, block_size, at);
        let end0 = self.add(ssa, first_index, block_size, at);
        let end1 = self.bin(ssa, &arith::MinSI { lhs: end0, rhs: trip_count, result: Ty::INDEX, ..Default::default() }, at);
        let last_index = self.sub(ssa, end1, c1, at);
        let first = self.delinearize(ssa, first_index, &trip_counts, at);
        let last = self.delinearize(ssa, last_index, &trip_counts, at);
        let end: Vec<ValueId> = last.iter().map(|&l| self.add(ssa, l, c1, at)).collect();
        let ctx = Nest { n, aligned, c0, c1, trip_counts, lower, steps, first, last, end, captures: captures.clone(), capture_args, body: p.region };
        let (body, iv) = self.for_op(ssa, ctx.first[0], ctx.end[0], c1, at);
        let mut ivs = alloc::vec![iv; n];
        let mut is_first = alloc::vec![iv; n];
        let mut is_last = alloc::vec![iv; n];
        self.work_loop(ssa, &ctx, 0, body, iv, &mut ivs, &mut is_first, &mut is_last);
        self.b(ssa).op(&func::Return::default(), at);
        Compute { func: name, captures }
    }

    /// 上游 `workLoopBuilder` 的第 `i` 层循环体
    #[allow(clippy::too_many_arguments)]
    fn work_loop(&self, ssa: &mut StaticSingleAssignment<'_>, c: &Nest, i: usize, body: BlockId, iv: ValueId, ivs: &mut [ValueId], is_first: &mut [ValueId], is_last: &mut [ValueId]) {
        let at = At::End(body);
        let scaled = self.mul(ssa, iv, c.steps[i], at);
        ivs[i] = self.add(ssa, c.lower[i], scaled, at);
        is_first[i] = self.cmp(ssa, arith::CmpIPredicate::eq, iv, c.first[i], at);
        is_last[i] = self.cmp(ssa, arith::CmpIPredicate::eq, iv, c.last[i], at);
        if i > 0 {
            is_first[i] = self.bin(ssa, &arith::AndI { lhs: is_first[i], rhs: is_first[i - 1], result: Ty::I1, ..Default::default() }, at);
            is_last[i] = self.bin(ssa, &arith::AndI { lhs: is_last[i], rhs: is_last[i - 1], result: Ty::I1, ..Default::default() }, at);
        }
        if i + 1 < c.n {
            let (inner, inner_iv) = if i + 1 >= c.n - c.aligned {
                self.for_op(ssa, c.c0, c.trip_counts[i + 1], c.c1, at)
            } else {
                let lb = self.bin(ssa, &arith::Select { condition: is_first[i], true_value: c.first[i + 1], false_value: c.c0, result: Ty::INDEX, ..Default::default() }, at);
                let ub = self.bin(ssa, &arith::Select { condition: is_last[i], true_value: c.end[i + 1], false_value: c.trip_counts[i + 1], result: Ty::INDEX, ..Default::default() }, at);
                self.for_op(ssa, lb, ub, c.c1, at)
            };
            self.work_loop(ssa, c, i + 1, inner, inner_iv, ivs, is_first, is_last);
            self.yield_at(ssa, Vec::new(), at);
            return;
        }
        // 最内层：复制原循环体
        let mut map = Mapping::new();
        let src = ssa.region(c.body).blocks()[0];
        for (&a, &v) in ssa.block(src).args().to_vec().iter().zip(ivs.iter()) {
            map.map_value(a, v);
        }
        for (&a, &v) in c.captures.iter().zip(&c.capture_args) {
            map.map_value(a, v);
        }
        let ops: Vec<OpId> = ssa.block(src).ops().collect();
        for &o in &ops[..ops.len().saturating_sub(1)] {
            let cl = ssa.op_mut(o).clone_op(&mut map);
            ssa.op_mut(cl).insert(at);
        }
        self.yield_at(ssa, Vec::new(), at);
    }

    /// 上游 `createAsyncDispatchFunction`
    fn dispatch_function(&mut self, ssa: &mut StaticSingleAssignment<'_>, compute: &Compute) -> String {
        let ctx = &ssa.ctx().clone();
        // 组、起始块号，接着是计算函数的参数（块号作为结束块号）
        let mut inputs = alloc::vec![Cursor::fixed_type(ctx, "!async.group"), Ty::INDEX];
        inputs.extend(self.compute_types(ssa, &compute.func));
        let (name, entry, args) = self.new_func(ssa, "async_dispatch_fn", inputs);
        let at = At::End(entry);
        let c1 = self.index(ssa, 1, at);
        let c2 = self.index(ssa, 2, at);
        let (group, start, end) = (args[0], args[1], args[2]);
        let w = self.b(ssa).op(&scf::While { inits: alloc::vec![start, end], results: alloc::vec![Ty::INDEX, Ty::INDEX], ..Default::default() }, at);
        let rs = ssa.op(w).regions().to_vec();
        let before = ssa.region_mut(rs[0]).add_block();
        let (s0, e0) = (ssa.block_mut(before).add_arg(mlircontext::Ty::INDEX, None), ssa.block_mut(before).add_arg(mlircontext::Ty::INDEX, None));
        let after = ssa.region_mut(rs[1]).add_block();
        let (s1, e1) = (ssa.block_mut(after).add_arg(mlircontext::Ty::INDEX, None), ssa.block_mut(after).add_arg(mlircontext::Ty::INDEX, None));
        let bt = At::End(before);
        let d0 = self.sub(ssa, e0, s0, bt);
        let go = self.cmp(ssa, arith::CmpIPredicate::sgt, d0, c1, bt);
        self.b(ssa).op(&scf::ConditionOp { condition: go, args: alloc::vec![s0, e0], ..Default::default() }, bt);
        let a = At::End(after);
        let d1 = self.sub(ssa, e1, s1, a);
        let half = self.bin(ssa, &arith::DivSI { lhs: d1, rhs: c2, result: Ty::INDEX, ..Default::default() }, a);
        let mid = self.add(ssa, s1, half, a);
        let mut operands = args.clone();
        operands[1] = mid;
        operands[2] = e1;
        self.execute_call(ssa, &name, operands, group, a);
        self.yield_at(ssa, alloc::vec![s1, mid], a);
        let mut call_operands = alloc::vec![start];
        call_operands.extend_from_slice(&args[3..]);
        let mut b = self.b(ssa);
        b.op(&func::Call { callee: sym(ctx, &compute.func), operands: call_operands, ..Default::default() }, at);
        b.op(&func::Return::default(), at);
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
    fn async_dispatch(&mut self, ssa: &mut StaticSingleAssignment<'_>, p: &scf::ParallelOp, compute: &Compute, block_size: ValueId, block_count: ValueId, trip_counts: &[ValueId], at: At) {
        let ctx = &ssa.ctx().clone();
        let dispatch = self.dispatch_function(ssa, compute);
        let c0 = self.index(ssa, 0, at);
        let c1 = self.index(ssa, 1, at);
        let single = self.cmp(ssa, arith::CmpIPredicate::eq, block_count, c1, at);
        let (t, e) = self.if_op(ssa, single, at);
        let mut operands = alloc::vec![c0, block_size];
        operands.extend(Self::block_operands(p, trip_counts, compute));
        self.b(ssa).op(&func::Call { callee: sym(ctx, &compute.func), operands, ..Default::default() }, At::End(t));
        self.yield_at(ssa, Vec::new(), At::End(t));
        let ea = At::End(e);
        let size = self.sub(ssa, block_count, c1, ea);
        let h2 = Cursor::fixed_type(ctx, "!async.group");
        let group = self.b(ssa).value(&async_::CreateGroupOp { size, result: h2, ..Default::default() }, ea);
        let mut operands = alloc::vec![group, c0, block_count, block_size];
        operands.extend(Self::block_operands(p, trip_counts, compute));
        let mut b = self.b(ssa);
        b.op(&func::Call { callee: sym(ctx, &dispatch), operands, ..Default::default() }, ea);
        b.op(&async_::AwaitAllOp { operand: group, ..Default::default() }, ea);
        self.yield_at(ssa, Vec::new(), ea);
    }

    /// 上游 `doSequentialDispatch`
    fn sequential_dispatch(&mut self, ssa: &mut StaticSingleAssignment<'_>, p: &scf::ParallelOp, compute: &Compute, block_size: ValueId, block_count: ValueId, trip_counts: &[ValueId], at: At) {
        let ctx = &ssa.ctx().clone();
        let c0 = self.index(ssa, 0, at);
        let c1 = self.index(ssa, 1, at);
        let size = self.sub(ssa, block_count, c1, at);
        let h1 = Cursor::fixed_type(ctx, "!async.group");
        let group = self.b(ssa).value(&async_::CreateGroupOp { size, result: h1, ..Default::default() }, at);
        let (body, iv) = self.for_op(ssa, c1, block_count, c1, at);
        let mut operands = alloc::vec![iv, block_size];
        operands.extend(Self::block_operands(p, trip_counts, compute));
        self.execute_call(ssa, &compute.func, operands, group, At::End(body));
        self.yield_at(ssa, Vec::new(), At::End(body));
        let mut operands = alloc::vec![c0, block_size];
        operands.extend(Self::block_operands(p, trip_counts, compute));
        let mut b = self.b(ssa);
        b.op(&func::Call { callee: sym(ctx, &compute.func), operands, ..Default::default() }, at);
        b.op(&async_::AwaitAllOp { operand: group, ..Default::default() }, at);
    }

    #[allow(clippy::too_many_arguments)]
    fn dispatch(&mut self, ssa: &mut StaticSingleAssignment<'_>, p: &scf::ParallelOp, compute: &Compute, block_size: ValueId, block_count: ValueId, trip_counts: &[ValueId], at: At) {
        if self.pass.async_dispatch {
            self.async_dispatch(ssa, p, compute, block_size, block_count, trip_counts, at);
        } else {
            self.sequential_dispatch(ssa, p, compute, block_size, block_count, trip_counts, at);
        }
    }

    /// 上游 `AsyncParallelForRewrite::matchAndRewrite`
    fn rewrite(&mut self, ssa: &mut StaticSingleAssignment<'_>, op: OpId) {
        let Some(p) = ssa.op(op).get::<scf::ParallelOp>() else { return };
        if !p.init_vals.is_empty() {
            return;
        }
        let n = p.lower_bound.len();
        let before = At::Before(op);
        let min_task = self.index(ssa, i64::from(self.pass.min_task_size), before);
        clone_constants_into(self.cx, ssa, p.region);
        let mut trip_counts = Vec::with_capacity(n);
        for i in 0..n {
            let range = self.sub_or_fold(ssa, p.upper_bound[i], p.lower_bound[i], before);
            trip_counts.push(self.ceildiv_or_fold(ssa, range, p.step[i], before));
        }
        let mut trip_count = trip_counts[0];
        for &t in &trip_counts[1..] {
            trip_count = self.mul(ssa, trip_count, t, before);
        }
        let c0 = self.index(ssa, 0, before);
        let is_zero = self.cmp(ssa, arith::CmpIPredicate::eq, trip_count, c0, before);
        let (noop, dispatch) = self.if_op(ssa, is_zero, before);
        self.yield_at(ssa, Vec::new(), At::End(noop));
        let at = At::End(dispatch);
        let bounds = Bounds {
            trip_counts: trip_counts.iter().map(|&v| ssa.const_int(v).and_then(ApInt::as_i64)).collect(),
            lower: p.lower_bound.iter().map(|&v| ssa.const_int(v).and_then(ApInt::as_i64)).collect(),
            steps: p.step.iter().map(|&v| ssa.const_int(v).and_then(ApInt::as_i64)).collect(),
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
            self.index(ssa, i64::from(self.pass.num_workers), at)
        } else {
            self.b(ssa).value(&async_::RuntimeNumWorkerThreadsOp { result: Ty::INDEX, ..Default::default() }, at)
        };
        let mut scaling = self.f32(ssa, 8.0, at);
        for (begin, factor) in [(4, 4.0f32), (8, 2.0), (16, 1.0), (32, 0.8), (64, 0.6)] {
            let b0 = self.index(ssa, begin, at);
            let in_bracket = self.cmp(ssa, arith::CmpIPredicate::sgt, workers, b0, at);
            let f = self.f32(ssa, factor, at);
            scaling = self.bin(ssa, &arith::Select { condition: in_bracket, true_value: f, false_value: scaling, result: Ty::F32, ..Default::default() }, at);
        }
        let wi = self.bin(ssa, &arith::IndexCast { input: workers, out: Ty::I32, ..Default::default() }, at);
        let wf = self.bin(ssa, &arith::SIToFP { input: wi, out: Ty::F32, ..Default::default() }, at);
        let scaled = self.bin(ssa, &arith::MulF { lhs: scaling, rhs: wf, result: Ty::F32, ..Default::default() }, at);
        let scaled_i = self.bin(ssa, &arith::FPToSI { input: scaled, out: Ty::I32, ..Default::default() }, at);
        let scaled_workers = self.bin(ssa, &arith::IndexCast { input: scaled_i, out: Ty::INDEX, ..Default::default() }, at);
        let one = self.index(ssa, 1, at);
        let max_blocks = self.bin(ssa, &arith::MaxSI { lhs: one, rhs: scaled_workers, result: Ty::INDEX, ..Default::default() }, at);
        let bs0 = self.ceildiv(ssa, trip_count, max_blocks, at);
        let bs1 = self.bin(ssa, &arith::MaxSI { lhs: bs0, rhs: min_task, result: Ty::INDEX, ..Default::default() }, at);
        let block_size = self.bin(ssa, &arith::MinSI { lhs: trip_count, rhs: bs1, result: Ty::INDEX, ..Default::default() }, at);
        let block_count = self.ceildiv(ssa, trip_count, block_size, at);
        if unrollable > 0 {
            let iters = self.index(ssa, num_iterations[n - unrollable], at);
            let use_aligned = self.cmp(ssa, arith::CmpIPredicate::sge, block_size, iters, at);
            let (aligned_blk, default_blk) = self.if_op(ssa, use_aligned, at);
            // 块对齐版本
            let compute = self.compute_function(ssa, op, &bounds, unrollable);
            let aa = At::End(aligned_blk);
            let iters = self.index(ssa, num_iterations[n - unrollable], aa);
            let q = self.ceildiv(ssa, block_size, iters, aa);
            let aligned_size = self.mul(ssa, q, iters, aa);
            self.dispatch(ssa, &p, &compute, aligned_size, block_count, &trip_counts, aa);
            self.yield_at(ssa, Vec::new(), aa);
            // 缺省版本
            let compute = self.compute_function(ssa, op, &bounds, 0);
            let da = At::End(default_blk);
            self.dispatch(ssa, &p, &compute, block_size, block_count, &trip_counts, da);
            self.yield_at(ssa, Vec::new(), da);
            self.yield_at(ssa, Vec::new(), at);
        } else {
            let compute = self.compute_function(ssa, op, &bounds, 0);
            self.dispatch(ssa, &p, &compute, block_size, block_count, &trip_counts, at);
            self.yield_at(ssa, Vec::new(), at);
        }
        ssa.op_mut(op).erase();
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

fn sym(ctx: &Context, name: &str) -> Attr {
    ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&name)]).into()))
}
