//! `async-to-async-runtime` (upstream `AsyncToAsyncRuntime.cpp`): each `async.execute` outlined
//! to a coroutine function (`async_execute_fn`) the runtime resumes; then the high level async
//! ops lowered to `async.runtime` ops: awaits suspension points inside the coroutines and blocking
//! waits outside them, yields the async results stored, asserts branches into the coroutine's
//! error block
//!
//! The scf ops holding async ops of a coroutine are lowered to cf first, by convert-scf-to-cf's
//! patterns.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{At, Attribute, BlockId, Contains, Def, Error, Extended, FunctionType, IntoStatic, Mapping, NamedAttr, OpId, RegionId, Type, ValueId, SSA};
use mlirformat::{arith, cf, func, r#async as asy, Read};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::conversion::{ScfCfRegistry, ScfToCfPatterns};
use crate::rewrite::{Rewriter, Selection};
use crate::symbols::find_symbol;

/// The ops the pass looks at or makes
pub(crate) trait AsyncRuntimeRegistry<'a>:
    mlirformat::Registry<'a>
    + ScfCfRegistry<'a>
    + Contains<asy::ExecuteOp<'a>> + Contains<asy::RuntimeCreateOp<'a>> + Contains<asy::CoroIdOp<'a>> + Contains<asy::CoroBeginOp<'a>> + Contains<asy::CoroFreeOp<'a>> + Contains<asy::CoroEndOp<'a>> + Contains<asy::RuntimeSetErrorOp<'a>> + Contains<asy::CoroSaveOp<'a>> + Contains<asy::RuntimeResumeOp<'a>> + Contains<asy::CoroSuspendOp<'a>> + Contains<asy::AwaitOp<'a>> + Contains<asy::AwaitAllOp<'a>> + Contains<asy::YieldOp<'a>> + Contains<asy::CreateGroupOp<'a>> + Contains<asy::AddToGroupOp<'a>> + Contains<asy::RuntimeCreateGroupOp<'a>> + Contains<asy::RuntimeAddToGroupOp<'a>> + Contains<asy::RuntimeAwaitOp<'a>> + Contains<asy::RuntimeIsErrorOp<'a>> + Contains<asy::RuntimeAwaitAndResumeOp<'a>> + Contains<asy::RuntimeStoreOp<'a>> + Contains<asy::RuntimeSetAvailableOp<'a>> + Contains<asy::RuntimeLoadOp<'a>>
    + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<cf::Assert<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>> + Contains<func::Call<'a>> + Contains<arith::Constant<'a>> + Contains<arith::XOrI<'a>>
{
}

impl<'a, O> AsyncRuntimeRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + ScfCfRegistry<'a>
        + Contains<asy::ExecuteOp<'a>> + Contains<asy::RuntimeCreateOp<'a>> + Contains<asy::CoroIdOp<'a>> + Contains<asy::CoroBeginOp<'a>> + Contains<asy::CoroFreeOp<'a>> + Contains<asy::CoroEndOp<'a>> + Contains<asy::RuntimeSetErrorOp<'a>> + Contains<asy::CoroSaveOp<'a>> + Contains<asy::RuntimeResumeOp<'a>> + Contains<asy::CoroSuspendOp<'a>> + Contains<asy::AwaitOp<'a>> + Contains<asy::AwaitAllOp<'a>> + Contains<asy::YieldOp<'a>> + Contains<asy::CreateGroupOp<'a>> + Contains<asy::AddToGroupOp<'a>> + Contains<asy::RuntimeCreateGroupOp<'a>> + Contains<asy::RuntimeAddToGroupOp<'a>> + Contains<asy::RuntimeAwaitOp<'a>> + Contains<asy::RuntimeIsErrorOp<'a>> + Contains<asy::RuntimeAwaitAndResumeOp<'a>> + Contains<asy::RuntimeStoreOp<'a>> + Contains<asy::RuntimeSetAvailableOp<'a>> + Contains<asy::RuntimeLoadOp<'a>>
        + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>> + Contains<cf::Assert<'a>> + Contains<func::FuncOp<'a>> + Contains<func::Return<'a>> + Contains<func::Call<'a>> + Contains<arith::Constant<'a>> + Contains<arith::XOrI<'a>>
{
}

/// `CoroMachinery`: the blocks and values of a function made a coroutine
#[derive(Clone)]
struct Coro {
    func: OpId,
    token: Option<ValueId>,
    values: Vec<ValueId>,
    id: ValueId,
    handle: ValueId,
    entry: BlockId,
    set_error: Option<BlockId>,
    cleanup: BlockId,
    destroy: Option<BlockId>,
    suspend: BlockId,
}

fn ext<'a>(name: &str) -> Type<'a> {
    Type::Extended(Box::new(Extended { name: String::from(name).into(), body: None, params: Vec::new() }))
}

fn is_ext(t: &Type<'_>, name: &str) -> bool {
    matches!(t, Type::Extended(e) if e.name == name)
}

/// `!async.value<T>`'s `T`
fn payload<'a>(t: &Type<'_>) -> Option<Type<'a>> {
    match t {
        Type::Extended(e) if e.name == "async.value" => <Type<'_> as Read<'_>>::from_text(e.inner()?).ok().map(IntoStatic::into_static),
        _ => None,
    }
}

