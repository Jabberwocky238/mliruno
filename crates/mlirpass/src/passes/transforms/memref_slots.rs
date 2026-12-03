use alloc::vec::Vec;

use mlirformat::{Attribute, Shaped, ShapedKind, Type};

use crate::MemrefSlots;
use super::memslot::{Destructurable, Promotable, Slots};
use mlirformat::interfaces::types::{Deletion, DestructurableMemorySlot, MemorySlot};
use crate::{Body, OpData, OpId, Rewriter, Use, ValueId};
use mlirformat::Const;
use mlirformat::memref;

struct Access<'o> {
    memref: ValueId,
    indices: &'o [ValueId],
    stored: Option<ValueId>,
}

impl<'o> TryFrom<&'o crate::OpNode<'_>> for Access<'o> {
    type Error = ();

    fn try_from(d: &'o crate::OpNode<'_>) -> Result<Self, ()> {
        if let Some(l) = d.typed::<mlirformat::memref::LoadOp<'_>>() {
            return Ok(Self { memref: l.memref, indices: &l.indices, stored: None });
        }
        let s = d.typed::<mlirformat::memref::StoreOp<'_>>().ok_or(())?;
        Ok(Self { memref: s.memref, indices: &s.indices, stored: Some(s.value) })
    }
}

impl<'a> Body<'a> {
    fn memref_access(&self, op: OpId) -> Option<Access<'_>> {
        Access::try_from(&self[op]).ok()
    }

    fn memref_index(&self, op: OpId) -> Option<Attribute<'a>> {
        let a = self.memref_access(op)?;
        let dims = self[a.memref].ty.dims()?;
        let coord = |(v, d): (&ValueId, &i64)| {
            let n = self.const_int(*v)?.unsigned();
            (n < *d as u128).then(|| Attribute::index(n as i64))
        };
        a.indices.iter().zip(&dims).map(coord).collect::<Option<_>>().map(Attribute::Array)
    }
}

impl MemrefSlots {
    fn static_memref<'a>(ty: &Type<'a>) -> Option<(Vec<i64>, Type<'a>)> {
        let Type::Shaped(s) = ty else { return None };
        (s.kind == ShapedKind::MemRef).then_some(())?;
        ty.element_count()?;
        Some((s.dims()?, (*s.elem).clone()))
    }

    fn sub_allocators<'a>(rw: &mut Rewriter<'_, 'a>, make: &dyn Fn(&mut Rewriter<'_, 'a>, Type<'a>) -> OpId, alloc: OpId, slot: &DestructurableMemorySlot<'a>, used: &[Attribute<'a>], allocators: &mut Vec<OpId>) -> Vec<(Attribute<'a>, MemorySlot<'a>)> {
        rw.set_after(alloc);
        let loc = rw.body[alloc].loc();
        let mut sub = |index: &Attribute<'a>| {
            let elem = slot.subelements.iter().find(|(i, _)| i == index).expect("a used index is a subelement").1.clone();
            let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(Vec::new()), elem: elem.clone().into(), extras: Vec::new() }));
            let op = make(rw, ty);
            rw.body[op].set_loc(loc.clone());
            allocators.push(op);
            (index.clone(), MemorySlot { ptr: rw.body[op].results[0], elem })
        };
        used.iter().map(&mut sub).collect()
    }

    fn drop_default(rw: &mut Rewriter<'_, '_>, default: Option<ValueId>) {
        if let Some(d) = default.filter(|d| rw.body[*d].uses.is_empty()).and_then(|d| rw.body.def_op(d)) {
            rw.erase_op(d);
        }
    }
}

impl Promotable for MemrefSlots {
    fn dialect(&self) -> &str {
        "memref"
    }

