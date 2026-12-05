//! The llvm dialect's answers to the inliner (upstream `InlinerInterfaceImpl.cpp`): which calls
//! and ops may be inlined, an inlined `llvm.return` made a branch or the call's results, and the
//! static allocas of the callee's entry block moved to the caller's (`handleInlinedAllocas`).
//!
//! A `byval` argument is copied to an alloca where the callee may write it or wants it aligned
//! more (`handleByValArgument`).
//!
//! Not yet: `noalias` arguments made alias scopes, the alias scopes, access groups and loop
//! annotations of the inlined ops; the alignment of a global a `byval` argument is the address
//! of (taken as 1).

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{At, Attribute, BlockId, Contains, Def, NamedAttr, OpId, RegionId, Str, Type, ValueId, SSA};
use mlirformat::llvm::{self, LlvmType};

use super::_fold::LlvmRegistry;
use crate::analysis::DataLayout;
use crate::rewrite::Rewriter;

/// What the llvm dialect's inliner answers need of a registry
pub(super) trait LlvmInlineRegistry<'a>:
    LlvmRegistry<'a>
    + Contains<llvm::CallOp<'a>>
    + Contains<llvm::LLVMFuncOp<'a>>
    + Contains<llvm::ReturnOp<'a>>
    + Contains<llvm::BrOp<'a>>
    + Contains<llvm::UnreachableOp<'a>>
    + Contains<llvm::VaStartOp<'a>>
    + Contains<llvm::BlockTagOp<'a>>
    + Contains<llvm::ConstantOp<'a>>
    + Contains<llvm::BitcastOp<'a>>
    + Contains<llvm::LifetimeStartOp<'a>>
    + Contains<llvm::LifetimeEndOp<'a>>
    + Contains<llvm::StackSaveOp<'a>>
    + Contains<llvm::StackRestoreOp<'a>> + Contains<llvm::MemcpyOp<'a>>
{
}

impl<'a, O> LlvmInlineRegistry<'a> for O where
    O: LlvmRegistry<'a>
        + Contains<llvm::CallOp<'a>>
        + Contains<llvm::LLVMFuncOp<'a>>
        + Contains<llvm::ReturnOp<'a>>
        + Contains<llvm::BrOp<'a>>
        + Contains<llvm::UnreachableOp<'a>>
        + Contains<llvm::VaStartOp<'a>>
        + Contains<llvm::BlockTagOp<'a>>
        + Contains<llvm::ConstantOp<'a>>
        + Contains<llvm::BitcastOp<'a>>
        + Contains<llvm::LifetimeStartOp<'a>>
        + Contains<llvm::LifetimeEndOp<'a>>
        + Contains<llvm::StackSaveOp<'a>>
        + Contains<llvm::StackRestoreOp<'a>> + Contains<llvm::MemcpyOp<'a>>
{
}

/// The function attributes that keep a function from being inlined
const DISALLOWED: [&str; 4] = ["noduplicate", "presplitcoroutine", "returns_twice", "strictfp"];

/// `isLegalToInline(call, callable)`: an `llvm.call` not `no_inline` of an `llvm.func` not
/// `no_inline`, not variadic, of no `inalloca` argument, no personality, no disallowed
/// passthrough attribute, every block of which ends in a terminator
pub(super) fn legal_call<'a, O: LlvmInlineRegistry<'a>>(ssa: &SSA<'a, O>, call: OpId, callable: OpId) -> bool {
    let Some(c) = ssa.get::<llvm::CallOp<'a>>(call) else { return false };
    let Some(f) = ssa.get::<llvm::LLVMFuncOp<'a>>(callable) else { return false };
    if c.no_inline || f.no_inline || f.personality.is_some() {
        return false;
    }
    let vararg = match &f.function_type {
        Attribute::Type(t) => matches!(LlvmType::try_from(t), Ok(LlvmType::Func { vararg: true, .. })),
        _ => false,
    };
    if vararg {
        return false;
    }
    let inalloca = |a: &Attribute<'a>| matches!(a, Attribute::Dict(d) if d.iter().any(|n| &*n.name == "llvm.inalloca"));
    if matches!(&f.arg_attrs, Some(Attribute::Array(xs)) if xs.iter().any(inalloca)) {
        return false;
    }
    if matches!(&f.passthrough, Some(Attribute::Array(xs)) if xs.iter().any(|x| mlirformat::str_of(x).is_some_and(|s| DISALLOWED.contains(&s)))) {
        return false;
    }
    let body = ssa.region(callable, 0);
    ssa.blocks(body).iter().all(|b| ssa.last_op(*b).is_none_or(|t| ssa.spec(t).traits.set.is_terminator))
}

