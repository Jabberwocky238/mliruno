//! `spirv-unify-aliased-resource` (upstream `UnifyAliasedResourcePass`): the `aliased` global
//! variables of one descriptor (set, binding) unified into the one whose element type the others
//! can be read as; their addressofs, access chains, loads and stores rewritten to it (indices
//! scaled, values bitcast or assembled from narrower loads)
//!
//! Upstream runs it as a partial conversion; here each op to change is found on the IR as it was
//! (with the pointer type it read) and the ops are rewritten in order, definitions before uses.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Const, Contains, Error, OpId, ShapedKind, Str, Type, ValueId, SSA};
use mlirformat::spirv::{self, SpirvType};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::Rewriter;

/// The ops the pass looks at or makes
pub(crate) trait UnifyRegistry<'a>:
    mlirformat::Registry<'a> + Contains<spirv::ModuleOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> + Contains<spirv::AccessChainOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::StoreOp<'a>> + Contains<spirv::BitcastOp<'a>> + Contains<spirv::SDivOp<'a>> + Contains<spirv::SModOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::CompositeConstructOp<'a>>
{
}

impl<'a, O> UnifyRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<spirv::ModuleOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> + Contains<spirv::AccessChainOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::StoreOp<'a>> + Contains<spirv::BitcastOp<'a>> + Contains<spirv::SDivOp<'a>> + Contains<spirv::SModOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::ConstantOp<'a>> + Contains<spirv::CompositeConstructOp<'a>>
{
}

type Descriptor = (i64, i64);

fn symbol_text(a: &Attribute<'_>) -> Option<String> {
    match a {
        Attribute::SymbolRef(p) => p.last().map(|s| String::from(&**s)),
        a => mlirformat::str_of(a).map(String::from),
    }
}

/// Property or discardable attribute `name` of `op`
fn attr<'a, O: UnifyRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    mlirformat::Registry::prop(ssa.op(op), name).or_else(|| ssa.attrs(op).iter().find(|a| &*a.name == name).map(|a| a.value.clone().unwrap_or(Attribute::Unit)))
}

fn int<'a, O: UnifyRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<i64> {
    attr(ssa, op, name).and_then(|a| Const::try_from(&a).ok()?.as_int()).map(|i| i.signed() as i64)
}

fn var_name<'a, O: UnifyRegistry<'a>>(ssa: &SSA<'a, O>, g: OpId) -> String {
    ssa.get::<spirv::GlobalVariableOp<'a>>(g).and_then(|v| symbol_text(&v.sym_name)).unwrap_or_default()
}

fn is_scalar(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { .. } | Type::Float(_))
}

fn is_vector(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.kind == ShapedKind::Vector)
}

fn bytes(t: &Type<'_>) -> Option<i64> {
    let bits = t.element_type().bit_width().filter(|b| *b != 1)?;
    Some(i64::from(bits / 8) * t.element_count()? as i64)
}

fn pointee<'a>(t: &Type<'a>) -> Option<Type<'a>> {
    match SpirvType::try_from(t) {
        Ok(SpirvType::Ptr { pointee, .. }) => Some((*pointee).clone()),
        _ => None,
    }
}

/// The aliased variables of each descriptor, their canonical one and element types
#[derive(Default)]
struct AliasAnalysis<'a> {
    canonical: BTreeMap<Descriptor, String>,
    descriptor: BTreeMap<String, Descriptor>,
    elem: BTreeMap<String, Type<'a>>,
}