    fn promotable_slots<'a>(&self, b: &Body<'a>, op: OpId) -> Option<Vec<MemorySlot<'a>>> {
        (b[op].is::<memref::AllocaOp>()).then_some(())?;
        let ptr = b[op].results[0];
        let one = Self::static_memref(&b[ptr].ty).filter(|(dims, _)| dims.iter().product::<i64>() == 1);
        Some(one.map(|(_, elem)| MemorySlot { ptr, elem }).into_iter().collect())
    }

    fn default_value<'a>(&self, rw: &mut Rewriter<'_, 'a>, alloc: OpId, slot: &MemorySlot<'a>) -> ValueId {
        let p = rw.emit(mlirformat::ub::PoisonOp::new(Some(Attribute::dialect("ub.poison", "")), slot.elem.clone()));
        let loc = rw.body[alloc].loc();
        rw.body[p].set_loc(loc);
        rw.body[p].results[0]
    }

    fn handle_promotion_complete<'a>(&self, rw: &mut Rewriter<'_, 'a>, alloc: OpId, _: &MemorySlot<'a>, default: Option<ValueId>) -> Option<OpId> {
        Self::drop_default(rw, default);
        rw.erase_op(alloc);
        None
    }

    fn is_mem_op(&self, b: &Body<'_>, op: OpId) -> bool {
        b.memref_access(op).is_some()
    }

    fn loads_from<'a>(&self, b: &Body<'a>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        b.memref_access(op).is_some_and(|a| a.stored.is_none() && a.memref == slot.ptr)
    }

    fn stores_to<'a>(&self, b: &Body<'a>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        b.memref_access(op).is_some_and(|a| a.stored.is_some() && a.memref == slot.ptr)
    }

    fn stored<'a>(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, _: &MemorySlot<'a>, _: ValueId) -> ValueId {
        rw.body.memref_access(op).and_then(|a| a.stored).expect("getStored is only asked of a memref.store")
    }

    fn can_uses_be_removed<'a>(&self, b: &Body<'a>, op: OpId, slot: Option<&MemorySlot<'a>>, blocking: &[Use], _: &mut Vec<Use>) -> Option<bool> {
        let (a, slot) = (b.memref_access(op)?, slot?);
        let moved = a.stored.unwrap_or_else(|| b[op].results[0]);
        let [u] = blocking else { return Some(false) };
        Some(b[u.op].operands()[u.index as usize] == slot.ptr && a.memref == slot.ptr && moved != slot.ptr && b[moved].ty == slot.elem)
    }

    fn remove_blocking_uses<'a>(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, _: Option<&MemorySlot<'a>>, _: &[Use], reaching: Option<ValueId>) -> Deletion {
        if rw.body[op].is::<memref::LoadOp>() {
            let r = rw.body[op].results[0];
            rw.replace_all_uses(r, reaching.expect("a load has a reaching definition"));
        }
        Deletion::Delete
    }
}

impl Destructurable for MemrefSlots {
    fn dialect(&self) -> &str {
        "memref"
    }

    fn subelements<'a>(&self, ty: &Type<'a>) -> Option<Vec<(Attribute<'a>, Type<'a>)>> {
        let (dims, elem) = Self::static_memref(ty)?;
        let n: i64 = dims.iter().product();
        (n <= 16 && n != 1).then_some(())?;
        let at = |mut k: i64| {
            let coord = |d: &i64| {
                let d = (*d).max(1);
                let c = k % d;
                k /= d;
                Attribute::index(c)
            };
            (Attribute::Array(dims.iter().map(coord).collect()), elem.clone())
        };
        Some((0..n.max(1)).map(at).collect())
    }

    fn type_at<'a>(&self, ty: &Type<'a>, index: &Attribute<'a>) -> Option<Type<'a>> {
        let ((dims, elem), Attribute::Array(coords)) = (Self::static_memref(ty)?, index) else { return None };
        let valid = |(c, d): (&Attribute<'a>, &i64)| matches!(c, Attribute::Int { ty: Some(Type::Index), .. }) && Const::try_from(c).ok().and_then(|c| c.as_int()).is_some_and(|v| (0..*d as i128).contains(&v.signed()));
        (coords.len() == dims.len() && coords.iter().zip(&dims).all(valid)).then_some(elem)
    }

    fn destructurable_slots<'a>(&self, cx: Slots<'_>, b: &Body<'a>, op: OpId) -> Option<Vec<DestructurableMemorySlot<'a>>> {
        (b[op].is::<memref::AllocaOp>()).then_some(())?;
        let ptr = b[op].results[0];
        let ty = &b[ptr].ty;
        Some(cx.subelements(ty).map(|subelements| DestructurableMemorySlot { slot: MemorySlot { ptr, elem: ty.clone() }, subelements }).into_iter().collect())
    }

    fn destructure<'a>(&self, _: Slots<'_>, rw: &mut Rewriter<'_, 'a>, alloc: OpId, slot: &DestructurableMemorySlot<'a>, used: &[Attribute<'a>], allocators: &mut Vec<OpId>) -> Vec<(Attribute<'a>, MemorySlot<'a>)> {
        Self::sub_allocators(rw, &|rw, ty| rw.emit(memref::AllocaOp::new(Vec::new(), Vec::new(), None, Type::Index, Type::Index, ty)), alloc, slot, used, allocators)
    }

    fn handle_destructuring_complete<'a>(&self, rw: &mut Rewriter<'_, 'a>, alloc: OpId, _: &DestructurableMemorySlot<'a>) -> Option<OpId> {
        rw.erase_op(alloc);
        None
    }

    fn is_accessor(&self, b: &Body<'_>, op: OpId) -> bool {
        b.memref_access(op).is_some()
    }

    fn can_rewire<'a>(&self, _: Slots<'_>, b: &Body<'a>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, _: &mut Vec<MemorySlot<'a>>) -> bool {
        let ptr = slot.slot.ptr;
        let Some(index) = b.memref_access(op).filter(|a| a.memref == ptr && a.stored != Some(ptr)).and_then(|_| b.memref_index(op)) else { return false };
        if !used.contains(&index) {
            used.push(index);
        }
        true
    }

    fn rewire<'a>(&self, _: Slots<'_>, rw: &mut Rewriter<'_, 'a>, op: OpId, _: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)]) -> Deletion {
        let index = rw.body.memref_index(op).expect("canRewire checked the index");
        let ptr = subslots.iter().find(|(i, _)| *i == index).expect("a used index").1.ptr;
        let keep = usize::from(rw.body[op].is::<memref::StoreOp>());
        let operands: crate::Ids<_> = rw.body[op].operands()[..keep].iter().copied().chain([ptr]).collect();
        rw.modify(op, |b| b.set_operands(op, operands));
        Deletion::Keep
    }
}

