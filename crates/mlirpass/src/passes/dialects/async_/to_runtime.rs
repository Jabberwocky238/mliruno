//! `AsyncToAsyncRuntime`（`async-to-async-runtime`）与 `AsyncFuncToAsyncRuntime`（`async-func-to-async-runtime`）：
//! 把 async 的高层 op 降成运行时 op 与协程 op（上游 `AsyncToAsyncRuntime.cpp`）。
//!
//! - 协程骨架（`setupCoroMachinery`）：函数入口块从头拆开，前面放 `async.runtime.create`（返回的 token 与各个值）、
//!   `async.coro.id`、`async.coro.begin`，再跳回原来的体；末尾加清理块（`async.coro.free`）与挂起块
//!   （`async.coro.end` + `return`），函数带上 `llvm.passthrough = ["presplitcoroutine"]`。出错块、销毁用的清理块按需建。
//! - `async-to-async-runtime`：每个 `async.execute`（后序，内层先）外提成私有函数 `@async_execute_fn`（重名加 `_<n>`）：
//!   常量先复制进 region；依赖与操作数作参数，开头逐个 `async.await`；入口块末尾挂起一次交给运行时
//!   （`coro.save` / `runtime.resume` / `coro.suspend`），原处换成对它的 `func.call`。之后协程里含 async op 的 scf
//!   降成 cf；`async.create_group` / `add_to_group` 换成运行时版本；`async.await` / `await_all` 在协程里拆块挂起等待
//!   （出错转到出错块），协程外换成阻塞等待加 `cf.assert`；协程里的 `async.yield` 写回结果并跳到清理块，
//!   `cf.assert` 改成失败时跳到出错块。
//! - `async-func-to-async-runtime`：`async.func` 换成带协程骨架的 `func.func`，`async.call` 换成 `func.call`，
//!   `async.return` 同 `async.yield`；await 等只在这些协程函数里（且不在 `async.execute` 里）改写，不做阻塞等待。

use crate::consts::{CtxBuild, Signature};
use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{AttrData, BlockId, TypeData, IdMap, IdSet, OpId, RegionId, Traits, Ty, ValueId, Context, TypeTrait};
use mlirformat::dialects::{arith, async_, cf, func};
use mlircontext::{At, Mapping, StaticSingleAssignment};
use mlirformat::{Cursor, SymbolOp, Table};

use crate::analysis::{region_postorder, used_values_defined_above};
use crate::passes::conversions::ScfToCf;
use crate::{Pass, PassError, PassRewriter};

/// 外提函数的名字前缀（上游 `kAsyncFnPrefix`）
const ASYNC_FN_PREFIX: &str = "async_execute_fn";

pub(super) fn token_ty(ctx: &Context) -> Ty {
    Cursor::fixed_type(ctx, "!async.token")
}

/// 一个协程函数的骨架（上游 `CoroMachinery`）
#[derive(Clone)]
struct Coro {
    token: Option<ValueId>,
    values: Vec<ValueId>,
    id: ValueId,
    handle: ValueId,
    entry: BlockId,
    set_error: Option<BlockId>,
    cleanup: BlockId,
    cleanup_for_destroy: Option<BlockId>,
    suspend: BlockId,
}

/// 改写用的上下文：协程函数的骨架
struct Lowering {
    coros: IdMap<OpId, Coro>,
}

