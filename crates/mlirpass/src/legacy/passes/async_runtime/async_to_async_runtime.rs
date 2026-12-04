use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{arith, cf, func, r#async, Attribute, Error, Extended, FunctionType, NamedAttr, Trait, Type};

use crate::{Action, BlockId, Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mapping, Mode, OpId, Quiet, RegionId, Rewriter, Run, ScfToCf, ValueId};

/// AsyncToAsyncRuntimePass (AsyncToAsyncRuntime.cpp): each `async.execute` outlined to a
/// coroutine function (`async_execute_fn`) that the runtime resumes, then the high level async
/// ops of what is left lowered to `async.runtime` ops: awaits suspension points inside the
/// coroutines and blocking waits outside them, yields the async results stored, asserts branches
/// into the coroutine's error block
#[crate::pass("async-to-async-runtime", on = "builtin.module")]
pub struct AsyncToAsyncRuntime;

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

impl Run for AsyncToAsyncRuntime {
    fn run<'a>(&self, body: &mut Body<'a>, module: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut executes = Vec::new();
        body.walk_post(module, &mut |o| {
            if body[o].is::<r#async::ExecuteOp>() {
                executes.push(o);
            }
        });
        let mut coros = Vec::new();
        for e in executes {
            coros.push(Self::outline(body, module, e)?);
        }
        Self::scf_to_cf(body, module, &coros)?;
        let mut ops = Vec::new();
        body.walk(module, &mut |o| ops.push(o));
        for o in ops {
            if body[o].parent.is_none() {
                continue;
            }
            Self::lower(body, o, &mut coros)?;
        }
        Ok(())
    }
}

impl AsyncToAsyncRuntime {
    /// The `func.func` `op` is in
    fn parent_func(body: &Body<'_>, op: OpId) -> Option<OpId> {
        core::iter::successors(body.parent_op(op), |p| body.parent_op(*p)).find(|p| body[*p].is::<func::FuncOp>())
    }

    fn coro_of(body: &Body<'_>, coros: &[Coro], op: OpId) -> Option<usize> {
        let f = Self::parent_func(body, op)?;
        coros.iter().position(|c| c.func == f)
    }

    /// A new block of `region` placed before `before`
    fn block_before(body: &mut Body<'_>, before: BlockId) -> BlockId {
        let region = body[before].parent.expect("block in a region");
        let new = body.add_block(region, &[]);
        body[region].blocks.pop();
        let pos = body[region].blocks.iter().position(|b| *b == before).expect("block in its region");
        body[region].blocks.insert(pos, new);
        new
    }

    fn br(rw: &mut Rewriter<'_, '_>, dest: BlockId) {
        rw.emit(cf::Br { dest, ..Default::default() });
    }