fn types<'a, O: AsyncRuntimeRegistry<'a>>(ssa: &SSA<'a, O>, vs: &[ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| ssa.value_type(*v).clone()).collect()
}

fn br<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, dest: BlockId) {
    rw.create(cf::Br::default(), cf::Br::state(cf::BrParts { dest, dest_operands: Vec::new(), dest_types: Vec::new() }, Vec::new(), None));
}

/// The `func.func` `op` is in
fn parent_func<'a, O: AsyncRuntimeRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<OpId> {
    ssa.ancestors(op).find(|p| ssa.get::<func::FuncOp<'a>>(*p).is_some())
}

/// A new block of `before`'s region placed before it (`anchor`: an op the change is recorded on)
fn block_before<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, anchor: OpId, before: BlockId) -> BlockId {
    let Some(region) = rw.ssa().block_parent(before) else { return before };
    let pos = rw.ssa().blocks(region).iter().position(|b| *b == before).unwrap_or(0);
    rw.modify(anchor, |s| s.insert_block(region, pos))
}

fn put_value<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, result: Type<'a>) -> ValueId {
    rw.put(asy::RuntimeCreateOp::default(), asy::RuntimeCreateOp::state(asy::RuntimeCreateOpParts { result }, Vec::new(), None))
}

/// `setupCoroMachinery`: a new entry block making the async results, the coroutine id and
/// handle, then branching to the old entry; a cleanup block freeing the coroutine and a suspend
/// block ending it, returning the async results
fn setup<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, f: OpId) -> Option<Coro> {
    let fop = rw.ssa().get::<func::FuncOp<'a>>(f)?.clone();
    let Type::Function(fty) = &fop.function_type else { return None };
    let results = fty.results.clone();
    let region = rw.ssa().regions(f)[0];
    let entry = *rw.ssa().blocks(region).first()?;
    let original = match rw.ssa().first_op(entry) {
        Some(first) => rw.split_block(first),
        None => rw.modify(f, |s| s.insert_block(region, 1)),
    };
    rw.set_start(entry);
    let stateful = results.first().is_some_and(|t| is_ext(t, "async.token"));
    let token = stateful.then(|| put_value(rw, ext("async.token")));
    let values: Vec<ValueId> = results.iter().skip(usize::from(stateful)).map(|t| put_value(rw, t.clone())).collect();
    let id = rw.put(asy::CoroIdOp::default(), asy::CoroIdOp::state(asy::CoroIdOpParts { id: ext("async.coro.id") }, Vec::new(), None));
    let handle = rw.put(asy::CoroBeginOp::default(), asy::CoroBeginOp::state(asy::CoroBeginOpParts { id, id_ty: ext("async.coro.id"), handle: ext("async.coro.handle") }, Vec::new(), None));
    br(rw, original);
    let cleanup = rw.create_block(region, &[]);
    let suspend = rw.create_block(region, &[]);
    rw.set_start(cleanup);
    rw.create(asy::CoroFreeOp::default(), asy::CoroFreeOp::state(asy::CoroFreeOpParts { id, handle, id_ty: ext("async.coro.id"), handle_ty: ext("async.coro.handle") }, Vec::new(), None));
    br(rw, suspend);
    rw.set_start(suspend);
    rw.create(asy::CoroEndOp::default(), asy::CoroEndOp::state(asy::CoroEndOpParts { handle, handle_ty: ext("async.coro.handle") }, Vec::new(), None));
    let ret: Vec<ValueId> = token.into_iter().chain(values.iter().copied()).collect();
    let tys = types(rw.ssa(), &ret);
    rw.create(func::Return::default(), func::Return::state(func::ReturnParts { operands: ret, types: tys }, Vec::new(), None));
    rw.modify(f, |s| {
        let attrs = s.attrs_mut(f);
        attrs.retain(|a| &*a.name != "llvm.passthrough");
        attrs.push(NamedAttr { name: "llvm.passthrough".into(), value: Some(Attribute::Array(vec![Attribute::str("presplitcoroutine")])) });
    });
    Some(Coro { func: f, token, values, id, handle, entry, set_error: None, cleanup, destroy: None, suspend })
}

