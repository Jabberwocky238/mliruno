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

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, FunctionType, IdMap, IdSet, IntoStatic, NamedAttr, OpId, RegionId, Str, Traits, Ty, Type, ValueId};
use mlirformat::dialects::{arith, async_, cf, func};
use mlirformat::{At, Cursor, Exec, Mapping, SsaCfg, SymbolOp, Table};

use crate::passes::conversions::{Build, ScfToCf};
use crate::{Pass, PassCx, PassError};

/// 外提函数的名字前缀（上游 `kAsyncFnPrefix`）
const ASYNC_FN_PREFIX: &str = "async_execute_fn";

pub(super) fn token_ty() -> Type<'static> {
    Cursor::fixed_type("!async.token")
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
struct Lowering<'c> {
    cx: PassCx<'c>,
    coros: IdMap<OpId, Coro>,
}

impl<'c> Lowering<'c> {
    fn build<'s, 'a>(&self, ssa: &'s mut SsaCfg<'a>) -> Build<'s, 'a>
    where
        'c: 's,
    {
        Build::new(ssa, self.cx.dialects())
    }

    /// `op` 所在的 `func.func`
    fn func_of(ssa: &SsaCfg<'_>, op: OpId) -> Option<OpId> {
        ssa.op(op).ancestors().find(|&a| ssa.op(a).is::<func::FuncOp>())
    }

    /// 上游 `setupCoroMachinery`
    fn setup(&mut self, ssa: &mut SsaCfg<'_>, f: OpId) {
        let fo = ssa.op(f).get::<func::FuncOp>().expect("func.func");
        let entry = ssa.region(fo.body).blocks()[0];
        let first = ssa.block(entry).first_op().expect("函数体有 op");
        let original = ssa.op_mut(first).split_block();
        let results = match &fo.function_type {
            Type::Function(t) => t.results.clone(),
            _ => Vec::new(),
        };
        let stateful = results.first().is_some_and(|t| *t == token_ty());
        let mut b = self.build(ssa);
        let at = At::End(entry);
        let result_ty = b.ssa.interners().legacy_ty(&token_ty());
        let token = stateful.then(|| b.value(&async_::RuntimeCreateOp { result: result_ty, ..Default::default() }, at));
        let values: Vec<ValueId> = results[usize::from(stateful)..].iter().map(|t| { let result = b.ssa.interners().legacy_ty(t); b.value(&async_::RuntimeCreateOp { result, ..Default::default() }, at) }).collect();
        let id_ty = b.ssa.interners().legacy_ty(&Cursor::fixed_type("!async.coro.id"));
        let id = b.value(&async_::CoroIdOp { id: id_ty, ..Default::default() }, at);
        let handle_ty = b.ssa.interners().legacy_ty(&Cursor::fixed_type("!async.coro.handle"));
        let handle = b.value(&async_::CoroBeginOp { id, handle: handle_ty, ..Default::default() }, at);
        b.op(&cf::Br { dest: original, ..Default::default() }, at);
        let cleanup = ssa.region_mut(fo.body).add_block();
        let suspend = ssa.region_mut(fo.body).add_block();
        let mut b = self.build(ssa);
        b.op(&async_::CoroFreeOp { id, handle, ..Default::default() }, At::End(cleanup));
        b.op(&cf::Br { dest: suspend, ..Default::default() }, At::End(cleanup));
        b.op(&async_::CoroEndOp { handle, ..Default::default() }, At::End(suspend));
        let ret: Vec<ValueId> = token.iter().copied().chain(values.iter().copied()).collect();
        b.op(&func::Return { operands: ret, ..Default::default() }, At::End(suspend));
        let mut fo = ssa.op(f).get::<func::FuncOp>().expect("func.func");
        let pass = Attribute::Array(alloc::vec![Attribute::Str { lit: Str::from("presplitcoroutine"), ty: None }]);
        fo.attrs.retain(|a| &*a.name != "llvm.passthrough");
        fo.attrs.push(NamedAttr { name: Str::from("llvm.passthrough"), value: Some(pass) });
        ssa.op_mut(f).update(&fo).expect("同一个 func.func");
        self.coros.insert(f, Coro { token, values, id, handle, entry, set_error: None, cleanup, cleanup_for_destroy: None, suspend });
    }

