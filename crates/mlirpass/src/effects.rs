//! Memory effects and speculation: from the effects ODS records for an op, or its
//! `MemoryEffectOpInterface` and `ConditionallySpeculatable`.

use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{EffectKind, EffectOn, Effects, Trait};

use mlirformat::interfaces::types::{EffectInstance, Speculatability};
use mlirformat::interfaces::side_effect_interfaces::{ConditionallySpeculatable, MemoryEffectOpInterface};
use crate::BodyCx;
use crate::{Body, OpId, ValueId};

impl Body<'_> {
    pub fn has(&self, op: OpId, t: Trait) -> bool {
        self[op].info.is_some_and(|i| i.has(t))
    }

    pub fn effects(&self, op: OpId) -> Effects {
        self[op].info.map_or(Effects::Unknown, |i| i.effects)
    }
}


impl Body<'_> {
    pub fn effects_of(&self, op: OpId) -> Option<Vec<EffectInstance>> {
        match self.effects(op) {
            Effects::Unknown => None,
            Effects::Known(list) => Some(
                list.iter()
                    .flat_map(|e| {
                        let values: Vec<Option<ValueId>> = match e.on {
                            EffectOn::Op => vec![None],
                            EffectOn::Operand(i) => self[op].op.parts().operands.get(i as usize).map_or_else(Vec::new, |g| g.iter().map(|v| Some(*v)).collect()),
                            EffectOn::Result(i) => vec![self[op].results.get(i as usize).copied()],
                        };
                        values.into_iter().map(|value| EffectInstance { kind: e.kind, value, resource: e.resource.into() })
                    })
                    .collect(),
            ),
            Effects::Custom => Some(self.custom_effects(op)),
        }
    }

    fn custom_effects(&self, op: OpId) -> Vec<EffectInstance> {
        match self.iface::<dyn MemoryEffectOpInterface<'static, BodyCx>>(op) {
            Some(i) => i.get_effects(self, op),
            None => vec![EffectInstance::on(EffectKind::Write, None), EffectInstance::on(EffectKind::Read, None)],
        }
    }

    pub fn registered(&self, op: OpId) -> bool {
        self[op].info.is_some()
    }

    pub fn might_have(&self, op: OpId, t: Trait) -> bool {
        !self.registered(op) || self.has(op, t)
    }

    fn recursive_effects(&self, op: OpId) -> bool {
        self.has(op, Trait::HasRecursiveMemoryEffects)
    }

    fn nested_ops(&self, op: OpId) -> Vec<OpId> {
        self[op].regions().iter().flat_map(|r| &self[*r].blocks).flat_map(|b| self.ops(*b)).collect()
    }

    pub fn is_memory_effect_free(&self, op: OpId) -> bool {
        match self.effects_of(op) {
            Some(e) if !e.is_empty() => return false,
            Some(_) if !self.recursive_effects(op) => return true,
            None if !self.recursive_effects(op) => return false,
            _ => {}
        }
        self.nested_ops(op).into_iter().all(|o| self.is_memory_effect_free(o))
    }

    fn speculatability(&self, op: OpId) -> Option<bool> {
        if self.has(op, Trait::AlwaysSpeculatableImplTrait) {
            return Some(false);
        }
        if self.has(op, Trait::RecursivelySpeculatableImplTrait) {
            return Some(true);
        }
        if !self.has(op, Trait::ConditionallySpeculatable) {
            return None;
        }
        match self.iface::<dyn ConditionallySpeculatable<'static, BodyCx>>(op)?.get_speculatability(self, op) {
            Speculatability::NotSpeculatable => None,
            Speculatability::Speculatable => Some(false),
            Speculatability::RecursivelySpeculatable => Some(true),
        }
    }

    pub fn is_speculatable(&self, op: OpId) -> bool {
        match self.speculatability(op) {
            None => false,
            Some(false) => true,
            Some(true) => self.nested_ops(op).into_iter().all(|o| self.is_speculatable(o)),
        }
    }

    pub fn is_pure(&self, op: OpId) -> bool {
        self.is_speculatable(op) && self.is_memory_effect_free(op)
    }

    pub fn has_only_effect(&self, op: OpId, kind: EffectKind) -> bool {
        self.effects_of(op).is_some_and(|e| !e.is_empty() && e.iter().all(|x| x.kind == kind))
    }

    pub fn has_effect(&self, op: OpId, kind: EffectKind) -> bool {
        self.effects_of(op).is_some_and(|e| e.iter().any(|x| x.kind == kind))
    }

    pub fn effects_recursively(&self, op: OpId) -> Option<Vec<EffectInstance>> {
        let mut out = Vec::new();
        let mut work = vec![op];
        while let Some(o) = work.pop() {
            let recursive = self.recursive_effects(o);
            if recursive {
                work.extend(self.nested_ops(o));
            }
            match self.effects_of(o) {
                Some(e) => out.extend(e),
                None if !recursive => return None,
                None => {}
            }
        }
        Some(out)
    }

    pub fn would_be_trivially_dead(&self, op: OpId) -> bool {
        if self.might_have(op, Trait::IsTerminator) || self.has(op, Trait::SymbolOpInterface) {
            return false;
        }
        let mut work = vec![op];
        while let Some(o) = work.pop() {
            let recursive = self.recursive_effects(o);
            if recursive {
                work.extend(self.nested_ops(o));
            }
            match self.effects_of(o) {
                Some(effects) => {
                    let own = |v: Option<ValueId>| v.is_some_and(|v| self.def_op(v) == Some(o));
                    let allocs: Vec<_> = effects.iter().filter(|e| e.kind == EffectKind::Allocate && own(e.value)).map(|e| e.value).collect();
                    if !effects.iter().all(|e| (e.value.is_some() && allocs.contains(&e.value)) || e.kind == EffectKind::Read) {
                        return false;
                    }
                }
                None if recursive => {}
                None => return false,
            }
        }
        true
    }

    pub fn is_trivially_dead(&self, op: OpId) -> bool {
        self[op].results.iter().all(|r| self[*r].uses.is_empty()) && self.would_be_trivially_dead(op)
    }
}
