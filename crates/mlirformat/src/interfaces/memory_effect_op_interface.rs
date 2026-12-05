//! `MemoryEffectOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/SideEffectInterfaces.td` defines it.

/// An interface used to query information about the memory effects applied by
/// an operation.
///
pub trait MemoryEffectOpInterface<'a>: Op<'a> {
    /// Collects all of the operation's effects into `effects`.
    ///
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<EffectInstance>;
}

pub trait MemoryEffectOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: MemoryEffectOpInterface<'a>>(self, op: &T) -> Self::Out;
}

/// An op set's `MemoryEffectOpInterface`: a supertrait of [`Registry`](crate::Registry), as
/// nearly every pass asks for an op's effects; `#[mlir::dialect]` writes it of every dialect
pub trait MemoryEffectOpInterfaceOps<'a> {
    fn visit_memory_effect_op_interface<V: MemoryEffectOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// The effects `op` computes (`getEffects` of an op of `effects(custom)`); `None` when its op
/// does not implement the interface: its effects are then those its declaration gives
pub fn op_effects<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<EffectInstance>> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId);
    impl<'a, O: crate::Registry<'a>> MemoryEffectOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = Vec<EffectInstance>;
        fn visit<T: MemoryEffectOpInterface<'a>>(self, x: &T) -> Vec<EffectInstance> {
            x.get_effects(self.0, self.1)
        }
    }
    ssa.op(op).visit_memory_effect_op_interface(Get(ssa, op))
}

/// Whether `v` is a memref
fn is_memref<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> bool {
    matches!(ssa.value_type(v), Type::Shaped(s) if s.kind == ShapedKind::MemRef)
}

/// An access of llvm (`LoadOp::getEffects` / `StoreOp::getEffects`): `kind` on `addr`, and, volatile
/// or atomic monotonic or stricter, a write and a read of any memory
pub(crate) fn llvm_access_effects(kind: EffectKind, addr: ValueId, volatile: bool, synchronizing: bool) -> Vec<EffectInstance> {
    let mut out = vec![EffectInstance::on(kind, Some(addr))];
    if volatile || synchronizing {
        out.push(EffectInstance::on(EffectKind::Write, None));
        out.push(EffectInstance::on(EffectKind::Read, None));
    }
    out
}

/// `getGenericEffectsImpl` (LinalgOps.cpp) of a structured op whose inits are operands `inits`:
/// a read of each memref input; of each memref init, a read where the payload uses its value
/// (`always_read`: whatever the payload, as `SoftmaxOp::getEffects`) and a write
pub(crate) fn structured_effects<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, inits: &[usize], always_read: bool) -> Vec<EffectInstance> {
    let operands = ssa.operands(op);
    // the payload's argument of operand `i` (inputs then inits), where it has a payload
    let payload = ssa.regions(op).first().and_then(|r| ssa.blocks(*r).first()).map(|b| ssa.args(*b));
    let used = |i: usize| payload.is_none_or(|args| args.get(i).is_none_or(|a| ssa.has_uses(*a)));
    let mut out = Vec::new();
    for (_, v) in operands.iter().enumerate().filter(|(i, _)| !inits.contains(i)) {
        if is_memref(ssa, *v) {
            out.push(EffectInstance::on(EffectKind::Read, Some(*v)));
        }
    }
    for &i in inits {
        let v = operands[i];
        if !is_memref(ssa, v) {
            continue;
        }
        if always_read || used(i) {
            out.push(EffectInstance::on(EffectKind::Read, Some(v)));
        }
        out.push(EffectInstance::on(EffectKind::Write, Some(v)));
    }
    out
}

/// `getPackUnPackEffectsImpl` (LinalgOps.cpp): none of pure tensor semantics; else a read of a
/// memref source, a read and a write of a memref dest
pub(crate) fn pack_effects<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, source: ValueId, dest: ValueId) -> Vec<EffectInstance> {
    if crate::pure_tensor_semantics(ssa, op) {
        return Vec::new();
    }
    let mut out = Vec::new();
    if is_memref(ssa, source) {
        out.push(EffectInstance::on(EffectKind::Read, Some(source)));
    }
    if is_memref(ssa, dest) {
        out.push(EffectInstance::on(EffectKind::Read, Some(dest)));
        out.push(EffectInstance::on(EffectKind::Write, Some(dest)));
    }
    out
}
