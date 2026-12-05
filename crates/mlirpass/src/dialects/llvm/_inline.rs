//! The llvm dialect's answers to the inliner (upstream `InlinerInterfaceImpl.cpp`): which calls
//! and ops may be inlined, an inlined `llvm.return` made a branch or the call's results, and the
//! static allocas of the callee's entry block moved to the caller's (`handleInlinedAllocas`).
//!
//! Not yet: `byval` arguments copied, `noalias` arguments made alias scopes, the alias scopes,
//! access groups and loop annotations of the inlined ops.

use alloc::vec::Vec;
use mlircontext::{Attribute, BlockId, Contains, OpId, RegionId, ValueId, SSA, At};
use mlirformat::llvm::{self, LlvmType};

use super::_fold::LlvmRegistry;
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
    + Contains<llvm::StackRestoreOp<'a>>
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
        + Contains<llvm::StackRestoreOp<'a>>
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