/// `setupSetErrorBlock`: the block, before the cleanup, setting the async results to error
fn set_error_block<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, c: &mut Coro) -> BlockId {
    if let Some(b) = c.set_error {
        return b;
    }
    let b = block_before(rw, c.func, c.cleanup);
    let saved = rw.insertion();
    rw.set_start(b);
    for v in c.token.into_iter().chain(c.values.iter().copied()) {
        let operand_ty = rw.ssa().value_type(v).clone();
        rw.create(asy::RuntimeSetErrorOp::default(), asy::RuntimeSetErrorOp::state(asy::RuntimeSetErrorOpParts { operand: v, operand_ty }, Vec::new(), None));
    }
    br(rw, c.cleanup);
    if let Some(at) = saved {
        rw.set_insertion(at);
    }
    c.set_error = Some(b);
    b
}

/// `setupCleanupForDestroyBlock`: the block, before the suspend block, freeing the coroutine
/// destroyed at a suspension point
fn destroy_block<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, c: &mut Coro) -> BlockId {
    if let Some(b) = c.destroy {
        return b;
    }
    let b = block_before(rw, c.func, c.suspend);
    let saved = rw.insertion();
    rw.set_start(b);
    rw.create(asy::CoroFreeOp::default(), asy::CoroFreeOp::state(asy::CoroFreeOpParts { id: c.id, handle: c.handle, id_ty: ext("async.coro.id"), handle_ty: ext("async.coro.handle") }, Vec::new(), None));
    br(rw, c.suspend);
    if let Some(at) = saved {
        rw.set_insertion(at);
    }
    c.destroy = Some(b);
    b
}

fn region_within<'a, O: AsyncRuntimeRegistry<'a>>(ssa: &SSA<'a, O>, mut r: RegionId, of: RegionId) -> bool {
    loop {
        if r == of {
            return true;
        }
        match ssa.region_parent(r).and_then(|o| ssa.parent_block(o)).and_then(|b| ssa.block_parent(b)) {
            Some(up) => r = up,
            None => return false,
        }
    }
}

fn op_within<'a, O: AsyncRuntimeRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, region: RegionId) -> bool {
    ssa.parent_block(op).and_then(|b| ssa.block_parent(b)).is_some_and(|r| region_within(ssa, r, region))
}

/// The values used in `region` made outside it, in the order a post-order walk meets them
fn defined_above<'a, O: AsyncRuntimeRegistry<'a>>(ssa: &SSA<'a, O>, region: RegionId) -> Vec<ValueId> {
    let within = |v: ValueId| match ssa.def(v) {
        Def::Result(o, _) => op_within(ssa, o, region),
        Def::Arg(b, _) => ssa.block_parent(b).is_some_and(|r| region_within(ssa, r, region)),
        Def::Forward => false,
    };
    let mut out = Vec::new();
    for b in ssa.blocks(region) {
        for o in ssa.block_ops(*b) {
            for op in ssa.postorder(o) {
                for v in ssa.operands(op) {
                    if !within(*v) && !out.contains(v) {
                        out.push(*v);
                    }
                }
            }
        }
    }
    out
}