impl<'a> AliasAnalysis<'a> {
    fn collect<O: UnifyRegistry<'a>>(ssa: &SSA<'a, O>, module: OpId) -> BTreeMap<Descriptor, Vec<OpId>> {
        let mut out: BTreeMap<Descriptor, Vec<OpId>> = BTreeMap::new();
        for o in ssa.preorder(module) {
            if ssa.get::<spirv::GlobalVariableOp<'a>>(o).is_some()
                && attr(ssa, o, "aliased").is_some()
                && let (Some(set), Some(binding)) = (int(ssa, o, "descriptor_set"), int(ssa, o, "binding"))
            {
                out.entry((set, binding)).or_default().push(o);
            }
        }
        out
    }

    fn runtime_array_elem(t: &Type<'a>) -> Option<Type<'a>> {
        let Ok(SpirvType::Struct { members: Some(ms), .. }) = SpirvType::try_from(&pointee(t)?) else { return None };
        let [m] = &ms[..] else { return None };
        match SpirvType::try_from(&m.ty) {
            Ok(SpirvType::RuntimeArray { elem, .. }) => Some((*elem).clone()),
            _ => None,
        }
    }

    /// The index of the element type the others can be read as
    fn deduce(types: &[Type<'_>]) -> Option<usize> {
        let (mut scalar_bits, mut vector_bits, mut vector_at) = (Vec::new(), Vec::new(), Vec::new());
        for (i, t) in types.iter().enumerate() {
            if is_vector(t) {
                if t.element_count()? % 2 != 0 {
                    return None;
                }
                scalar_bits.push(i64::from(t.element_type().bit_width()?));
                vector_bits.push(bytes(t)? * 8);
                vector_at.push(i);
            } else {
                scalar_bits.push(i64::from(t.bit_width()?));
            }
        }
        if !vector_bits.is_empty() {
            let (pos, min) = vector_bits.iter().enumerate().min_by_key(|(_, b)| **b).map(|(p, b)| (p, *b))?;
            if vector_bits.iter().any(|b| b % min != 0) {
                return None;
            }
            let index = vector_at[pos];
            let base = scalar_bits[index];
            return scalar_bits.iter().all(|b| b % base == 0).then_some(index);
        }
        let (pos, min) = scalar_bits.iter().enumerate().min_by_key(|(_, b)| **b).map(|(p, b)| (p, *b))?;
        scalar_bits.iter().all(|b| b % min == 0).then_some(pos)
    }

    fn new<O: UnifyRegistry<'a>>(ssa: &SSA<'a, O>, module: OpId) -> Self {
        let mut a = Self::default();
        for (d, vars) in Self::collect(ssa, module) {
            let types = vars.iter().map(|v| match ssa.get::<spirv::GlobalVariableOp<'a>>(*v).map(|g| &g.type_) {
                Some(Attribute::Type(t)) => Self::runtime_array_elem(t).filter(|e| is_scalar(e) || is_vector(e)),
                _ => None,
            });
            let Some(types) = types.collect::<Option<Vec<_>>>() else { continue };
            let Some(index) = Self::deduce(&types) else { continue };
            a.canonical.insert(d, var_name(ssa, vars[index]));
            for (v, t) in vars.iter().zip(types) {
                a.descriptor.insert(var_name(ssa, *v), d);
                a.elem.insert(var_name(ssa, *v), t);
            }
        }
        a
    }

    fn canonical_of(&self, var: &str) -> Option<&str> {
        self.canonical.get(self.descriptor.get(var)?).map(String::as_str)
    }

    fn should_unify<O: UnifyRegistry<'a>>(&self, ssa: &SSA<'a, O>, op: Option<OpId>) -> bool {
        let Some(op) = op else { return false };
        if ssa.get::<spirv::GlobalVariableOp<'a>>(op).is_some() {
            let name = var_name(ssa, op);
            return self.canonical_of(&name).is_some_and(|c| c != name);
        }
        if let Some(a) = ssa.get::<spirv::AddressOfOp<'a>>(op) {
            return symbol_text(&a.variable).is_some_and(|v| self.canonical_of(&v).is_some_and(|c| c != v));
        }
        if ssa.get::<spirv::AccessChainOp<'a>>(op).is_some() || ssa.get::<spirv::LoadOp<'a>>(op).is_some() || ssa.get::<spirv::StoreOp<'a>>(op).is_some() {
            return self.should_unify(ssa, ssa.defining_op(ssa.operand(op, 0)));
        }
        false
    }
}

/// The integer a `spirv.Constant` defining `v` holds
fn const_int<'a, O: UnifyRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<i64> {
    let c = ssa.get::<spirv::ConstantOp<'a>>(ssa.defining_op(v)?)?;
    Some(Const::try_from(&c.value).ok()?.as_int()?.signed() as i64)
}