    /// 函数体 region 里块 `b` 的序号
    fn index_of(ssa: &SsaCfg<'_>, region: RegionId, b: BlockId) -> usize {
        assert_eq!(ssa.block(b).parent(), Some(region), "块在 region 里");
        ssa.block(b).index()
    }

    fn body(ssa: &SsaCfg<'_>, f: OpId) -> RegionId {
        ssa.op(f).regions()[0]
    }

    /// 上游 `setupSetErrorBlock`：放在清理块前
    fn set_error_block(&mut self, ssa: &mut SsaCfg<'_>, f: OpId) -> BlockId {
        let coro = self.coros[&f].clone();
        if let Some(b) = coro.set_error {
            return b;
        }
        let region = Self::body(ssa, f);
        let at = Self::index_of(ssa, region, coro.cleanup);
        let blk = ssa.region_mut(region).insert_block(at);
        let mut b = self.build(ssa);
        for v in coro.token.iter().chain(&coro.values) {
            b.op(&async_::RuntimeSetErrorOp { operand: *v, ..Default::default() }, At::End(blk));
        }
        b.op(&cf::Br { dest: coro.cleanup, ..Default::default() }, At::End(blk));
        self.coros.get_mut(&f).expect("协程").set_error = Some(blk);
        blk
    }

    /// 上游 `setupCleanupForDestroyBlock`：放在挂起块前
    fn destroy_block(&mut self, ssa: &mut SsaCfg<'_>, f: OpId) -> BlockId {
        let coro = self.coros[&f].clone();
        if let Some(b) = coro.cleanup_for_destroy {
            return b;
        }
        let region = Self::body(ssa, f);
        let at = Self::index_of(ssa, region, coro.suspend);
        let blk = ssa.region_mut(region).insert_block(at);
        let mut b = self.build(ssa);
        b.op(&async_::CoroFreeOp { id: coro.id, handle: coro.handle, ..Default::default() }, At::End(blk));
        b.op(&cf::Br { dest: coro.suspend, ..Default::default() }, At::End(blk));
        self.coros.get_mut(&f).expect("协程").cleanup_for_destroy = Some(blk);
        blk
    }