/// The name `base` free in `module`, else of the first `base_N` free
fn unique_name<'a, O: AsyncRuntimeRegistry<'a>>(ssa: &SSA<'a, O>, module: OpId, base: &str) -> String {
    if find_symbol(ssa, module, base).is_none() {
        return String::from(base);
    }
    (0..).map(|i| format!("{base}_{i}")).find(|n| find_symbol(ssa, module, n).is_none()).unwrap_or_default()
}

/// `outlineExecuteOp`: `e`'s body a private coroutine function awaiting its dependencies and
/// operands, suspended at its start and resumed by the runtime; `e` a call of it
fn outline<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, module: OpId, e: OpId) -> Result<Coro, Error> {
    let p = asy::ExecuteOp::parts(rw.ssa(), e);
    let region = p.body_region;
    let first = *rw.ssa().blocks(region).first().ok_or_else(|| Error(String::from("async.execute of no block")))?;
    // cloneConstantsIntoTheRegion
    let captures = defined_above(rw.ssa(), region);
    let mut cloned_at = rw.ssa().first_op(first);
    for v in captures {
        let Some(d) = rw.ssa().defining_op(v) else { continue };
        if !rw.ssa().spec(d).traits.set.constant_like {
            continue;
        }
        rw.set_insertion(cloned_at.map_or(At::End(first), At::Before));
        let c = rw.clone_op(d, &mut Mapping::default());
        cloned_at = rw.ssa().next_op(c);
        let pairs: Vec<(ValueId, ValueId)> = rw.ssa().results(d).iter().copied().zip(rw.ssa().results(c).iter().copied()).collect();
        for (o, n) in pairs {
            let inside: Vec<OpId> = rw.ssa().uses(o).iter().map(|u| u.op).filter(|u| op_within(rw.ssa(), *u, region)).collect();
            rw.replace_uses_if(o, n, |u| inside.contains(&u.op));
        }
    }
    let mut inputs: Vec<ValueId> = Vec::new();
    for v in p.dependencies.iter().chain(&p.body_operands).copied().chain(defined_above(rw.ssa(), region)) {
        if !inputs.contains(&v) {
            inputs.push(v);
        }
    }
    let input_types = types(rw.ssa(), &inputs);
    let output_types = types(rw.ssa(), rw.ssa().results(e));
    let name = unique_name(rw.ssa(), module, "async_execute_fn");
    let Some(&top) = rw.ssa().regions(module).first().and_then(|r| rw.ssa().blocks(*r).first()) else { return Err(Error(String::from("a module of no block"))) };
    rw.set_end(top);
    let fregion = rw.modify(e, |s| s.create_region());
    let fty = Type::Function(Box::new(FunctionType { inputs: input_types.clone(), results: output_types.clone() }));
    let f = rw.create(func::FuncOp { sym_name: name.clone(), function_type: fty, sym_visibility: Some(String::from("private")), ..Default::default() }, func::FuncOp::state(func::FuncOpParts { body: fregion, __lifetime: core::marker::PhantomData }, Vec::new(), None));
    let fr = rw.ssa().regions(f)[0];
    let fentry = rw.create_block(fr, &input_types);
    let args: Vec<ValueId> = rw.ssa().args(fentry).to_vec();
    rw.set_end(fentry);
    let nd = p.dependencies.len();
    for a in &args[..nd] {
        let operand_ty = rw.ssa().value_type(*a).clone();
        rw.create(asy::AwaitOp::default(), asy::AwaitOp::state(asy::AwaitOpParts { operand: *a, operand_ty, result: Vec::new() }, Vec::new(), None));
    }
    let mut unwrapped = Vec::new();
    for a in &args[nd..nd + p.body_operands.len()] {
        let operand_ty = rw.ssa().value_type(*a).clone();
        let result: Vec<Type<'a>> = payload(&operand_ty).into_iter().collect();
        let aw = rw.create(asy::AwaitOp::default(), asy::AwaitOp::state(asy::AwaitOpParts { operand: *a, operand_ty, result }, Vec::new(), None));
        unwrapped.push(rw.ssa().results(aw).first().copied().unwrap_or(*a));
    }
    let mut map = Mapping::default();
    for (i, a) in inputs.iter().zip(&args) {
        map.map_value(*i, *a);
    }
    for (ba, u) in rw.ssa().args(first).to_vec().into_iter().zip(unwrapped) {
        map.map_value(ba, u);
    }
    for o in rw.ssa().block_ops(first).collect::<Vec<_>>() {
        rw.clone_op(o, &mut map);
    }
    let mut coro = setup(rw, f).ok_or_else(|| Error(String::from("no coroutine of the outlined function")))?;
    let Some(branch) = rw.ssa().last_op(coro.entry) else { return Err(Error(String::from("the entry's branch"))) };
    let dest = rw.ssa().successors(branch)[0];
    rw.set_before(branch);
    let state = rw.put(asy::CoroSaveOp::default(), asy::CoroSaveOp::state(asy::CoroSaveOpParts { handle: coro.handle, handle_ty: ext("async.coro.handle"), state: ext("async.coro.state") }, Vec::new(), None));
    rw.create(asy::RuntimeResumeOp::default(), asy::RuntimeResumeOp::state(asy::RuntimeResumeOpParts { handle: coro.handle, handle_ty: ext("async.coro.handle") }, Vec::new(), None));
    let destroy = destroy_block(rw, &mut coro);
    rw.set_before(branch);
    let parts = asy::CoroSuspendOpParts { state, suspend_dest: coro.suspend, resume_dest: dest, cleanup_dest: destroy, state_ty: ext("async.coro.state") };
    rw.create(asy::CoroSuspendOp::default(), asy::CoroSuspendOp::state(parts, Vec::new(), None));
    rw.erase_op(branch);
    rw.set_before(e);
    let arg_types = types(rw.ssa(), &inputs);
    let call = rw.create(func::Call { callee: Attribute::SymbolRef(vec![name.into()]), ..Default::default() }, func::Call::state(func::CallParts { operands: inputs, arg_types, results: output_types }, Vec::new(), None));
    let results: Vec<ValueId> = rw.ssa().results(call).to_vec();
    rw.replace_op(e, &results);
    Ok(coro)
}