/// The pointer type an access chain of `base` by `indices` gives
fn chain_type<'a, O: UnifyRegistry<'a>>(ssa: &SSA<'a, O>, base: &Type<'a>, indices: &[ValueId]) -> Option<Type<'a>> {
    let Ok(SpirvType::Ptr { pointee, storage }) = SpirvType::try_from(base) else { return None };
    let mut t = (*pointee).clone();
    for i in indices {
        t = match SpirvType::try_from(&t) {
            Ok(SpirvType::Struct { members: Some(ms), .. }) => ms.get(const_int(ssa, *i)? as usize)?.ty.clone(),
            Ok(SpirvType::Array { elem, .. } | SpirvType::RuntimeArray { elem, .. }) => (*elem).clone(),
            Ok(SpirvType::Matrix { column, .. }) => (*column).clone(),
            _ => t.element_type().clone(),
        };
    }
    Some(SpirvType::ptr(t, &storage))
}

/// An op to rewrite, with what it read before anything changed
enum Todo<'a> {
    AddressOf(OpId, String),
    AccessChain(OpId, String),
    Load(OpId, Type<'a>),
    Store(OpId, Type<'a>),
}

struct U<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: UnifyRegistry<'a>> U<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn constant(&mut self, ty: Type<'a>, value: Attribute<'a>) -> ValueId {
        self.rw.put(spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant: ty }, Vec::new(), None))
    }

    fn bitcast(&mut self, operand: ValueId, result: Type<'a>) -> ValueId {
        let operand_ty = self.ty(operand);
        self.rw.put(spirv::BitcastOp::default(), spirv::BitcastOp::state(spirv::BitcastOpParts { operand, operand_ty, result }, Vec::new(), None))
    }

    fn access_chain(&mut self, base_ptr: ValueId, indices: Vec<ValueId>, component_ptr: Type<'a>) -> ValueId {
        let base_ptr_ty = self.ty(base_ptr);
        let indices_ty = indices.iter().map(|v| self.ty(*v)).collect();
        self.rw.put(spirv::AccessChainOp::default(), spirv::AccessChainOp::state(spirv::AccessChainOpParts { base_ptr, indices, base_ptr_ty, indices_ty, component_ptr }, Vec::new(), None))
    }

    fn load(&mut self, ptr: ValueId, value: Type<'a>) -> ValueId {
        let ptr_ty = self.ty(ptr);
        self.rw.put(spirv::LoadOp::default(), spirv::LoadOp::state(spirv::LoadOpParts { ptr, ptr_ty, value }, Vec::new(), None))
    }

    fn addressof(&mut self, module: OpId, op: OpId, dst: &str) -> bool {
        let ssa = self.rw.ssa();
        let Some(&top) = ssa.regions(module).first().and_then(|r| ssa.blocks(*r).first()) else { return false };
        let global = ssa.block_ops(top).find(|g| ssa.get::<spirv::GlobalVariableOp<'a>>(*g).is_some() && var_name(ssa, *g) == dst);
        let Some(Attribute::Type(ty)) = global.and_then(|g| ssa.get::<spirv::GlobalVariableOp<'a>>(g)).map(|g| g.type_.clone()) else { return false };
        let variable = Attribute::SymbolRef(vec![Str::from(String::from(dst))]);
        self.rw.replace_with(op, spirv::AddressOfOp { variable }, spirv::AddressOfOp::state(spirv::AddressOfOpParts { pointer: ty }, Vec::new(), None));
        true
    }

    fn chain(&mut self, an: &AliasAnalysis<'a>, op: OpId, src: &str) -> bool {
        let Some(dst) = an.canonical_of(src) else { return false };
        let (Some(st), Some(dt)) = (an.elem.get(src).cloned(), an.elem.get(dst).cloned()) else { return false };
        let ops: Vec<ValueId> = self.rw.ssa().operands(op).to_vec();
        let base = ops[0];
        let mut indices = ops[1..].to_vec();
        let same_width = is_scalar(&st) && is_scalar(&dt) && st.bit_width() == dt.bit_width();
        if st != dt && !same_width {
            let (Some(sb), Some(db)) = (bytes(&st), bytes(&dt)) else { return false };
            let Some(&old) = indices.last() else { return false };
            let ity = self.ty(old);
            let n = indices.len() - 1;
            if is_scalar(&st) && is_vector(&dt) {
                let ratio = self.constant(ity.clone(), Attribute::integer(i128::from(db / sb), ity.clone()));
                let div = self.rw.put(spirv::SDivOp::default(), spirv::SDivOp::state(spirv::SDivOpParts { operand1: old, operand2: ratio, result: ity.clone() }, Vec::new(), None));
                let rem = self.rw.put(spirv::SModOp::default(), spirv::SModOp::state(spirv::SModOpParts { operand1: old, operand2: ratio, result: ity }, Vec::new(), None));
                indices[n] = div;
                indices.push(rem);
            } else if is_vector(&st) == is_vector(&dt) {
                let ratio = self.constant(ity.clone(), Attribute::integer(i128::from(sb / db), ity.clone()));
                indices[n] = self.rw.put(spirv::IMulOp::default(), spirv::IMulOp::state(spirv::IMulOpParts { operand1: old, operand2: ratio, result: ity }, Vec::new(), None));
            } else {
                return false;
            }
        }
        let base_ty = self.ty(base);
        let Some(ty) = chain_type(self.rw.ssa(), &base_ty, &indices) else { return false };
        let v = self.access_chain(base, indices, ty);
        self.rw.replace_op(op, &[v]);
        true
    }

    /// Load `op` that read a pointer to `st` before
    fn load_as(&mut self, op: OpId, st: Type<'a>) -> bool {
        let ptr = self.rw.ssa().operand(op, 0);
        let Some(dt) = pointee(&self.ty(ptr)) else { return false };
        let first = self.load(ptr, dt.clone());
        if st == dt {
            self.rw.replace_op(op, &[first]);
            return true;
        }
        let (ss, ds) = (is_scalar(&st), is_scalar(&dt));
        if ss && ds && st.bit_width() == dt.bit_width() {
            let v = self.bitcast(first, st);
            self.rw.replace_op(op, &[v]);
            return true;
        }
        let (sv, dv) = (is_vector(&st), is_vector(&dt));
        if !((ss && ds) || (sv && dv)) {
            return false;
        }
        let (Some(sb), Some(db)) = (bytes(&st), bytes(&dt)) else { return false };
        let ratio = sb / db;
        if ratio > 4 {
            return false;
        }
        let Some(ac) = self.rw.ssa().defining_op(ptr).filter(|d| self.rw.ssa().get::<spirv::AccessChainOp<'a>>(*d).is_some()) else { return false };
        let one = self.constant(Type::int(32), Attribute::i32(1));
        let ac_ops: Vec<ValueId> = self.rw.ssa().operands(ac).to_vec();
        let base = ac_ops[0];
        let mut indices = ac_ops[1..].to_vec();
        let mut parts = vec![first];
        for _ in 1..ratio {
            let n = indices.len() - 1;
            indices[n] = self.rw.put(spirv::IAddOp::default(), spirv::IAddOp::state(spirv::IAddOpParts { operand1: indices[n], operand2: one, result: Type::int(32) }, Vec::new(), None));
            let base_ty = self.ty(base);
            let Some(pt) = chain_type(self.rw.ssa(), &base_ty, &indices) else { return false };
            let chain = self.access_chain(base, indices.clone(), pt);
            parts.push(self.load(chain, dt.clone()));
        }
        let vector_ty = if sv { st.clone() } else { Type::vector(&[ratio], &[], dt.clone()) };
        if sv && dv && st.element_type() != dt.element_type() {
            let se = st.element_type().clone();
            let count = db / i64::from(se.bit_width().unwrap_or(8) / 8);
            let cast = if count > 1 { Type::vector(&[count], &[], se) } else { se };
            for p in parts.iter_mut() {
                *p = self.bitcast(*p, cast.clone());
            }
        }
        let constituents_ty = parts.iter().map(|v| self.ty(*v)).collect();
        let mut v = self.rw.put(spirv::CompositeConstructOp::default(), spirv::CompositeConstructOp::state(spirv::CompositeConstructOpParts { constituents: parts, constituents_ty, result: vector_ty }, Vec::new(), None));
        if !sv {
            v = self.bitcast(v, st);
        }
        self.rw.replace_op(op, &[v]);
        true
    }

    /// Store `op` that wrote through a pointer to `st` before
    fn store_as(&mut self, op: OpId, st: Type<'a>) -> bool {
        let ops: Vec<ValueId> = self.rw.ssa().operands(op).to_vec();
        let Some(dt) = pointee(&self.ty(ops[0])) else { return false };
        if !is_scalar(&st) || !is_scalar(&dt) || st.bit_width() != dt.bit_width() {
            return false;
        }
        let mut value = ops[1];
        if st != dt {
            value = self.bitcast(value, dt);
        }
        let Some(old) = self.rw.ssa().get::<spirv::StoreOp<'a>>(op).cloned() else { return false };
        let (ptr_ty, value_ty) = (self.ty(ops[0]), self.ty(value));
        let parts = spirv::StoreOpParts { ptr: ops[0], value, ptr_ty, value_ty };
        self.rw.replace_with(op, spirv::StoreOp { memory_access: old.memory_access, alignment: old.alignment }, spirv::StoreOp::state(parts, Vec::new(), None));
        true
    }
}

/// `spirv-unify-aliased-resource`, on a `spirv.module`
pub struct SpirvUnifyAliasedResource;

impl<'a, O: UnifyRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for SpirvUnifyAliasedResource {
    const NAME: &'static str = "spirv-unify-aliased-resource";
    const ANCHOR: Option<&'static str> = Some("spirv.module");

    fn run(ssa: &mut SSA<'a, O>, module: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let an = AliasAnalysis::new(ssa, module);
        let mut todo = Vec::new();
        let mut globals = Vec::new();
        for o in ssa.preorder(module) {
            if !an.should_unify(ssa, Some(o)) {
                continue;
            }
            let src_of_ptr = |p: ValueId| ssa.defining_op(p).and_then(|d| ssa.get::<spirv::AddressOfOp<'a>>(d)).and_then(|a| symbol_text(&a.variable));
            if ssa.get::<spirv::GlobalVariableOp<'a>>(o).is_some() {
                globals.push(o);
            } else if let Some(a) = ssa.get::<spirv::AddressOfOp<'a>>(o) {
                todo.push(Todo::AddressOf(o, symbol_text(&a.variable).unwrap_or_default()));
            } else if ssa.get::<spirv::AccessChainOp<'a>>(o).is_some() {
                let Some(src) = src_of_ptr(ssa.operand(o, 0)) else { return Err(Error(format!("failed to legalize operation '{}'", ssa.name(o)))) };
                todo.push(Todo::AccessChain(o, src));
            } else {
                let Some(st) = pointee(ssa.value_type(ssa.operand(o, 0))) else { continue };
                todo.push(if ssa.get::<spirv::LoadOp<'a>>(o).is_some() { Todo::Load(o, st) } else { Todo::Store(o, st) });
            }
        }
        let mut rw = Rewriter::new(ssa);
        let u = &mut U { rw: &mut rw };
        for t in todo {
            let (op, ok) = match t {
                Todo::AddressOf(op, var) => {
                    u.rw.set_before(op);
                    let dst = an.canonical_of(&var).map(String::from).unwrap_or_default();
                    (op, u.addressof(module, op, &dst))
                }
                Todo::AccessChain(op, src) => {
                    u.rw.set_before(op);
                    (op, u.chain(&an, op, &src))
                }
                Todo::Load(op, st) => {
                    u.rw.set_before(op);
                    (op, u.load_as(op, st))
                }
                Todo::Store(op, st) => {
                    u.rw.set_before(op);
                    (op, u.store_as(op, st))
                }
            };
            if !ok {
                return Err(Error(format!("failed to legalize operation '{}'", u.rw.ssa().name(op))));
            }
        }
        for g in globals {
            u.rw.erase_op(g);
        }
        let singles: Vec<OpId> = AliasAnalysis::collect(ssa, module).into_values().filter_map(|vars| if let [v] = vars[..] { Some(v) } else { None }).collect();
        for v in singles {
            ssa.attrs_mut(v).retain(|a| &*a.name != "aliased");
            let _ = ssa.update_op(v, |op| mlirformat::Registry::set_prop(op, "aliased", None));
        }
        Ok(())
    }
}