    /// 上游 `outlineExecuteOp`
    fn outline(&mut self, ssa: &mut SsaCfg<'_>, module_body: BlockId, names: &mut Names, exec: OpId) {
        let e = ssa.op(exec).get::<async_::ExecuteOp>().expect("async.execute");
        let region = e.body_region;
        clone_constants_into(self.cx, ssa, region);
        let mut inputs: Vec<ValueId> = Vec::new();
        for &v in e.dependencies.iter().chain(&e.body_operands).chain(&used_values_defined_above(ssa, region)) {
            if !inputs.contains(&v) {
                inputs.push(v);
            }
        }
        let input_types: Vec<Type<'static>> = inputs.iter().map(|&v| ssa.value(v).ty().clone().into_static()).collect();
        let output_types: Vec<Type<'static>> = ssa.op(exec).results().iter().map(|&r| ssa.value(r).ty().clone().into_static()).collect();
        let name = names.unique(ASYNC_FN_PREFIX);
        let f = self.build(ssa).op(
            &func::FuncOp {
                sym_name: name.clone(),
                function_type: Type::Function(Box::new(FunctionType { inputs: input_types.clone(), results: output_types.clone() })),
                sym_visibility: Some(String::from("private")),
                ..Default::default()
            },
            At::End(module_body),
        );
        let body = Self::body(ssa, f);
        let entry = ssa.region_mut(body).add_block();
        let args: Vec<ValueId> = input_types.iter().map(|t| ssa.block_mut(entry).add_arg(t.clone(), None)).collect();
        let (nd, no) = (e.dependencies.len(), e.body_operands.len());
        let mut b = self.build(ssa);
        for &a in &args[..nd] {
            b.op(&async_::AwaitOp { operand: a, result: None, ..Default::default() }, At::End(entry));
        }
        let mut unwrapped = Vec::with_capacity(no);
        for &a in &args[nd..nd + no] {
            let inner = value_inner(b.ssa.value(a).ty()).map(|t| b.ssa.interners().legacy_ty(&t));
            unwrapped.push(b.value(&async_::AwaitOp { operand: a, result: inner, ..Default::default() }, At::End(entry)));
        }
        let mut map = Mapping::new();
        for (&v, &a) in inputs.iter().zip(&args) {
            map.map_value(v, a);
        }
        let src = ssa.region(region).blocks()[0];
        for (&a, &u) in ssa.block(src).args().to_vec().iter().zip(&unwrapped) {
            map.map_value(a, u);
        }
        for o in ssa.block(src).ops().collect::<Vec<_>>() {
            let c = ssa.op_mut(o).clone_op(&mut map);
            ssa.op_mut(c).insert(At::End(entry));
        }
        self.setup(ssa, f);
        // 入口块末尾挂起一次，交给运行时
        let coro = self.coros[&f].clone();
        let br = ssa.block(coro.entry).last_op().expect("入口块以 br 结尾");
        let dest = ssa.op(br).get::<cf::Br>().expect("cf.br").dest;
        let at = At::End(coro.entry);
        let mut b = self.build(ssa);
        let state_ty = b.ssa.interners().legacy_ty(&Cursor::fixed_type("!async.coro.state"));
        let state = b.value(&async_::CoroSaveOp { handle: coro.handle, state: state_ty, ..Default::default() }, at);
        b.op(&async_::RuntimeResumeOp { handle: coro.handle, ..Default::default() }, at);
        let destroy = self.destroy_block(ssa, f);
        self.build(ssa).op(&async_::CoroSuspendOp { state, suspend_dest: coro.suspend, resume_dest: dest, cleanup_dest: destroy, ..Default::default() }, at);
        ssa.op_mut(br).erase();
        // 原处换成调用
        let results = output_types.iter().map(|t| ssa.interners().legacy_ty(t)).collect();
        let call = self.build(ssa).op(&func::Call { callee: Attribute::SymbolRef(alloc::vec![Str::from(name)]), operands: inputs, results, ..Default::default() }, At::Before(exec));
        let rs = ssa.op(call).results().to_vec();
        ssa.op_mut(exec).replace(&rs);
    }

    /// 协程里写回结果、置可用，然后跳到清理块（`async.yield` / `async.return`）
    fn finish(&mut self, ssa: &mut SsaCfg<'_>, f: OpId, op: OpId, operands: &[ValueId]) {
        let coro = self.coros[&f].clone();
        let mut b = self.build(ssa);
        for (&v, &s) in operands.iter().zip(&coro.values) {
            b.op(&async_::RuntimeStoreOp { value: v, storage: s, ..Default::default() }, At::Before(op));
            b.op(&async_::RuntimeSetAvailableOp { operand: s, ..Default::default() }, At::Before(op));
        }
        if let Some(t) = coro.token {
            b.op(&async_::RuntimeSetAvailableOp { operand: t, ..Default::default() }, At::Before(op));
        }
        b.op(&cf::Br { dest: coro.cleanup, ..Default::default() }, At::Before(op));
        ssa.op_mut(op).erase();
    }