impl Lowering {
    /// `op` 所在的 `func.func`
    fn func_of(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<OpId> {
        ssa.op(op).ancestors().find(|&a| ssa.op(a).is::<func::FuncOp>())
    }

    /// 上游 `setupCoroMachinery`
    fn setup(&mut self, rw: &mut PassRewriter<'_, '_>, f: OpId) {
        let ctx = rw.ctx();
        let fo = rw.ssa().op(f).get::<func::FuncOp>().expect("func.func");
        let entry = rw.ssa().region(fo.body).blocks()[0];
        let first = rw.ssa().block(entry).first_op().expect("函数体有 op");
        let original = rw.split_block(first);
        let results = match &fo.function_type {
            _ if let Some(t) = Signature::of(ctx, fo.function_type) => t.results,
            _ => Vec::new(),
        };
        let stateful = results.first().is_some_and(|t| *t == token_ty(ctx));
        let at = At::End(entry);
        let token = stateful.then(|| rw.new_value(&async_::RuntimeCreateOp { result: token_ty(ctx), ..Default::default() }, at));
        let values: Vec<ValueId> = results[usize::from(stateful)..].iter().map(|&result| rw.new_value(&async_::RuntimeCreateOp { result, ..Default::default() }, at)).collect();
        let id_ty = Cursor::fixed_type(ctx, "!async.coro.id");
        let id = rw.new_value(&async_::CoroIdOp { id: id_ty, ..Default::default() }, at);
        let handle_ty = Cursor::fixed_type(ctx, "!async.coro.handle");
        let handle = rw.new_value(&async_::CoroBeginOp { id, handle: handle_ty, ..Default::default() }, at);
        rw.create_at(&cf::Br { dest: original, ..Default::default() }, at);
        let cleanup = rw.add_block(fo.body);
        let suspend = rw.add_block(fo.body);
        rw.create_at(&async_::CoroFreeOp { id, handle, ..Default::default() }, At::End(cleanup));
        rw.create_at(&cf::Br { dest: suspend, ..Default::default() }, At::End(cleanup));
        rw.create_at(&async_::CoroEndOp { handle, ..Default::default() }, At::End(suspend));
        let ret: Vec<ValueId> = token.iter().copied().chain(values.iter().copied()).collect();
        rw.create_at(&func::Return { operands: ret, ..Default::default() }, At::End(suspend));
        let mut fo = rw.ssa().op(f).get::<func::FuncOp>().expect("func.func");
        let pass = AttrData::Array((alloc::vec![ctx.str_attr("presplitcoroutine")]).into());
        fo.attrs.retain(|a| ctx.sym_str(a.0) != "llvm.passthrough");
        fo.attrs.push((ctx.sym("llvm.passthrough"), ctx.attr(pass)));
        assert!(rw.update(f, &fo), "同一个 func.func");
        self.coros.insert(f, Coro { token, values, id, handle, entry, set_error: None, cleanup, cleanup_for_destroy: None, suspend });
    }

    /// 函数体 region 里块 `b` 的序号
    fn index_of(ssa: &StaticSingleAssignment<'_>, region: RegionId, b: BlockId) -> usize {
        assert_eq!(ssa.block(b).parent(), Some(region), "块在 region 里");
        ssa.block(b).index()
    }

    fn body(ssa: &StaticSingleAssignment<'_>, f: OpId) -> RegionId {
        ssa.op(f).regions()[0]
    }

    /// 上游 `setupSetErrorBlock`：放在清理块前
    fn set_error_block(&mut self, rw: &mut PassRewriter<'_, '_>, f: OpId) -> BlockId {
        let coro = self.coros[&f].clone();
        if let Some(b) = coro.set_error {
            return b;
        }
        let region = Self::body(rw.ssa(), f);
        let at = Self::index_of(rw.ssa(), region, coro.cleanup);
        let blk = rw.insert_block(region, at);
        for v in coro.token.iter().chain(&coro.values) {
            rw.create_at(&async_::RuntimeSetErrorOp { operand: *v, ..Default::default() }, At::End(blk));
        }
        rw.create_at(&cf::Br { dest: coro.cleanup, ..Default::default() }, At::End(blk));
        self.coros.get_mut(&f).expect("协程").set_error = Some(blk);
        blk
    }

    /// 上游 `setupCleanupForDestroyBlock`：放在挂起块前
    fn destroy_block(&mut self, rw: &mut PassRewriter<'_, '_>, f: OpId) -> BlockId {
        let coro = self.coros[&f].clone();
        if let Some(b) = coro.cleanup_for_destroy {
            return b;
        }
        let region = Self::body(rw.ssa(), f);
        let at = Self::index_of(rw.ssa(), region, coro.suspend);
        let blk = rw.insert_block(region, at);
        rw.create_at(&async_::CoroFreeOp { id: coro.id, handle: coro.handle, ..Default::default() }, At::End(blk));
        rw.create_at(&cf::Br { dest: coro.suspend, ..Default::default() }, At::End(blk));
        self.coros.get_mut(&f).expect("协程").cleanup_for_destroy = Some(blk);
        blk
    }

    /// 上游 `outlineExecuteOp`
    fn outline(&mut self, rw: &mut PassRewriter<'_, '_>, module_body: BlockId, names: &mut Names, exec: OpId) {
        let ctx = rw.ctx();
        let e = rw.ssa().op(exec).get::<async_::ExecuteOp>().expect("async.execute");
        let region = e.body_region;
        clone_constants_into(rw, region);
        let mut inputs: Vec<ValueId> = Vec::new();
        for &v in e.dependencies.iter().chain(&e.body_operands).chain(&used_values_defined_above(rw.ssa(), region)) {
            if !inputs.contains(&v) {
                inputs.push(v);
            }
        }
        let input_types: Vec<Ty> = inputs.iter().map(|&v| rw.ssa().value(v).ty()).collect();
        let output_types: Vec<Ty> = rw.ssa().op(exec).results().iter().map(|&r| rw.ssa().value(r).ty()).collect();
        let name = names.unique(ASYNC_FN_PREFIX);
        let f = rw.create_at(
            &func::FuncOp {
                sym_name: name.clone(),
                function_type: ctx.ty(TypeData::Function { inputs: input_types.clone().into(), results: output_types.clone().into() }),
                sym_visibility: Some(String::from("private")),
                ..Default::default()
            },
            At::End(module_body),
        );
        let body = Self::body(rw.ssa(), f);
        let entry = rw.add_block(body);
        let args: Vec<ValueId> = input_types.iter().map(|&t| rw.add_arg(entry, t)).collect();
        let (nd, no) = (e.dependencies.len(), e.body_operands.len());
        for &a in &args[..nd] {
            rw.create_at(&async_::AwaitOp { operand: a, result: None, ..Default::default() }, At::End(entry));
        }
        let mut unwrapped = Vec::with_capacity(no);
        for &a in &args[nd..nd + no] {
            let inner = value_inner(ctx, rw.ssa().value(a).ty());
            unwrapped.push(rw.new_value(&async_::AwaitOp { operand: a, result: inner, ..Default::default() }, At::End(entry)));
        }
        let mut map = Mapping::new();
        for (&v, &a) in inputs.iter().zip(&args) {
            map.map_value(v, a);
        }
        let src = rw.ssa().region(region).blocks()[0];
        for (&a, &u) in rw.ssa().block(src).args().to_vec().iter().zip(&unwrapped) {
            map.map_value(a, u);
        }
        for o in rw.ssa().block(src).ops().collect::<Vec<_>>() {
            rw.clone(o, &mut map, At::End(entry));
        }
        self.setup(rw, f);
        // 入口块末尾挂起一次，交给运行时
        let coro = self.coros[&f].clone();
        let br = rw.ssa().block(coro.entry).last_op().expect("入口块以 br 结尾");
        let dest = rw.ssa().op(br).get::<cf::Br>().expect("cf.br").dest;
        let at = At::End(coro.entry);
        let state_ty = Cursor::fixed_type(ctx, "!async.coro.state");
        let state = rw.new_value(&async_::CoroSaveOp { handle: coro.handle, state: state_ty, ..Default::default() }, at);
        rw.create_at(&async_::RuntimeResumeOp { handle: coro.handle, ..Default::default() }, at);
        let destroy = self.destroy_block(rw, f);
        rw.create_at(&async_::CoroSuspendOp { state, suspend_dest: coro.suspend, resume_dest: dest, cleanup_dest: destroy, ..Default::default() }, at);
        rw.erase(br);
        // 原处换成调用
        let results = output_types.clone();
        let call = rw.create_at(&func::Call { callee: ctx.symbol_ref(&name), operands: inputs, results, ..Default::default() }, At::Before(exec));
        let rs = rw.ssa().op(call).results().to_vec();
        rw.replace(exec, &rs);
    }

    /// 协程里写回结果、置可用，然后跳到清理块（`async.yield` / `async.return`）
    fn finish(&mut self, rw: &mut PassRewriter<'_, '_>, f: OpId, op: OpId, operands: &[ValueId]) {
        let coro = self.coros[&f].clone();
        for (&v, &s) in operands.iter().zip(&coro.values) {
            rw.create_at(&async_::RuntimeStoreOp { value: v, storage: s, ..Default::default() }, At::Before(op));
            rw.create_at(&async_::RuntimeSetAvailableOp { operand: s, ..Default::default() }, At::Before(op));
        }
        if let Some(t) = coro.token {
            rw.create_at(&async_::RuntimeSetAvailableOp { operand: t, ..Default::default() }, At::Before(op));
        }
        rw.create_at(&cf::Br { dest: coro.cleanup, ..Default::default() }, At::Before(op));
        rw.erase(op);
    }

    /// 上游 `AwaitOpLoweringBase`：`result` 是 `async.await` 的值结果（换成 `runtime.load`）
    fn await_op(&mut self, rw: &mut PassRewriter<'_, '_>, op: OpId, operand: ValueId, blocking: bool) {
        let ctx = rw.ctx();
        let f = Self::func_of(rw.ssa(), op);
        let in_coro = f.is_some_and(|f| self.coros.contains_key(&f));
        if !in_coro && !blocking {
            return;
        }
        let at;
        if in_coro {
            let f = f.expect("协程函数");
            let coro = self.coros[&f].clone();
            let state_ty = Cursor::fixed_type(ctx, "!async.coro.state");
            let state = rw.new_value(&async_::CoroSaveOp { handle: coro.handle, state: state_ty, ..Default::default() }, At::Before(op));
            rw.create_at(&async_::RuntimeAwaitAndResumeOp { operand, handle: coro.handle, ..Default::default() }, At::Before(op));
            let suspended = rw.ssa().op(op).parent_block().expect("在块里");
            let resume = rw.split_block(op);
            let destroy = self.destroy_block(rw, f);
            rw.create_at(&async_::CoroSuspendOp { state, suspend_dest: coro.suspend, resume_dest: resume, cleanup_dest: destroy, ..Default::default() }, At::End(suspended));
            let continuation = rw.split_block(op);
            let err = self.set_error_block(rw, f);
            let is_error = rw.new_value(&async_::RuntimeIsErrorOp { operand, is_error: Ty::I1, ..Default::default() }, At::End(resume));
            rw.create_at(&cf::CondBr { condition: is_error, true_dest: err, false_dest: continuation, ..Default::default() }, At::End(resume));
            at = At::Start(continuation);
        } else {
            rw.create_at(&async_::RuntimeAwaitOp { operand, ..Default::default() }, At::Before(op));
            let is_error = rw.new_value(&async_::RuntimeIsErrorOp { operand, is_error: Ty::I1, ..Default::default() }, At::Before(op));
            let one = rw.int_const(ctx, 1, 1, At::Before(op));
            let not_error = rw.new_value(&arith::XOrI { lhs: is_error, rhs: one, result: Ty::I1, ..Default::default() }, At::Before(op));
            rw.create_at(&cf::Assert { arg: not_error, msg: String::from("Awaited async operand is in error state"), ..Default::default() }, At::Before(op));
            at = At::Before(op);
        }
        let results = rw.ssa().op(op).results().to_vec();
        if let [r] = results[..] {
            let ty = rw.ssa().value(r).ty();
            let v = rw.new_value(&async_::RuntimeLoadOp { storage: operand, result: ty, ..Default::default() }, at);
            rw.replace(op, &[v]);
        } else {
            rw.erase(op);
        }
    }

    /// 协程里的 `cf.assert`：失败跳到出错块（上游 `AssertOpLowering`）
    fn assert_op(&mut self, rw: &mut PassRewriter<'_, '_>, f: OpId, op: OpId, arg: ValueId) {
        let prev = rw.ssa().op(op).parent_block().expect("在块里");
        let cont = rw.split_block(op);
        let err = self.set_error_block(rw, f);
        rw.create_at(&cf::CondBr { condition: arg, true_dest: cont, false_dest: err, ..Default::default() }, At::End(prev));
        rw.erase(op);
    }

    /// 改写 `op`（不是要改的什么都不做）。`blocking`：协程外的 await 改成阻塞等待；`skip_execute`：在
    /// `async.execute` 里的不改（`async-func-to-async-runtime`）
    fn lower(&mut self, rw: &mut PassRewriter<'_, '_>, op: OpId, blocking: bool, skip_execute: bool) {
        let f = Self::func_of(rw.ssa(), op);
        let in_coro = f.is_some_and(|f| self.coros.contains_key(&f));
        if skip_execute && rw.ssa().op(op).ancestors().any(|a| rw.ssa().op(a).is::<async_::ExecuteOp>()) {
            return;
        }
        if let Some(a) = rw.ssa().op(op).get::<async_::AwaitOp>() {
            self.await_op(rw, op, a.operand, blocking);
        } else if let Some(a) = rw.ssa().op(op).get::<async_::AwaitAllOp>() {
            self.await_op(rw, op, a.operand, blocking);
        } else if let Some(y) = rw.ssa().op(op).get::<async_::YieldOp>() {
            if in_coro {
                self.finish(rw, f.expect("协程函数"), op, &y.operands);
            }
        } else if let Some(a) = rw.ssa().op(op).get::<cf::Assert>() {
            if in_coro {
                self.assert_op(rw, f.expect("协程函数"), op, a.arg);
            }
        }
    }
}

/// `!async.value<T>` 的 `T`；不是时为 `None`
pub(super) fn value_inner(ctx: &Context, t: Ty) -> Option<Ty> {
    async_::ValueType::of(t, ctx).map(|v| v.value)
}

/// 上游 `cloneConstantsIntoTheRegion`：region 外定义、里面用到的常量复制到入口块开头，region 里的使用换成副本
pub(super) fn clone_constants_into(rw: &mut PassRewriter<'_, '_>, region: RegionId) {
    let entry = rw.ssa().region(region).blocks()[0];
    let first = rw.ssa().block(entry).first_op();
    for v in used_values_defined_above(rw.ssa(), region) {
        let Some(d) = rw.ssa().value(v).defining_op() else { continue };
        if !rw.ctx().has_trait(rw.ssa().op(d).data(), Traits::CONSTANT_LIKE) {
            continue;
        }
        let c = rw.clone(d, &mut Mapping::new(), first.map_or(At::End(entry), At::Before));
        let nv = rw.ssa().op(c).results()[0];
        let ops: IdSet<OpId> = region_postorder(rw.ssa(), region).into_iter().collect();
        let uses: Vec<(OpId, usize)> = rw.ssa().value(v).uses().iter().filter(|u| ops.contains(&u.op) && u.op != c).map(|u| (u.op, u.index as usize)).collect();
        for (o, i) in uses {
            rw.set_operand(o, i, nv);
        }
    }
}

/// 模块里已有的符号名，及取不重名的新名字（上游 `SymbolTable::insert` 的改名：`name`、`name_0`、`name_1` ..）
pub(super) struct Names {
    used: Vec<String>,
    counter: u32,
}

impl Names {
    pub(super) fn new(ssa: &StaticSingleAssignment<'_>, body: BlockId) -> Self {
        let symbols = Table::<dyn SymbolOp>::symbols();
        let used = ssa.block(body).ops().filter_map(|o| symbols.symbol_name(ssa, o)).collect();
        Self { used, counter: 0 }
    }