#[cfg(feature = "dialect.test")]
pub struct TestSlots;

#[cfg(feature = "dialect.test")]
impl TestSlots {
    const ALLOCA: &str = "test.multi_slot_alloca";

    fn without<'a>(rw: &mut Rewriter<'_, 'a>, alloc: OpId, ptr: ValueId) -> Option<OpId> {
        let rest: Vec<ValueId> = rw.body[alloc].results.iter().copied().filter(|r| *r != ptr).collect();
        let (ip, loc, types) = (rw.ip, rw.body[alloc].loc(), rw.body.types(&rest));
        let new = (!rest.is_empty()).then(|| {
            rw.set_before(alloc);
            let new = rw.create(OpData { loc, ..OpData::build(Self::ALLOCA) }, &types);
            for (old, new) in rest.iter().zip(rw.body[new].results.clone()) {
                rw.replace_all_uses(*old, new);
            }
            new
        });
        rw.ip = ip;
        rw.erase_op(alloc);
        new
    }
}

#[cfg(feature = "dialect.test")]
#[derive(Clone, Copy, PartialEq, Eq)]
enum TestUser {
    Alias,
    CastAlias,
    DualAlias,
    PartialAlias,
    Tracker,
}

#[cfg(feature = "dialect.test")]
impl TestUser {
    const TABLE: &[(&str, TestUser)] = &[
        ("test.transparent_alias", TestUser::Alias),
        ("test.transparent_cast_alias", TestUser::CastAlias),
        ("test.transparent_dual_alias", TestUser::DualAlias),
        ("test.partial_alias", TestUser::PartialAlias),
        ("test.slot_tracker", TestUser::Tracker),
    ];

    fn of(b: &Body<'_>, op: OpId) -> Option<Self> {
        Self::TABLE.iter().find(|(n, _)| *n == b[op].name()).map(|(_, k)| *k)
    }

    fn cast<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, inputs: &[ValueId], ty: &Type<'a>) -> ValueId {
        let loc = rw.body[op].loc();
        let types = rw.body.types(inputs);
        let c = rw.emit(mlirformat::builtin::UnrealizedConversionCast::new(inputs.to_vec(), types, alloc::vec![ty.clone()]));
        rw.body[c].set_loc(loc);
        rw.body[c].results[0]
    }

    fn cast_if_needed<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, value: ValueId, ty: &Type<'a>) -> ValueId {
        if rw.body[value].ty == *ty { value } else { Self::cast(rw, op, &[value], ty) }
    }
}

#[cfg(feature = "dialect.test")]
impl Promotable for TestSlots {
    fn dialect(&self) -> &str {
        "test"
    }