    /// 上游 `AwaitOpLoweringBase`：`result` 是 `async.await` 的值结果（换成 `runtime.load`）
    fn await_op(&mut self, ssa: &mut SsaCfg<'_>, op: OpId, operand: ValueId, blocking: bool) {
        let f = Self::func_of(ssa, op);
        let in_coro = f.is_some_and(|f| self.coros.contains_key(&f));
        if !in_coro && !blocking {
            return;
        }
        let at;
        if in_coro {
            let f = f.expect("协程函数");
            let coro = self.coros[&f].clone();
            let mut b = self.build(ssa);
            let state_ty = b.ssa.interners().legacy_ty(&Cursor::fixed_type("!async.coro.state"));
            let state = b.value(&async_::CoroSaveOp { handle: coro.handle, state: state_ty, ..Default::default() }, At::Before(op));
            b.op(&async_::RuntimeAwaitAndResumeOp { operand, handle: coro.handle, ..Default::default() }, At::Before(op));
            let suspended = ssa.op(op).parent_block().expect("在块里");
            let resume = ssa.op_mut(op).split_block();
            let destroy = self.destroy_block(ssa, f);
            self.build(ssa).op(&async_::CoroSuspendOp { state, suspend_dest: coro.suspend, resume_dest: resume, cleanup_dest: destroy, ..Default::default() }, At::End(suspended));
            let continuation = ssa.op_mut(op).split_block();
            let err = self.set_error_block(ssa, f);
            let mut b = self.build(ssa);
            let is_error = b.value(&async_::RuntimeIsErrorOp { operand, is_error: Ty::I1, ..Default::default() }, At::End(resume));
            b.op(&cf::CondBr { condition: is_error, true_dest: err, false_dest: continuation, ..Default::default() }, At::End(resume));
            at = At::Start(continuation);
        } else {
            let mut b = self.build(ssa);
            b.op(&async_::RuntimeAwaitOp { operand, ..Default::default() }, At::Before(op));
            let is_error = b.value(&async_::RuntimeIsErrorOp { operand, is_error: Ty::I1, ..Default::default() }, At::Before(op));
            let one = b.value(&arith::Constant { value: Attribute::Bool(true), result: Type::I1, ..Default::default() }, At::Before(op));
            let not_error = b.value(&arith::XOrI { lhs: is_error, rhs: one, result: Type::I1, ..Default::default() }, At::Before(op));
            b.op(&cf::Assert { arg: not_error, msg: String::from("Awaited async operand is in error state"), ..Default::default() }, At::Before(op));
            at = At::Before(op);
        }
        let results = ssa.op(op).results().to_vec();
        if let [r] = results[..] {
            let ty = ssa.value(r).ty().clone().into_static();
            let h1 = ssa.interners().legacy_ty(&ty);
            let v = self.build(ssa).value(&async_::RuntimeLoadOp { storage: operand, result: h1, ..Default::default() }, at);
            ssa.op_mut(op).replace(&[v]);
        } else {
            ssa.op_mut(op).erase();
        }
    }

    /// 协程里的 `cf.assert`：失败跳到出错块（上游 `AssertOpLowering`）
    fn assert_op(&mut self, ssa: &mut SsaCfg<'_>, f: OpId, op: OpId, arg: ValueId) {
        let prev = ssa.op(op).parent_block().expect("在块里");
        let cont = ssa.op_mut(op).split_block();
        let err = self.set_error_block(ssa, f);
        self.build(ssa).op(&cf::CondBr { condition: arg, true_dest: cont, false_dest: err, ..Default::default() }, At::End(prev));
        ssa.op_mut(op).erase();
    }

    /// 改写 `op`（不是要改的什么都不做）。`blocking`：协程外的 await 改成阻塞等待；`skip_execute`：在
    /// `async.execute` 里的不改（`async-func-to-async-runtime`）
    fn lower(&mut self, ssa: &mut SsaCfg<'_>, op: OpId, blocking: bool, skip_execute: bool) {
        let f = Self::func_of(ssa, op);
        let in_coro = f.is_some_and(|f| self.coros.contains_key(&f));
        if skip_execute && ssa.op(op).ancestors().any(|a| ssa.op(a).is::<async_::ExecuteOp>()) {
            return;
        }
        if let Some(a) = ssa.op(op).get::<async_::AwaitOp>() {
            self.await_op(ssa, op, a.operand, blocking);
        } else if let Some(a) = ssa.op(op).get::<async_::AwaitAllOp>() {
            self.await_op(ssa, op, a.operand, blocking);
        } else if let Some(y) = ssa.op(op).get::<async_::YieldOp>() {
            if in_coro {
                self.finish(ssa, f.expect("协程函数"), op, &y.operands);
            }
        } else if let Some(a) = ssa.op(op).get::<cf::Assert>() {
            if in_coro {
                self.assert_op(ssa, f.expect("协程函数"), op, a.arg);
            }
        }
    }
}