/// `isLegalToInline(op, dest)`: not `llvm.intr.vastart` nor `llvm.blocktag`
pub(super) fn legal_op<'a, O: LlvmInlineRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    !ssa.is::<llvm::VaStartOp<'a>>(op) && !ssa.is::<llvm::BlockTagOp<'a>>(op)
}

/// `handleTerminator(op, newDest)`: an `llvm.return` a branch to `new_dest`
pub(super) fn terminator_block<'a, O: LlvmInlineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, new_dest: BlockId) {
    if !rw.ssa().is::<llvm::ReturnOp<'a>>(op) {
        return;
    }
    let dest_operands = rw.ssa().operands(op).to_vec();
    let dest_operands_ty = dest_operands.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
    let loc = rw.ssa().loc(op).cloned();
    let parts = llvm::BrOpParts { dest_operands, dest: new_dest, dest_operands_ty };
    rw.replace_with(op, llvm::BrOp::default(), llvm::BrOp::state(parts, Vec::new(), loc));
}

/// `handleTerminator(op, valuesToRepl)`: what an `llvm.return` returns takes the uses of `values`
pub(super) fn terminator_values<'a, O: LlvmInlineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, values: &[ValueId]) {
    if !rw.ssa().is::<llvm::ReturnOp<'a>>(op) {
        return;
    }
    let returned = rw.ssa().operands(op).to_vec();
    for (v, r) in values.iter().zip(returned) {
        rw.replace_all_uses(*v, r);
    }
}

