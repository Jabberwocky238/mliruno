//! llvm 方言的副作用（同 `LLVMDialect.cpp` 的 `getEffects` 与 LLVMOps.td 里结果上的 `MemAlloc`）：
//! - `llvm.alloca`：分配结果（自动分配域）；
//! - `llvm.load` / `llvm.store`：读 / 写地址；易变或至少 monotonic 的原子访问另记一次不特定位置的读写；
//! - `llvm.inline_asm`：带 `has_side_effects` 时不特定位置的读写，否则没有副作用；
//! - `llvm.intr.experimental.noalias.scope.decl`：没有副作用（LLVM 里是 `inaccessiblememonly`，只给别名分析标出范围的起点；
//!   不登记就会被当成读写任意内存，内联带 noalias 参数的函数后挡住 GVN / LICM）。

use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::SsaCfg;
use mlirformat::dialects::llvm::{self, AtomicOrdering};

use super::{Effect, EffectKind, Effects, Resource};

/// 不特定位置的读写
fn read_write(out: &mut Vec<Effect>) {
    out.push(Effect { kind: EffectKind::Write, on: None, resource: Resource::Memory });
    out.push(Effect { kind: EffectKind::Read, on: None, resource: Resource::Memory });
}

/// 易变，或比 `unordered` 更强的原子访问
fn synchronizing(volatile: bool, ordering: Option<AtomicOrdering>) -> bool {
    volatile || !matches!(ordering, None | Some(AtomicOrdering::NotAtomic | AtomicOrdering::Unordered))
}

/// 别名范围的声明：对可见内存没有副作用
impl<'a> Effects<'a> for llvm::NoAliasScopeDeclOp {
    fn effects(&self, _ssa: &SsaCfg<'a>, _op: OpId, _out: &mut Vec<Effect>) {}
}

/// 栈上分配（同上游 `MemAlloc<AutomaticAllocationScopeResource>`）
impl<'a> Effects<'a> for llvm::AllocaOp {
    fn effects(&self, ssa: &SsaCfg<'a>, op: OpId, out: &mut Vec<Effect>) {
        out.push(Effect { resource: Resource::AutomaticAllocationScope, ..Effect::alloc(ssa.op(op).result(0)) });
    }
}

impl<'a> Effects<'a> for llvm::LoadOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::read(self.addr));
        if synchronizing(self.volatile_, self.ordering) {
            read_write(out);
        }
    }
}

impl<'a> Effects<'a> for llvm::StoreOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::write(self.addr));
        if synchronizing(self.volatile_, self.ordering) {
            read_write(out);
        }
    }
}

impl<'a> Effects<'a> for llvm::InlineAsmOp {
    fn effects(&self, _: &SsaCfg<'a>, _: OpId, out: &mut Vec<Effect>) {
        if self.has_side_effects {
            read_write(out);
        }
    }
}