/// `!async.value<T>` 的 `T`；不是时为 `None`
fn value_inner(t: &Type<'_>) -> Option<Type<'static>> {
    let Type::Extended(e) = t else { return None };
    if &*e.name != "async.value" {
        return None;
    }
    if let Some(Attribute::Type(t)) = e.params.first() {
        return Some(t.clone().into_static());
    }
    let body = e.body.as_deref()?.trim();
    Some(Cursor::fixed_type(body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body)))
}

/// region 里（含嵌套）的 op，后序（上游 `Region::walk` 的缺省次序）
fn region_postorder(ssa: &SsaCfg<'_>, region: RegionId) -> Vec<OpId> {
    let mut out = Vec::new();
    for &b in ssa.region(region).blocks() {
        for o in ssa.block(b).ops() {
            out.extend(ssa.op(o).postorder());
        }
    }
    out
}

/// 上游 `getUsedValuesDefinedAbove`：region 里用到、在它外面（外层 region）定义的值，按后序遍历时第一次用到的次序
pub(super) fn used_values_defined_above(ssa: &SsaCfg<'_>, region: RegionId) -> Vec<ValueId> {
    let inside: IdSet<RegionId> = region_postorder(ssa, region).iter().flat_map(|&o| ssa.op(o).regions().to_vec()).chain(core::iter::once(region)).collect();
    let mut out = Vec::new();
    for o in region_postorder(ssa, region) {
        for &v in ssa.op(o).operands() {
            let defined_in = ssa.value(v).block().and_then(|b| ssa.block(b).parent());
            if defined_in.is_some_and(|r| !inside.contains(&r)) && !out.contains(&v) {
                out.push(v);
            }
        }
    }
    out
}

/// 上游 `cloneConstantsIntoTheRegion`：region 外定义、里面用到的常量复制到入口块开头，region 里的使用换成副本
pub(super) fn clone_constants_into(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, region: RegionId) {
    let entry = ssa.region(region).blocks()[0];
    let first = ssa.block(entry).first_op();
    for v in used_values_defined_above(ssa, region) {
        let Some(d) = ssa.value(v).defining_op() else { continue };
        if !cx.ctx().has_trait(ssa.op(d).data(), Traits::CONSTANT_LIKE) {
            continue;
        }
        let c = ssa.op_mut(d).clone_op(&mut Mapping::new());
        ssa.op_mut(c).insert(first.map_or(At::End(entry), At::Before));
        let nv = ssa.op(c).result(0);
        let ops: IdSet<OpId> = region_postorder(ssa, region).into_iter().collect();
        let uses: Vec<(OpId, usize)> = ssa.value(v).uses().iter().filter(|u| ops.contains(&u.op) && u.op != c).map(|u| (u.op, u.index as usize)).collect();
        for (o, i) in uses {
            ssa.op_mut(o).set_operand(i, nv);
        }
    }
}

/// 模块里已有的符号名，及取不重名的新名字（上游 `SymbolTable::insert` 的改名：`name`、`name_0`、`name_1` ..）
pub(super) struct Names {
    used: Vec<String>,
    counter: u32,
}