/// Whether `op` holds an async op of a coroutine
fn holds_async_in_coroutine<'a, O: AsyncRuntimeRegistry<'a>>(ssa: &SSA<'a, O>, coro_funcs: &[OpId], op: OpId) -> bool {
    ssa.preorder(op).any(|n| ssa.name(n).starts_with("async.") && parent_func(ssa, n).is_some_and(|f| coro_funcs.contains(&f)))
}

/// The results of `c` made available, of `values` stored
fn complete<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, c: &Coro, values: &[ValueId]) {
    for (v, storage) in values.iter().zip(&c.values) {
        let (value_ty, storage_ty) = (rw.ssa().value_type(*v).clone(), rw.ssa().value_type(*storage).clone());
        rw.create(asy::RuntimeStoreOp::default(), asy::RuntimeStoreOp::state(asy::RuntimeStoreOpParts { value: *v, storage: *storage, value_ty, storage_ty: storage_ty.clone() }, Vec::new(), None));
        rw.create(asy::RuntimeSetAvailableOp::default(), asy::RuntimeSetAvailableOp::state(asy::RuntimeSetAvailableOpParts { operand: *storage, operand_ty: storage_ty }, Vec::new(), None));
    }
    if let Some(t) = c.token {
        rw.create(asy::RuntimeSetAvailableOp::default(), asy::RuntimeSetAvailableOp::state(asy::RuntimeSetAvailableOpParts { operand: t, operand_ty: ext("async.token") }, Vec::new(), None));
    }
}

fn is_error<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, operand: ValueId, operand_ty: Type<'a>) -> ValueId {
    rw.put(asy::RuntimeIsErrorOp::default(), asy::RuntimeIsErrorOp::state(asy::RuntimeIsErrorOpParts { operand, operand_ty, is_error: Type::int(1) }, Vec::new(), None))
}