    pub(super) fn unique(&mut self, base: &str) -> String {
        let mut name = String::from(base);
        while self.used.contains(&name) {
            name = alloc::format!("{base}_{}", self.counter);
            self.counter += 1;
        }
        self.used.push(name.clone());
        name
    }
}

/// 模块体块
pub(super) fn module_body(ssa: &StaticSingleAssignment<'_>, module: OpId) -> Option<BlockId> {
    ssa.op(module).regions().first().and_then(|&r| ssa.region(r).blocks().first().copied())
}

/// `async-to-async-runtime`
#[derive(Default)]
pub struct AsyncToAsyncRuntime;

impl AsyncToAsyncRuntime {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for AsyncToAsyncRuntime {
    fn name(&self) -> &str {
        "async-to-async-runtime"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        let Some(body) = module_body(rw.ssa(), root) else { return Ok(()) };
        let mut l = Lowering { coros: IdMap::default() };
        let mut names = Names::new(rw.ssa(), body);
        let executes: Vec<OpId> = rw.ssa().op(root).postorder().into_iter().filter(|&o| rw.ssa().op(o).is::<async_::ExecuteOp>()).collect();
        for e in executes {
            if rw.ssa().op(e).exists() {
                l.outline(rw, body, &mut names, e);
            }
        }
        // 协程里含 async op 的 scf 降成 cf（先外后内）
        let scf: Vec<OpId> = rw
            .ssa()
            .op(root)
            .preorder()
            .filter(|&o| rw.ssa().op(o).name().starts_with("scf."))
            .filter(|&o| Lowering::func_of(rw.ssa(), o).is_some_and(|f| l.coros.contains_key(&f)))
            .filter(|&o| rw.ssa().op(o).preorder().skip(1).any(|x| rw.ssa().op(x).dialect() == "async"))
            .collect();
        ScfToCf::lower(rw, scf);
        for op in rw.ssa().op(root).preorder().collect::<Vec<_>>() {
            if !rw.ssa().op(op).exists() {
                continue;
            }
            if let Some(g) = rw.ssa().op(op).get::<async_::CreateGroupOp>() {
                let v = rw.new_value(&async_::RuntimeCreateGroupOp { size: g.size, result: g.result, ..Default::default() }, At::Before(op));
                rw.replace(op, &[v]);
            } else if let Some(g) = rw.ssa().op(op).get::<async_::AddToGroupOp>() {
                let v = rw.new_value(&async_::RuntimeAddToGroupOp { operand: g.operand, group: g.group, rank: Ty::INDEX, ..Default::default() }, At::Before(op));
                rw.replace(op, &[v]);
            } else {
                l.lower(rw, op, true, false);
            }
        }
        Ok(())
    }
}

/// `async-func-to-async-runtime`
#[derive(Default)]
pub struct AsyncFuncToAsyncRuntime;

impl AsyncFuncToAsyncRuntime {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for AsyncFuncToAsyncRuntime {
    fn name(&self) -> &str {
        "async-func-to-async-runtime"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        let mut l = Lowering { coros: IdMap::default() };
        // async.func → 带协程骨架的 func.func（上游 `AsyncFuncOpLowering`）
        let funcs: Vec<OpId> = rw.ssa().op(root).preorder().filter(|&o| rw.ssa().op(o).is::<async_::FuncOp>()).collect();
        for af in funcs {
            let a = rw.ssa().op(af).get::<async_::FuncOp>().expect("async.func");
            let f = rw.create_at(
                &func::FuncOp { sym_name: a.sym_name.clone(), function_type: a.function_type, sym_visibility: a.sym_visibility.clone(), arg_attrs: a.arg_attrs, res_attrs: a.res_attrs, attrs: a.attrs.clone(), ..Default::default() },
                At::Before(af),
            );
            let dst = Lowering::body(rw.ssa(), f);
            rw.splice_region(a.body, dst, 0);
            rw.erase(af);
            if !rw.ssa().region(dst).blocks().is_empty() {
                l.setup(rw, f);
            }
        }
        for op in rw.ssa().op(root).preorder().collect::<Vec<_>>() {
            if !rw.ssa().op(op).exists() {
                continue;
            }
            if let Some(c) = rw.ssa().op(op).get::<async_::CallOp>() {
                let results = c.results.clone();
                let call = rw.create_at(&func::Call { callee: c.callee, operands: c.operands, results, ..Default::default() }, At::Before(op));
                let rs = rw.ssa().op(call).results().to_vec();
                rw.replace(op, &rs);
            } else if let Some(r) = rw.ssa().op(op).get::<async_::ReturnOp>() {
                if let Some(f) = Lowering::func_of(rw.ssa(), op).filter(|f| l.coros.contains_key(f)) {
                    l.finish(rw, f, op, &r.operands);
                }
            } else {
                l.lower(rw, op, false, true);
            }
        }
        Ok(())
    }
}