/// `allowSingleBlockOptimization`: not where the inlined block ends in `llvm.unreachable`
pub(super) fn single_block<'a, O: LlvmInlineRegistry<'a>>(ssa: &SSA<'a, O>, blocks: &[BlockId]) -> bool {
    !blocks.first().and_then(|b| ssa.last_op(*b)).is_some_and(|t| ssa.is::<llvm::UnreachableOp<'a>>(t))
}

/// The constant array size of `alloca`: the value of the `llvm.mlir.constant` making it
fn constant_size<'a, O: LlvmInlineRegistry<'a>>(ssa: &SSA<'a, O>, alloca: OpId) -> Option<Attribute<'a>> {
    let def = ssa.defining_op(ssa.operand(alloca, 0))?;
    let c = ssa.get::<llvm::ConstantOp<'a>>(def)?;
    matches!(c.value, Attribute::Int { .. }).then(|| c.value.clone())
}

/// Whether `alloca` reaches a lifetime marker, through bitcasts
fn has_lifetime_markers<'a, O: LlvmInlineRegistry<'a>>(ssa: &SSA<'a, O>, alloca: OpId) -> bool {
    let mut stack: Vec<OpId> = ssa.uses(ssa.result(alloca, 0)).iter().map(|u| u.op).collect();
    while let Some(op) = stack.pop() {
        if ssa.is::<llvm::LifetimeStartOp<'a>>(op) || ssa.is::<llvm::LifetimeEndOp<'a>>(op) {
            return true;
        }
        if ssa.is::<llvm::BitcastOp<'a>>(op) {
            stack.extend(ssa.uses(ssa.result(op, 0)).iter().map(|u| u.op));
        }
    }
    false
}

/// Whether `v`, a constant's value, is zero
fn is_zero(v: &Attribute<'_>) -> bool {
    matches!(v, Attribute::Int { lit, .. } if lit.parse::<i128>() == Ok(0))
}

/// `handleInlinedAllocas`: the static allocas of the callee's entry block moved to the entry
/// block of the caller's nearest isolated or allocation scope ancestor, lifetime markers where
/// they had none; a stack save and restore around dynamic allocas
pub(super) fn inlined_allocas<'a, O: LlvmInlineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, call: OpId, blocks: &[BlockId]) {
    let ssa = rw.ssa();
    let mut caller_entry = None;
    let mut current = call;
    while let Some(parent) = ssa.parent_op(current) {
        let set = &ssa.spec(parent).traits.set;
        if set.is_isolated_from_above || set.automatic_allocation_scope {
            let region: Option<RegionId> = ssa.parent_block(current).and_then(|b| ssa.block_parent(b));
            caller_entry = region.and_then(|r| ssa.blocks(r).first().copied());
            break;
        }
        current = parent;
    }
    let Some(&callee_entry) = blocks.first() else { return };
    let Some(caller_entry) = caller_entry.filter(|b| *b != callee_entry) else { return };
    let mut to_move: Vec<(OpId, Attribute<'a>, bool)> = Vec::new();
    let mut dynamic = false;
    let mut lifetimes = false;
    for op in ssa.block_ops(callee_entry).filter(|o| ssa.is::<llvm::AllocaOp<'a>>(*o)) {
        let Some(size) = constant_size(ssa, op) else {
            dynamic = true;
            continue;
        };
        let lifetime = !is_zero(&size) && !has_lifetime_markers(ssa, op);
        lifetimes |= lifetime;
        to_move.push((op, size, lifetime));
    }
    if !dynamic {
        dynamic = blocks[1..].iter().any(|b| ssa.block_ops(*b).any(|o| ssa.is::<llvm::AllocaOp<'a>>(o) && constant_size(ssa, o).is_none()));
    }
    if to_move.is_empty() && !dynamic {
        return;
    }
    let call_loc = ssa.loc(call).cloned();
    let stack_ptr = dynamic.then(|| {
        rw.set_start(callee_entry);
        let res = LlvmType::ptr();
        rw.put(llvm::StackSaveOp::default(), llvm::StackSaveOp::state(llvm::StackSaveOpParts { res }, Vec::new(), call_loc.clone()))
    });
    // each constant then its alloca, in order, before what the caller's entry block began with
    let first = rw.ssa().first_op(caller_entry);
    for (alloca, size, lifetime) in &to_move {
        let loc = rw.ssa().loc(*alloca).cloned();
        let ty = rw.ssa().value_type(rw.ssa().operand(*alloca, 0)).clone();
        match first {
            Some(f) => rw.set_before(f),
            None => rw.set_end(caller_entry),
        }
        let c = rw.put(llvm::ConstantOp { value: size.clone(), ..Default::default() }, llvm::ConstantOp::state(llvm::ConstantOpParts { res: ty }, Vec::new(), loc.clone()));
        let ptr = rw.ssa().result(*alloca, 0);
        if *lifetime {
            rw.set_before(*alloca);
            let ptr_ty = rw.ssa().value_type(ptr).clone();
            rw.create(llvm::LifetimeStartOp::default(), llvm::LifetimeStartOp::state(llvm::LifetimeStartOpParts { ptr, ptr_ty }, Vec::new(), loc));
        }
        let made = rw.ssa().defining_op(c).expect("a constant");
        rw.move_op(*alloca, At::After(made));
        rw.set_operand(*alloca, 0, c);
    }
    if !lifetimes && !dynamic {
        return;
    }
    for &b in blocks {
        let Some(term) = rw.ssa().last_op(b).filter(|t| rw.ssa().spec(*t).traits.set.return_like) else { continue };
        rw.set_before(term);
        if let Some(sp) = stack_ptr {
            let ptr_ty = rw.ssa().value_type(sp).clone();
            rw.create(llvm::StackRestoreOp::default(), llvm::StackRestoreOp::state(llvm::StackRestoreOpParts { ptr: sp, ptr_ty }, Vec::new(), call_loc.clone()));
        }
        for (alloca, _, lifetime) in &to_move {
            if !*lifetime {
                continue;
            }
            let loc = rw.ssa().loc(*alloca).cloned();
            let ptr = rw.ssa().result(*alloca, 0);
            let ptr_ty = rw.ssa().value_type(ptr).clone();
            rw.create(llvm::LifetimeEndOp::default(), llvm::LifetimeEndOp::state(llvm::LifetimeEndOpParts { ptr, ptr_ty }, Vec::new(), loc));
        }
    }
}

/// The integer of `attrs`' entry `name`
fn int_entry(attrs: Option<&Attribute<'_>>, name: &str) -> Option<u64> {
    let Some(Attribute::Dict(d)) = attrs else { return None };
    match d.iter().find(|n| &*n.name == name)?.value.as_ref()? {
        Attribute::Int { lit, .. } => lit.parse().ok(),
        _ => None,
    }
}

fn i64_attr<'a>(v: u64) -> Attribute<'a> {
    Attribute::Int { lit: Str::from(format!("{v}")), ty: Some(Type::int(64)) }
}

/// Whether the function's `memory_effects` say it does not write the memory of its arguments
fn arg_mem_read_only(f: &llvm::LLVMFuncOp<'_>) -> bool {
    let Some(Attribute::Extended { ext, .. }) = &f.memory_effects else { return false };
    let body = ext.body.as_deref().unwrap_or("");
    let Some((_, rest)) = body.split_once("argMem = ") else { return false };
    let kind = rest.split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or("");
    !matches!(kind, "readwrite" | "write" | "modref" | "mod")
}

/// `tryToEnforceAlignment`: the alignment of pointer `v` (its alloca's, raised to `requested`:
/// the natural stack alignment is not known; its function argument's `llvm.align`), 1 where none
/// is known
fn enforce_alignment<'a, O: LlvmInlineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, requested: u64) -> u64 {
    let ssa = rw.ssa();
    match ssa.def(v) {
        Def::Result(op, _) => {
            let Some(a) = ssa.get::<llvm::AllocaOp<'a>>(op) else { return 1 };
            let current = match &a.alignment {
                Some(Attribute::Int { lit, .. }) => lit.parse().unwrap_or(1),
                _ => 1,
            };
            if requested <= current {
                return current;
            }
            rw.update::<llvm::AllocaOp<'a>>(op, |a| a.alignment = Some(i64_attr(requested)));
            requested
        }
        Def::Arg(block, i) => {
            let Some(func) = ssa.block_parent_op(block) else { return 1 };
            let Some(f) = ssa.get::<llvm::LLVMFuncOp<'a>>(func) else { return 1 };
            let attrs = match &f.arg_attrs {
                Some(Attribute::Array(xs)) => xs.get(i as usize),
                _ => None,
            };
            int_entry(attrs, "llvm.align").unwrap_or(1)
        }
        _ => 1,
    }
}

/// `handleArgument`: a `byval` argument copied to a new alloca of the nearest automatic
/// allocation scope, unless the callee only reads it and it is aligned as asked
pub(super) fn argument<'a, O: LlvmInlineRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, call: OpId, callable: OpId, value: ValueId, attrs: Option<&Attribute<'a>>) -> ValueId {
    let elem = match attrs {
        Some(Attribute::Dict(d)) => d.iter().find(|n| &*n.name == "llvm.byval").and_then(|n| n.value.clone()),
        _ => None,
    };
    let Some(Attribute::Type(elem)) = elem else { return value };
    let requested = int_entry(attrs, "llvm.align").unwrap_or(1);
    let Some(f) = rw.ssa().get::<llvm::LLVMFuncOp<'a>>(callable) else { return value };
    let read_only = arg_mem_read_only(f);
    let dl = DataLayout::closest(rw.ssa(), callable);
    let minimum = dl.abi_align(&elem);
    if read_only && (requested <= minimum || enforce_alignment(rw, value, requested) >= requested) {
        return value;
    }
    let target = requested.max(minimum);
    let size = dl.size(&elem);
    // `Value::getLoc`: a block argument's own, a result's op's
    let loc = rw.ssa().value_loc(value).or_else(|| rw.ssa().defining_op(value).and_then(|d| rw.ssa().loc(d))).cloned();
    let at = rw.insertion();
    let ssa = rw.ssa();
    let scope = ssa.parent_op(call).into_iter().chain(ssa.parent_op(call).into_iter().flat_map(|p| ssa.ancestors(p))).find(|o| ssa.spec(*o).traits.set.automatic_allocation_scope);
    let Some(entry) = scope.and_then(|s| ssa.regions(s).first().copied()).and_then(|r| ssa.blocks(r).first().copied()) else { return value };
    match ssa.first_op(entry) {
        Some(f) => rw.set_before(f),
        None => rw.set_end(entry),
    }
    let one = rw.put(llvm::ConstantOp { value: i64_attr(1), ..Default::default() }, llvm::ConstantOp::state(llvm::ConstantOpParts { res: Type::int(64) }, Vec::new(), loc.clone()));
    let ptr_ty = rw.ssa().value_type(value).clone();
    let alloca = llvm::AllocaOp { alignment: Some(i64_attr(target)), elem_type: Attribute::Type(elem), ..Default::default() };
    let alloca = rw.put(alloca, llvm::AllocaOp::state(llvm::AllocaOpParts { array_size: one, array_size_ty: Type::int(64), res: ptr_ty.clone() }, Vec::new(), loc.clone()));
    if let Some(at) = at {
        rw.set_insertion(at);
    }
    let len = rw.put(llvm::ConstantOp { value: i64_attr(size), ..Default::default() }, llvm::ConstantOp::state(llvm::ConstantOpParts { res: Type::int(64) }, Vec::new(), loc.clone()));
    let align = NamedAttr { name: Str::from("llvm.align"), value: Some(i64_attr(target)) };
    let memcpy = llvm::MemcpyOp { is_volatile: Attribute::Bool(false), arg_attrs: Some(Attribute::Array(vec![Attribute::Dict(vec![align])])), ..Default::default() };
    let parts = llvm::MemcpyOpParts { dst: alloca, dst_ty: ptr_ty.clone(), src: value, src_ty: ptr_ty, len, len_ty: Type::int(64) };
    rw.create(memcpy, llvm::MemcpyOp::state(parts, Vec::new(), loc));
    alloca
}