fn cond_br<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, condition: ValueId, true_dest: BlockId, false_dest: BlockId) {
    let parts = cf::CondBrParts { condition, true_dest, true_dest_operands: Vec::new(), false_dest, false_dest_operands: Vec::new(), condition_ty: Type::int(1), true_types: Vec::new(), false_types: Vec::new() };
    rw.create(cf::CondBr::default(), cf::CondBr::state(parts, Vec::new(), None));
}

/// `AwaitOpLoweringBase`: outside a coroutine a blocking wait asserting the operand is not in
/// error; inside one a suspension point resumed when the operand is ready, branching to the error
/// block when it is in error; then the payload loaded
fn await_op<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, o: OpId, operand: ValueId, operand_ty: Type<'a>, load: Option<Type<'a>>, coro: Option<&mut Coro>) {
    rw.set_before(o);
    match coro {
        None => {
            rw.create(asy::RuntimeAwaitOp::default(), asy::RuntimeAwaitOp::state(asy::RuntimeAwaitOpParts { operand, operand_ty: operand_ty.clone() }, Vec::new(), None));
            let err = is_error(rw, operand, operand_ty.clone());
            let one = rw.put(arith::Constant { value: Attribute::Bool(true) }, arith::Constant::state(arith::ConstantParts { result: Type::int(1) }, Vec::new(), None));
            let ok = rw.put(arith::XOrI::default(), arith::XOrI::state(arith::XOrIParts { lhs: err, rhs: one, result: Type::int(1) }, Vec::new(), None));
            rw.create(cf::Assert { msg: String::from("Awaited async operand is in error state"), ..Default::default() }, cf::Assert::state(cf::AssertParts { arg: ok, arg_ty: Type::int(1) }, Vec::new(), None));
        }
        Some(c) => {
            let Some(suspended) = rw.ssa().parent_block(o) else { return };
            let state = rw.put(asy::CoroSaveOp::default(), asy::CoroSaveOp::state(asy::CoroSaveOpParts { handle: c.handle, handle_ty: ext("async.coro.handle"), state: ext("async.coro.state") }, Vec::new(), None));
            rw.create(asy::RuntimeAwaitAndResumeOp::default(), asy::RuntimeAwaitAndResumeOp::state(asy::RuntimeAwaitAndResumeOpParts { operand, handle: c.handle, operand_ty: operand_ty.clone(), handle_ty: ext("async.coro.handle") }, Vec::new(), None));
            let resume = rw.split_block(o);
            let destroy = destroy_block(rw, c);
            rw.set_end(suspended);
            let parts = asy::CoroSuspendOpParts { state, suspend_dest: c.suspend, resume_dest: resume, cleanup_dest: destroy, state_ty: ext("async.coro.state") };
            rw.create(asy::CoroSuspendOp::default(), asy::CoroSuspendOp::state(parts, Vec::new(), None));
            let continuation = rw.split_block(o);
            rw.set_start(resume);
            let err = is_error(rw, operand, operand_ty.clone());
            let set_error = set_error_block(rw, c);
            rw.set_end(resume);
            cond_br(rw, err, set_error, continuation);
        }
    }
    rw.set_before(o);
    if let Some(t) = load {
        let v = rw.put(asy::RuntimeLoadOp::default(), asy::RuntimeLoadOp::state(asy::RuntimeLoadOpParts { storage: operand, storage_ty: operand_ty, result: t }, Vec::new(), None));
        let r = rw.ssa().result(o, 0);
        rw.replace_all_uses(r, v);
    }
    rw.erase_op(o);
}