impl Names {
    pub(super) fn new(ssa: &SsaCfg<'_>, body: BlockId) -> Self {
        let symbols = Table::<dyn SymbolOp>::symbols();
        let used = ssa.block(body).ops().filter_map(|o| symbols.symbol_name(ssa.op(o))).collect();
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
pub(super) fn module_body(ssa: &SsaCfg<'_>, module: OpId) -> Option<BlockId> {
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

impl Pass for AsyncToAsyncRuntime {
    fn name(&self) -> &str {
        "async-to-async-runtime"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let Some(body) = module_body(ssa, root) else { return Ok(()) };
        let mut l = Lowering { cx, coros: IdMap::default() };
        let mut names = Names::new(ssa, body);
        let executes: Vec<OpId> = ssa.op(root).postorder().into_iter().filter(|&o| ssa.op(o).is::<async_::ExecuteOp>()).collect();
        for e in executes {
            if ssa.op(e).exists() {
                l.outline(ssa, body, &mut names, e);
            }
        }
        // 协程里含 async op 的 scf 降成 cf（先外后内）
        let scf: Vec<OpId> = ssa
            .op(root)
            .preorder()
            .filter(|&o| ssa.op(o).name().starts_with("scf."))
            .filter(|&o| Lowering::func_of(ssa, o).is_some_and(|f| l.coros.contains_key(&f)))
            .filter(|&o| ssa.op(o).preorder().skip(1).any(|x| ssa.op(x).dialect() == "async"))
            .collect();
        ScfToCf::lower(cx, ssa, scf);
        for op in ssa.op(root).preorder().collect::<Vec<_>>() {
            if !ssa.op(op).exists() {
                continue;
            }
            if let Some(g) = ssa.op(op).get::<async_::CreateGroupOp>() {
                let v = l.build(ssa).value(&async_::RuntimeCreateGroupOp { size: g.size, result: g.result.clone(), ..Default::default() }, At::Before(op));
                ssa.op_mut(op).replace(&[v]);
            } else if let Some(g) = ssa.op(op).get::<async_::AddToGroupOp>() {
                let v = l.build(ssa).value(&async_::RuntimeAddToGroupOp { operand: g.operand, group: g.group, rank: Ty::INDEX, ..Default::default() }, At::Before(op));
                ssa.op_mut(op).replace(&[v]);
            } else {
                l.lower(ssa, op, true, false);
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

impl Pass for AsyncFuncToAsyncRuntime {
    fn name(&self) -> &str {
        "async-func-to-async-runtime"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, root: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let mut l = Lowering { cx, coros: IdMap::default() };
        // async.func → 带协程骨架的 func.func（上游 `AsyncFuncOpLowering`）
        let funcs: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<async_::FuncOp>()).collect();
        for af in funcs {
            let a = ssa.op(af).get::<async_::FuncOp>().expect("async.func");
            let f = l.build(ssa).op(
                &func::FuncOp { sym_name: a.sym_name.clone(), function_type: a.function_type.clone(), sym_visibility: a.sym_visibility.clone(), arg_attrs: a.arg_attrs.clone(), res_attrs: a.res_attrs.clone(), attrs: a.attrs.clone(), ..Default::default() },
                At::Before(af),
            );
            let dst = Lowering::body(ssa, f);
            ssa.region_mut(a.body).splice(dst, 0);
            ssa.op_mut(af).erase();
            if !ssa.region(dst).blocks().is_empty() {
                l.setup(ssa, f);
            }
        }
        for op in ssa.op(root).preorder().collect::<Vec<_>>() {
            if !ssa.op(op).exists() {
                continue;
            }
            if let Some(c) = ssa.op(op).get::<async_::CallOp>() {
                let results = c.results.iter().map(|t| ssa.interners().legacy_ty(ssa.interners().legacy_type(*t))).collect();
                let call = l.build(ssa).op(&func::Call { callee: c.callee.clone(), operands: c.operands.clone(), results, ..Default::default() }, At::Before(op));
                let rs = ssa.op(call).results().to_vec();
                ssa.op_mut(op).replace(&rs);
            } else if let Some(r) = ssa.op(op).get::<async_::ReturnOp>() {
                if let Some(f) = Lowering::func_of(ssa, op).filter(|f| l.coros.contains_key(f)) {
                    l.finish(ssa, f, op, &r.operands);
                }
            } else {
                l.lower(ssa, op, false, true);
            }
        }
        Ok(())
    }
}
