//! memref 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `MemRefOps.cpp`。报错同上游。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, OpId, RegionId, StaticSingleAssignment, Traits, Ty, ValueId};

use crate::{ContextConstraint, Printer};

/// `AllocaScope()`：有带 `AutomaticAllocationScope` 的祖先 op（`AllocaOp::verify`）
pub struct AllocaScope;

impl ContextConstraint<()> for AllocaScope {
    fn check(ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (): ()) -> Result<(), String> {
        let mut at = ssa.op(op).parent_op();
        while let Some(p) = at {
            if ctx.has_trait(ssa.op(p).data(), Traits::AUTOMATIC_ALLOCATION_SCOPE) {
                return Ok(());
            }
            at = ssa.op(p).parent_op();
        }
        Err(String::from("requires an ancestor op with AutomaticAllocationScope trait"))
    }
}

/// `memref.generic_atomic_rmw`：`GenericAtomicRMWOp::verify`（无副作用的检查只认 `NoMemoryEffect` / `AlwaysSpeculatable` 一类的 trait 位）
pub struct GenericAtomicBody;

impl ContextConstraint<(&RegionId, Ty)> for GenericAtomicBody {
    fn check(ctx: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (body, result): (&RegionId, Ty)) -> Result<(), String> {
        let Some(b) = ssa.region(*body).blocks().first() else { return Ok(()) };
        let args = ssa.block(*b).args();
        if args.len() != 1 {
            return Err(String::from("expected single number of entry block arguments"));
        }
        if ssa.value(args[0]).ty() != result {
            return Err(String::from("expected block argument of the same type result type"));
        }
        let pure = |o: OpId| {
            let d = ssa.op(o).data();
            ctx.has_trait(d, Traits::NO_MEMORY_EFFECT) || ctx.has_trait(d, Traits::IS_TERMINATOR)
        };
        if ssa.op(op).preorder().skip(1).any(|o| !pure(o)) {
            return Err(String::from("body of 'memref.generic_atomic_rmw' should contain only operations with no side effects"));
        }
        Ok(())
    }
}

/// `memref.atomic_yield`：值的类型同父 op 的结果
pub struct AtomicYieldType;

impl ContextConstraint<(&ValueId,)> for AtomicYieldType {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (result,): (&ValueId,)) -> Result<(), String> {
        let Some(parent) = ssa.op(op).parent_op() else { return Ok(()) };
        let Some(want) = ssa.op(parent).results().first() else { return Ok(()) };
        let (want, got) = (ssa.value(*want).ty(), ssa.value(*result).ty());
        if want != got {
            return Err(format!("types mismatch between yield op: '{got}' and its parent: '{want}'", got = Printer::type_text(ssa.cfg().interners(), got), want = Printer::type_text(ssa.cfg().interners(), want)));
        }
        Ok(())
    }
}