/// The high level async op `o` (and `cf.assert` of a coroutine) lowered
fn lower<'a, O: AsyncRuntimeRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, o: OpId, coros: &mut [Coro]) -> Result<(), Error> {
    let coro = parent_func(rw.ssa(), o).and_then(|f| coros.iter().position(|c| c.func == f));
    let ssa = rw.ssa();
    if ssa.get::<asy::CreateGroupOp<'a>>(o).is_some() {
        let size = ssa.operand(o, 0);
        rw.set_before(o);
        let v = rw.put(asy::RuntimeCreateGroupOp::default(), asy::RuntimeCreateGroupOp::state(asy::RuntimeCreateGroupOpParts { size, size_ty: Type::Index, result: ext("async.group") }, Vec::new(), None));
        rw.replace_op(o, &[v]);
    } else if ssa.get::<asy::AddToGroupOp<'a>>(o).is_some() {
        let a = asy::AddToGroupOp::parts(ssa, o);
        rw.set_before(o);
        let parts = asy::RuntimeAddToGroupOpParts { operand: a.operand, group: a.group, operand_ty: a.operand_ty, group_ty: a.group_ty, rank: Type::Index };
        let v = rw.put(asy::RuntimeAddToGroupOp::default(), asy::RuntimeAddToGroupOp::state(parts, Vec::new(), None));
        rw.replace_op(o, &[v]);
    } else if ssa.get::<asy::AwaitOp<'a>>(o).is_some() {
        let a = asy::AwaitOp::parts(ssa, o);
        if !is_ext(&a.operand_ty, "async.token") && !is_ext(&a.operand_ty, "async.value") {
            return Err(Error(String::from("'async.await' op of an unsupported awaitable type")));
        }
        let load = a.result.first().cloned();
        await_op(rw, o, a.operand, a.operand_ty, load, coro.map(|i| &mut coros[i]));
    } else if ssa.get::<asy::AwaitAllOp<'a>>(o).is_some() {
        let a = asy::AwaitAllOp::parts(ssa, o);
        await_op(rw, o, a.operand, a.operand_ty, None, coro.map(|i| &mut coros[i]));
    } else if ssa.get::<asy::YieldOp<'a>>(o).is_some() {
        let Some(i) = coro else { return Err(Error(String::from("'async.yield' op is not inside the async coroutine function"))) };
        let operands: Vec<ValueId> = ssa.operands(o).to_vec();
        let c = coros[i].clone();
        rw.set_before(o);
        complete(rw, &c, &operands);
        br(rw, c.cleanup);
        rw.erase_op(o);
    } else if ssa.get::<cf::Assert<'a>>(o).is_some() {
        let Some(i) = coro else { return Ok(()) };
        let arg = ssa.operand(o, 0);
        let set_error = set_error_block(rw, &mut coros[i]);
        let Some(block) = rw.ssa().parent_block(o) else { return Ok(()) };
        let cont = rw.split_block(o);
        rw.set_end(block);
        cond_br(rw, arg, cont, set_error);
        rw.erase_op(o);
    }
    Ok(())
}

/// `async-to-async-runtime`, on a `builtin.module`
pub struct AsyncToAsyncRuntime;

impl<'a, O: AsyncRuntimeRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for AsyncToAsyncRuntime {
    const NAME: &'static str = "async-to-async-runtime";
    const ANCHOR: Option<&'static str> = Some("builtin.module");

    fn run(ssa: &mut SSA<'a, O>, module: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let executes: Vec<OpId> = ssa.postorder(module).into_iter().filter(|o| ssa.get::<asy::ExecuteOp<'a>>(*o).is_some()).collect();
        let mut rw = Rewriter::new(ssa);
        let mut coros = Vec::new();
        for e in executes {
            coros.push(outline(&mut rw, module, e)?);
        }
        let funcs: Vec<OpId> = coros.iter().map(|c| c.func).collect();
        // the scf ops holding a coroutine's async ops lowered to cf, outermost first
        let patterns: Selection<'a, O, ScfToCfPatterns> = Selection::all();
        while let Some(s) = rw.ssa().preorder(module).find(|o| rw.ssa().name(*o).starts_with("scf.") && rw.ssa().regions(*o).len() > 0 && holds_async_in_coroutine(rw.ssa(), &funcs, *o)) {
            rw.set_before(s);
            if !patterns.apply_one(&mut rw, s) {
                return Err(Error(format!("failed to legalize operation '{}'", rw.ssa().name(s))));
            }
        }
        let ops: Vec<OpId> = rw.ssa().preorder(module).collect();
        for o in ops {
            if !rw.ssa().contains(o) || rw.ssa().parent_block(o).is_none() {
                continue;
            }
            lower(&mut rw, o, &mut coros)?;
        }
        Ok(())
    }
}