    /// `setupCoroMachinery`: a new entry block making the async results, the coroutine id and
    /// handle, then branching to the old entry; a cleanup block freeing the coroutine and a
    /// suspend block ending it, returning the async results
    fn setup(body: &mut Body<'_>, f: OpId) -> Option<Coro> {
        let fop = body[f].typed::<func::FuncOp>()?.clone();
        let Type::Function(fty) = &fop.function_type else { return None };
        let results = fty.results.clone();
        let region = fop.body;
        let entry = *body[region].blocks.first()?;
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        let original = match rw.body.block_ops(entry).first() {
            Some(&first) => rw.split_block(entry, first),
            None => {
                let b = rw.body.add_block(region, &[]);
                rw.body[region].blocks.pop();
                rw.body[region].blocks.insert(1, b);
                b
            }
        };
        rw.set_start(entry);
        let stateful = results.first().is_some_and(|t| is_ext(t, "async.token"));
        let token = stateful.then(|| rw.put(r#async::RuntimeCreateOp { result: ext("async.token"), ..Default::default() }));
        let values: Vec<ValueId> = results.iter().skip(stateful as usize).map(|t| rw.put(r#async::RuntimeCreateOp { result: t.clone(), ..Default::default() })).collect();
        let id = rw.put(r#async::CoroIdOp { id: ext("async.coro.id"), ..Default::default() });
        let handle = rw.put(r#async::CoroBeginOp { id, id_ty: ext("async.coro.id"), handle: ext("async.coro.handle"), ..Default::default() });
        Self::br(&mut rw, original);
        let cleanup = rw.body.add_block(region, &[]);
        let suspend = rw.body.add_block(region, &[]);
        rw.set_start(cleanup);
        rw.emit(r#async::CoroFreeOp { id, handle, id_ty: ext("async.coro.id"), handle_ty: ext("async.coro.handle"), ..Default::default() });
        Self::br(&mut rw, suspend);
        rw.set_start(suspend);
        rw.emit(r#async::CoroEndOp { handle, handle_ty: ext("async.coro.handle"), ..Default::default() });
        let ret: Vec<ValueId> = token.into_iter().chain(values.iter().copied()).collect();
        let types = rw.body.types(&ret);
        rw.emit(func::Return { operands: ret, types, ..Default::default() });
        let mut attrs: Vec<NamedAttr<'_>> = rw.body[f].attributes().into_iter().filter(|a| a.name != "llvm.passthrough").collect();
        attrs.push(NamedAttr { name: "llvm.passthrough".into(), value: Some(Attribute::Array(vec![Attribute::str("presplitcoroutine")])) });
        rw.body[f].set_attributes(attrs);
        Some(Coro { func: f, token, values, id, handle, entry, set_error: None, cleanup, destroy: None, suspend })
    }

    /// `setupSetErrorBlock`: the block, before the cleanup, setting the async results to error
    fn set_error_block(body: &mut Body<'_>, c: &mut Coro) -> BlockId {
        if let Some(b) = c.set_error {
            return b;
        }
        let b = Self::block_before(body, c.cleanup);
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        rw.set_start(b);
        for v in c.token.into_iter().chain(c.values.iter().copied()) {
            let operand_ty = rw.body[v].ty.clone();
            rw.emit(r#async::RuntimeSetErrorOp { operand: v, operand_ty, ..Default::default() });
        }
        Self::br(&mut rw, c.cleanup);
        c.set_error = Some(b);
        b
    }

    /// `setupCleanupForDestroyBlock`: the block, before the suspend block, freeing the coroutine
    /// destroyed at a suspension point
    fn destroy_block(body: &mut Body<'_>, c: &mut Coro) -> BlockId {
        if let Some(b) = c.destroy {
            return b;
        }
        let b = Self::block_before(body, c.suspend);
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        rw.set_start(b);
        rw.emit(r#async::CoroFreeOp { id: c.id, handle: c.handle, id_ty: ext("async.coro.id"), handle_ty: ext("async.coro.handle"), ..Default::default() });
        Self::br(&mut rw, c.suspend);
        c.destroy = Some(b);
        b
    }

    fn region_within(body: &Body<'_>, mut r: RegionId, of: RegionId) -> bool {
        loop {
            if r == of {
                return true;
            }
            match body[body[r].parent].parent.and_then(|b| body[b].parent) {
                Some(up) => r = up,
                None => return false,
            }
        }
    }

    /// `!async.value<T>`'s `T`
    fn payload<'a>(t: &Type<'a>) -> Option<Type<'a>> {
        match t {
            Type::Extended(e) if e.name == "async.value" => mlirformat::Parser::read(e.inner()?, |p| p.ty()).ok().map(|t| t.owned()),
            _ => None,
        }
    }

    fn within(body: &Body<'_>, region: RegionId, op: OpId) -> bool {
        body[region].blocks.iter().any(|b| body.ops_of_block_contain(*b, op))
    }

    /// The values used in `region` made outside it, in the order a post-order walk meets them
    /// (`getUsedValuesDefinedAbove`)
    fn defined_above(body: &Body<'_>, region: RegionId) -> Vec<ValueId> {
        let mut out = Vec::new();
        for b in body[region].blocks.clone() {
            for o in body.block_ops(b) {
                body.walk_post(o, &mut |op| {
                    for v in body[op].operands() {
                        let inside = body.value_block(v).and_then(|blk| body[blk].parent).is_some_and(|r| Self::region_within(body, r, region));
                        if !inside && !out.contains(&v) {
                            out.push(v);
                        }
                    }
                });
            }
        }
        out
    }

    /// The name `base` free in `module`, else of the first `base_N` free
    fn unique_name(body: &Body<'_>, module: OpId, base: &str) -> String {
        if body.lookup(module, base).is_none() {
            return String::from(base);
        }
        (0..).map(|i| format!("{base}_{i}")).find(|n| body.lookup(module, n).is_none()).expect("a free name")
    }

    /// `outlineExecuteOp`: `e`'s body a private coroutine function awaiting its dependencies and
    /// operands, suspended at its start and resumed by the runtime; `e` a call of it
    fn outline<'a>(body: &mut Body<'a>, module: OpId, e: OpId) -> Result<Coro, Error> {
        let ex = body[e].typed::<r#async::ExecuteOp>().cloned().ok_or_else(|| Error(String::from("not an async.execute")))?;
        let region = ex.body_region;
        // cloneConstantsIntoTheRegion
        let captures = Self::defined_above(body, region);
        let first = *body[region].blocks.first().ok_or_else(|| Error(String::from("async.execute of no block")))?;
        let mut cloned_at = 0;
        for v in captures {
            let Some(d) = body.def_op(v) else { continue };
            if !body.has(d, Trait::ConstantLike) {
                continue;
            }
            let mut map = Mapping::default();
            let c = body.clone_op(d, &mut map);
            body.insert(c, first, Some(cloned_at));
            cloned_at += 1;
            let mut quiet = Quiet;
            let mut rw = Rewriter::new(body, &mut quiet);
            for (o, n) in rw.body[d].results.clone().into_iter().zip(rw.body[c].results.clone()) {
                rw.replace_uses_if(o, n, |b, u| Self::within(b, region, u.op));
            }
        }
        let mut inputs: Vec<ValueId> = Vec::new();
        for v in ex.dependencies.iter().chain(&ex.body_operands).copied().chain(Self::defined_above(body, region)) {
            if !inputs.contains(&v) {
                inputs.push(v);
            }
        }
        let input_types = body.types(&inputs);
        let output_types = body.types(&body[e].results.clone());
        let name = Self::unique_name(body, module, "async_execute_fn");
        let mut quiet = Quiet;
        let mut rw = Rewriter::new(body, &mut quiet);
        let top = rw.body.top_block(module);
        rw.set_end(top);
        let fregion = rw.new_region();
        let f = rw.emit_with(
            Box::new(func::FuncOp { sym_name: name.clone(), function_type: Type::Function(Box::new(FunctionType { inputs: input_types.clone(), results: output_types.clone() })), sym_visibility: Some(String::from("private")), body: fregion, ..Default::default() }),
            |b, n| {
                let r = b.add_region(n);
                let args: Vec<_> = input_types.iter().map(|t| (t.clone(), None)).collect();
                b.add_block(r, &args);
            },
        );
        if module == rw.body.root {
            rw.body.declared(f);
        }
        let fr = rw.body[f].regions()[0];
        let fentry = rw.body[fr].blocks[0];
        let args = rw.body[fentry].args.to_vec();
        rw.set_end(fentry);
        let nd = ex.dependencies.len();
        for a in &args[..nd] {
            let operand_ty = rw.body[*a].ty.clone();
            rw.emit(r#async::AwaitOp { operand: *a, operand_ty, ..Default::default() });
        }
        let mut unwrapped = Vec::new();
        for a in &args[nd..nd + ex.body_operands.len()] {
            let operand_ty = rw.body[*a].ty.clone();
            let result = Self::payload(&operand_ty).into_iter().collect();
            let aw = rw.emit(r#async::AwaitOp { operand: *a, operand_ty, result, ..Default::default() });
            unwrapped.push(rw.body[aw].results.first().copied().unwrap_or(*a));
        }
        let mut map = Mapping::default();
        for (i, a) in inputs.iter().zip(&args) {
            map.map(*i, *a);
        }
        for (ba, u) in rw.body[first].args.clone().into_iter().zip(unwrapped) {
            map.map(ba, u);
        }
        for o in rw.body.block_ops(first) {
            let c = rw.body.clone_op(o, &mut map);
            rw.body.insert(c, fentry, None);
        }
        let mut coro = Self::setup(rw.body, f).ok_or_else(|| Error(String::from("no coroutine of the outlined function")))?;
        let mut rw = Rewriter::new(body, &mut quiet);
        let branch = rw.body.last_op(coro.entry).expect("the entry's branch");
        let dest = rw.body[branch].typed::<cf::Br>().map(|b| b.dest).expect("a cf.br");
        rw.set_end(coro.entry);
        let state = rw.put(r#async::CoroSaveOp { handle: coro.handle, handle_ty: ext("async.coro.handle"), state: ext("async.coro.state"), ..Default::default() });
        rw.emit(r#async::RuntimeResumeOp { handle: coro.handle, handle_ty: ext("async.coro.handle"), ..Default::default() });
        let destroy = Self::destroy_block(rw.body, &mut coro);
        let mut rw = Rewriter::new(body, &mut quiet);
        rw.set_end(coro.entry);
        rw.emit(r#async::CoroSuspendOp { state, suspend_dest: coro.suspend, resume_dest: dest, cleanup_dest: destroy, state_ty: ext("async.coro.state"), ..Default::default() });
        rw.erase_op(branch);
        rw.set_before(e);
        let arg_types = rw.body.types(&inputs);
        let call = rw.emit(func::Call { callee: Attribute::SymbolRef(vec![name.into()]), operands: inputs, arg_types, results: output_types, ..Default::default() });
        for (o, n) in rw.body[e].results.clone().into_iter().zip(rw.body[call].results.clone()) {
            rw.body.replace_all_uses(o, n);
        }
        rw.erase_op(e);
        Ok(coro)
    }

    /// Whether `op` holds an async op of a coroutine
    fn holds_async_in_coroutine(body: &Body<'_>, coro_funcs: &[OpId], op: OpId) -> bool {
        let mut found = false;
        body.walk(op, &mut |n| {
            if !found && body[n].name().starts_with("async.") && Self::parent_func(body, n).is_some_and(|f| coro_funcs.contains(&f)) {
                found = true;
            }
        });
        found
    }

    /// `populateSCFToControlFlowConversionPatterns` of the scf ops holding async ops of
    /// coroutines: the coroutine blocks are added to branches
    fn scf_to_cf(body: &mut Body<'_>, module: OpId, coros: &[Coro]) -> Result<(), Error> {
        let funcs: Vec<OpId> = coros.iter().map(|c| c.func).collect();
        let mut any = false;
        body.walk(module, &mut |o| {
            if !any && body[o].name().starts_with("scf.") && Self::holds_async_in_coroutine(body, &funcs, o) {
                any = true;
            }
        });
        if !any {
            return Ok(());
        }
        let mut patterns = ConversionPatterns::default();
        ScfToCf::populate(&mut patterns);
        let mut target = ConversionTarget::default();
        let fs = &funcs;
        for k in [crate::op_key!(mlirformat::scf::ForallOp), crate::op_key!(mlirformat::scf_hand::For), crate::op_key!(mlirformat::scf_hand::If), crate::op_key!(mlirformat::scf_hand::IndexSwitch), crate::op_key!(mlirformat::scf::ParallelOp), crate::op_key!(mlirformat::scf_hand::While), crate::op_key!(mlirformat::scf_hand::ExecuteRegion)] {
            target.dynamic_op(k, move |b, o| Some(!Self::holds_async_in_coroutine(b, fs, o)));
        }
        target.unknown(Action::Legal);
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[module], Mode::Partial)
    }

    /// The high level async op `o` (and `cf.assert` of a coroutine) lowered
    fn lower(body: &mut Body<'_>, o: OpId, coros: &mut [Coro]) -> Result<(), Error> {
        let coro = Self::coro_of(body, coros, o);
        if let Some(g) = body[o].typed::<r#async::CreateGroupOp>().cloned() {
            let mut quiet = Quiet;
            let mut rw = Rewriter::new(body, &mut quiet);
            rw.set_before(o);
            let v = rw.put(r#async::RuntimeCreateGroupOp { size: g.size, size_ty: Type::Index, result: ext("async.group"), ..Default::default() });
            let r = rw.body[o].results[0];
            rw.body.replace_all_uses(r, v);
            rw.erase_op(o);
        } else if let Some(a) = body[o].typed::<r#async::AddToGroupOp>().cloned() {
            let mut quiet = Quiet;
            let mut rw = Rewriter::new(body, &mut quiet);
            rw.set_before(o);
            let v = rw.put(r#async::RuntimeAddToGroupOp { operand: a.operand, group: a.group, operand_ty: a.operand_ty, group_ty: a.group_ty, rank: Type::Index, ..Default::default() });
            let r = rw.body[o].results[0];
            rw.body.replace_all_uses(r, v);
            rw.erase_op(o);
        } else if let Some(a) = body[o].typed::<r#async::AwaitOp>().cloned() {
            if !is_ext(&a.operand_ty, "async.token") && !is_ext(&a.operand_ty, "async.value") {
                return Err(Error(format!("'async.await' op of an unsupported awaitable type")));
            }
            let load = a.result.first().cloned();
            Self::await_op(body, o, a.operand, a.operand_ty, load, coro.map(|i| &mut coros[i]));
        } else if let Some(a) = body[o].typed::<r#async::AwaitAllOp>().cloned() {
            Self::await_op(body, o, a.operand, a.operand_ty, None, coro.map(|i| &mut coros[i]));
        } else if let Some(y) = body[o].typed::<r#async::YieldOp>().cloned() {
            let Some(i) = coro else { return Err(Error(String::from("'async.yield' op is not inside the async coroutine function"))) };
            let c = coros[i].clone();
            let mut quiet = Quiet;
            let mut rw = Rewriter::new(body, &mut quiet);
            rw.set_before(o);
            Self::complete(&mut rw, &c, &y.operands);
            Self::br(&mut rw, c.cleanup);
            rw.erase_op(o);
        } else if let Some(a) = body[o].typed::<cf::Assert>().cloned() {
            let Some(i) = coro else { return Ok(()) };
            let set_error = Self::set_error_block(body, &mut coros[i]);
            let mut quiet = Quiet;
            let mut rw = Rewriter::new(body, &mut quiet);
            let block = rw.body[o].parent.expect("an op in a block");
            let cont = rw.split_block(block, o);
            rw.set_end(block);
            rw.emit(cf::CondBr { condition: a.arg, true_dest: cont, false_dest: set_error, condition_ty: Type::int(1), ..Default::default() });
            rw.erase_op(o);
        }
        Ok(())
    }

    /// The async results of `c` made available, of `values` stored
    fn complete(rw: &mut Rewriter<'_, '_>, c: &Coro, values: &[ValueId]) {
        for (v, storage) in values.iter().zip(&c.values) {
            let (value_ty, storage_ty) = (rw.body[*v].ty.clone(), rw.body[*storage].ty.clone());
            rw.emit(r#async::RuntimeStoreOp { value: *v, storage: *storage, value_ty, storage_ty: storage_ty.clone(), ..Default::default() });
            rw.emit(r#async::RuntimeSetAvailableOp { operand: *storage, operand_ty: storage_ty, ..Default::default() });
        }
        if let Some(t) = c.token {
            rw.emit(r#async::RuntimeSetAvailableOp { operand: t, operand_ty: ext("async.token"), ..Default::default() });
        }
    }

    /// `AwaitOpLoweringBase`: outside a coroutine a blocking wait asserting the operand is not
    /// in error; inside one a suspension point resumed when the operand is ready, branching to
    /// the error block when it is in error; then the payload loaded
    fn await_op<'a>(body: &mut Body<'a>, o: OpId, operand: ValueId, operand_ty: Type<'a>, load: Option<Type<'a>>, coro: Option<&mut Coro>) {
        let mut quiet = Quiet;
        match coro {
            None => {
                let mut rw = Rewriter::new(body, &mut quiet);
                rw.set_before(o);
                rw.emit(r#async::RuntimeAwaitOp { operand, operand_ty: operand_ty.clone(), ..Default::default() });
                let is_error = rw.put(r#async::RuntimeIsErrorOp { operand, operand_ty: operand_ty.clone(), is_error: Type::int(1), ..Default::default() });
                let one = rw.put(arith::Constant { value: Attribute::Bool(true), result: Type::int(1), ..Default::default() });
                let not_error = rw.put(arith::XOrI { lhs: is_error, rhs: one, result: Type::int(1), ..Default::default() });
                rw.emit(cf::Assert { arg: not_error, msg: String::from("Awaited async operand is in error state"), arg_ty: Type::int(1), ..Default::default() });
            }
            Some(c) => {
                let suspended = body[o].parent.expect("an op in a block");
                let mut rw = Rewriter::new(body, &mut quiet);
                rw.set_before(o);
                let state = rw.put(r#async::CoroSaveOp { handle: c.handle, handle_ty: ext("async.coro.handle"), state: ext("async.coro.state"), ..Default::default() });
                rw.emit(r#async::RuntimeAwaitAndResumeOp { operand, handle: c.handle, operand_ty: operand_ty.clone(), handle_ty: ext("async.coro.handle"), ..Default::default() });
                let resume = rw.split_block(suspended, o);
                let destroy = Self::destroy_block(body, c);
                let mut rw = Rewriter::new(body, &mut quiet);
                rw.set_end(suspended);
                rw.emit(r#async::CoroSuspendOp { state, suspend_dest: c.suspend, resume_dest: resume, cleanup_dest: destroy, state_ty: ext("async.coro.state"), ..Default::default() });
                let continuation = rw.split_block(resume, o);
                rw.set_start(resume);
                let is_error = rw.put(r#async::RuntimeIsErrorOp { operand, operand_ty: operand_ty.clone(), is_error: Type::int(1), ..Default::default() });
                let set_error = Self::set_error_block(body, c);
                let mut rw = Rewriter::new(body, &mut quiet);
                rw.set_end(resume);
                rw.emit(cf::CondBr { condition: is_error, true_dest: set_error, false_dest: continuation, condition_ty: Type::int(1), ..Default::default() });
            }
        }
        let mut rw = Rewriter::new(body, &mut quiet);
        rw.set_before(o);
        if let Some(t) = load {
            let v = rw.put(r#async::RuntimeLoadOp { storage: operand, storage_ty: operand_ty, result: t, ..Default::default() });
            let r = rw.body[o].results[0];
            rw.body.replace_all_uses(r, v);
        }
        rw.erase_op(o);
    }
}