    fn can_uses_be_removed<'a>(&self, b: &Body<'a>, op: OpId, slot: Option<&MemorySlot<'a>>, blocking: &[Use], new_blocking: &mut Vec<Use>) -> Option<bool> {
        let k = TestUser::of(b, op).filter(|_| slot.is_none())?;
        if k == TestUser::Tracker {
            let [u] = blocking else { return Some(false) };
            return Some(u.index == 0);
        }
        for r in &b[op].results {
            new_blocking.extend(b.use_list(*r));
        }
        Some(true)
    }

    fn remove_blocking_uses<'a>(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, _: Option<&MemorySlot<'a>>, _: &[Use], _: Option<ValueId>) -> Deletion {
        if TestUser::of(rw.body, op).is_some() { Deletion::Delete } else { Deletion::Keep }
    }

    fn requires_replaced_values(&self, b: &Body<'_>, op: OpId) -> bool {
        TestUser::of(b, op) == Some(TestUser::Tracker)
    }

    fn visit_replaced_values<'a>(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, replaced: &[(OpId, ValueId)]) {
        let (loc, name) = (rw.body[op].loc(), rw.body[op].get("name").unwrap_or(Attribute::Unit));
        for (at, v) in replaced {
            rw.set_after(*at);
            rw.create(OpData { loc: loc.clone(), ..OpData::build("test.tracked_value").operands(&[*v]).with("name", name.clone()) }, &[]);
        }
    }

    fn slot_aliases<'a>(&self, b: &Body<'a>, op: OpId, operand: usize, _: &MemorySlot<'a>) -> Option<Vec<MemorySlot<'a>>> {
        let k = TestUser::of(b, op).filter(|k| *k != TestUser::Tracker)?;
        if operand != 0 {
            return Some(Vec::new());
        }
        let n = if k == TestUser::DualAlias { 2 } else { 1 };
        Some(b[op].results.iter().take(n).map(|r| MemorySlot { ptr: *r, elem: b[*r].ty.element_type().clone() }).collect())
    }

    fn project_to_alias<'a>(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, _: &MemorySlot<'a>, alias: &MemorySlot<'a>, value: ValueId) -> ValueId {
        match TestUser::of(rw.body, op) {
            Some(TestUser::CastAlias | TestUser::DualAlias) => TestUser::cast_if_needed(rw, op, value, &alias.elem),
            Some(TestUser::PartialAlias) => TestUser::cast(rw, op, &[value], &alias.elem),
            _ => value,
        }
    }

    fn project_to_slot<'a>(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, parent: &MemorySlot<'a>, _: &MemorySlot<'a>, value: ValueId, reaching: ValueId) -> ValueId {
        match TestUser::of(rw.body, op) {
            Some(TestUser::CastAlias | TestUser::DualAlias) => TestUser::cast_if_needed(rw, op, value, &parent.elem),
            Some(TestUser::PartialAlias) => TestUser::cast(rw, op, &[value, reaching], &parent.elem),
            _ => value,
        }
    }

    fn promotable_slots<'a>(&self, b: &Body<'a>, op: OpId) -> Option<Vec<MemorySlot<'a>>> {
        (b[op].name() == Self::ALLOCA).then_some(())?;
        Some(b[op].results.iter().map(|r| MemorySlot { ptr: *r, elem: b[*r].ty.element_type().clone() }).collect())
    }

    fn default_value<'a>(&self, rw: &mut Rewriter<'_, 'a>, alloc: OpId, slot: &MemorySlot<'a>) -> ValueId {
        let data = OpData { loc: rw.body[alloc].loc(), ..OpData::build("test.constant").with("value", Attribute::i32(42)) };
        let c = rw.create(data, core::slice::from_ref(&slot.elem));
        rw.body[c].results[0]
    }

    fn handle_promotion_complete<'a>(&self, rw: &mut Rewriter<'_, 'a>, alloc: OpId, slot: &MemorySlot<'a>, default: Option<ValueId>) -> Option<OpId> {
        MemrefSlots::drop_default(rw, default);
        Self::without(rw, alloc, slot.ptr)
    }
}

#[cfg(feature = "dialect.test")]
impl Destructurable for TestSlots {
    fn dialect(&self) -> &str {
        "test"
    }

    fn destructurable_slots<'a>(&self, cx: Slots<'_>, b: &Body<'a>, op: OpId) -> Option<Vec<DestructurableMemorySlot<'a>>> {
        (b[op].name() == Self::ALLOCA).then_some(())?;
        let slot = |r: &ValueId| cx.subelements(&b[*r].ty).map(|subelements| DestructurableMemorySlot { slot: MemorySlot { ptr: *r, elem: b[*r].ty.clone() }, subelements });
        Some(b[op].results.iter().filter_map(slot).collect())
    }

    fn destructure<'a>(&self, _: Slots<'_>, rw: &mut Rewriter<'_, 'a>, alloc: OpId, slot: &DestructurableMemorySlot<'a>, used: &[Attribute<'a>], allocators: &mut Vec<OpId>) -> Vec<(Attribute<'a>, MemorySlot<'a>)> {
        MemrefSlots::sub_allocators(rw, &|rw, ty| rw.create(OpData::build(Self::ALLOCA), &[ty]), alloc, slot, used, allocators)
    }

    fn handle_destructuring_complete<'a>(&self, rw: &mut Rewriter<'_, 'a>, alloc: OpId, slot: &DestructurableMemorySlot<'a>) -> Option<OpId> {
        Self::without(rw, alloc, slot.slot.ptr)
    }
}
