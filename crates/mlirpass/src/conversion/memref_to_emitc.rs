//! `convert-memref-to-emitc` (upstream `MemRefToEmitC.cpp`): static memrefs as emitc arrays (rank
//! 0: a pointer to one element), alloca as a variable, alloc / dealloc as `malloc` (or
//! `aligned_alloc`) / `free`, copy as `memcpy`, globals as emitc's, loads and stores through
//! subscripts; the headers the calls need included (option `lower-to-cpp`: the C++ ones)

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{At, Attribute, Const, Contains, Dim, Error, IntoStatic, OpId, Shaped, ShapedKind, Type, ValueId, SSA};
use mlirformat::emitc::EmitcType;
use mlirformat::{builtin, emitc, memref, Read, Visibility};
use moremath::Executor;

use super::_emitc::{int, memref_legal, EmitcTypes};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, InDialect, Pattern, Rewriter, Selection, TypeConversion};
use crate::symbols::visibility;

/// The ops the patterns look at or make
pub(crate) trait MemrefEmitcRegistry<'a>:
    mlirformat::Registry<'a> + mlirformat::Embed<memref::MemrefDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<memref::CopyOp<'a>> + Contains<memref::GlobalOp<'a>> + Contains<memref::GetGlobalOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<emitc::CallOpaqueOp<'a>> + Contains<emitc::ConstantOp<'a>> + Contains<emitc::MulOp<'a>> + Contains<emitc::AddOp<'a>> + Contains<emitc::SubscriptOp<'a>> + Contains<emitc::AddressOfOp<'a>> + Contains<emitc::VariableOp<'a>> + Contains<emitc::CastOp<'a>> + Contains<emitc::LoadOp<'a>> + Contains<emitc::AssignOp<'a>> + Contains<emitc::GlobalOp<'a>> + Contains<emitc::GetGlobalOp<'a>> + Contains<emitc::IncludeOp<'a>>
{
}

impl<'a, O> MemrefEmitcRegistry<'a> for O where
    O: mlirformat::Registry<'a> + mlirformat::Embed<memref::MemrefDialect<'a>> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<memref::CopyOp<'a>> + Contains<memref::GlobalOp<'a>> + Contains<memref::GetGlobalOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<emitc::CallOpaqueOp<'a>> + Contains<emitc::ConstantOp<'a>> + Contains<emitc::MulOp<'a>> + Contains<emitc::AddOp<'a>> + Contains<emitc::SubscriptOp<'a>> + Contains<emitc::AddressOfOp<'a>> + Contains<emitc::VariableOp<'a>> + Contains<emitc::CastOp<'a>> + Contains<emitc::LoadOp<'a>> + Contains<emitc::AssignOp<'a>> + Contains<emitc::GlobalOp<'a>> + Contains<emitc::GetGlobalOp<'a>> + Contains<emitc::IncludeOp<'a>>
{
}


fn legal<'a>(t: &Type<'a>) -> Option<Shaped<'a>> {
    match t {
        Type::Shaped(s) if memref_legal(s) => Some((**s).clone()),
        _ => None,
    }
}

fn static_shape(t: &Type<'_>) -> bool {
    matches!(t, Type::Shaped(s) if s.shape.is_some() && !s.dims().unwrap_or_default().contains(&Dim::DYNAMIC))
}

fn alignment<'a, O: MemrefEmitcRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<i64> {
    match mlirformat::Registry::prop(ssa.op(op), "alignment") {
        Some(Attribute::Int { lit, .. }) => lit.parse().ok(),
        _ => None,
    }
}

fn is_ptr(t: &Type<'_>) -> bool {
    matches!(t, Type::Extended(e) if e.name == "emitc.ptr")
}

/// What an `!emitc.ptr` points to
fn pointee<'a>(t: &Type<'a>) -> Option<Type<'a>> {
    let Type::Extended(e) = t else { return None };
    if e.name != "emitc.ptr" {
        return None;
    }
    <Type<'_> as Read<'_>>::from_text(e.inner()?).ok().map(IntoStatic::into_static)
}

/// Whether the converted memref type `t` can be indexed (an array, or a pointer)
fn indexable(t: &Type<'_>) -> bool {
    EmitcType::array_parts(t).is_some() || pointee(t).is_some()
}

struct E<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: MemrefEmitcRegistry<'a>> E<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn constant(&mut self, value: Attribute<'a>, result: Type<'a>) -> ValueId {
        self.rw.put(emitc::ConstantOp { value }, emitc::ConstantOp::state(emitc::ConstantOpParts { result }, Vec::new(), None))
    }

    fn mul(&mut self, a: ValueId, b: ValueId, result: Type<'a>) -> ValueId {
        let (t0, t1) = (self.ty(a), self.ty(b));
        self.rw.put(emitc::MulOp::default(), emitc::MulOp::state(emitc::MulOpParts { operand0: a, operand1: b, operand0_ty: t0, operand1_ty: t1, result }, Vec::new(), None))
    }

    fn add(&mut self, a: ValueId, b: ValueId, result: Type<'a>) -> ValueId {
        let (t0, t1) = (self.ty(a), self.ty(b));
        self.rw.put(emitc::AddOp::default(), emitc::AddOp::state(emitc::AddOpParts { lhs: a, rhs: b, lhs_ty: t0, rhs_ty: t1, result }, Vec::new(), None))
    }

    fn subscript(&mut self, value: ValueId, indices: Vec<ValueId>, result: Type<'a>) -> ValueId {
        let value_ty = self.ty(value);
        let indices_ty = indices.iter().map(|v| self.ty(*v)).collect();
        self.rw.put(emitc::SubscriptOp::default(), emitc::SubscriptOp::state(emitc::SubscriptOpParts { value, indices, value_ty, indices_ty, result }, Vec::new(), None))
    }

    fn address_of(&mut self, reference: ValueId, result: Type<'a>) -> ValueId {
        let reference_ty = self.ty(reference);
        self.rw.put(emitc::AddressOfOp::default(), emitc::AddressOfOp::state(emitc::AddressOfOpParts { reference, reference_ty, result }, Vec::new(), None))
    }

    fn cast(&mut self, source: ValueId, dest: Type<'a>) -> ValueId {
        let source_ty = self.ty(source);
        self.rw.put(emitc::CastOp::default(), emitc::CastOp::state(emitc::CastOpParts { source, source_ty, dest }, Vec::new(), None))
    }

    fn load(&mut self, operand: ValueId, result: Type<'a>) -> ValueId {
        let operand_ty = self.ty(operand);
        self.rw.put(emitc::LoadOp::default(), emitc::LoadOp::state(emitc::LoadOpParts { operand, operand_ty, result }, Vec::new(), None))
    }

    fn call(&mut self, callee: &str, args: Option<Attribute<'a>>, arg_operands: Vec<ValueId>, result: Vec<Type<'a>>) -> OpId {
        let arg_operands_ty = arg_operands.iter().map(|v| self.ty(*v)).collect();
        let c = emitc::CallOpaqueOp { callee: Attribute::str(callee), args, ..Default::default() };
        self.rw.create(c, emitc::CallOpaqueOp::state(emitc::CallOpaqueOpParts { arg_operands, arg_operands_ty, result }, Vec::new(), None))
    }

    fn total_size(&mut self, elem: &Type<'a>, count: i64) -> ValueId {
        let size = self.call("sizeof", Some(Attribute::Array(vec![Attribute::Type(elem.clone())])), Vec::new(), vec![EmitcType::size_t()]);
        let size = self.rw.ssa().result(size, 0);
        let n = self.constant(int(count, Type::Index), Type::Index);
        self.mul(size, n, EmitcType::size_t())
    }

    fn first_element(&mut self, array: ValueId) -> Option<ValueId> {
        let ty = self.ty(array);
        let (rank, elem) = EmitcType::array_parts(&ty)?;
        let elem = String::from(elem);
        let zero = self.constant(int(0, Type::Index), Type::Index);
        let sub = self.subscript(array, vec![zero; rank], EmitcType::lvalue(&elem));
        Some(self.address_of(sub, EmitcType::ptr(&elem)))
    }

    fn linear_index(&mut self, dims: &[i64], indices: &[ValueId]) -> ValueId {
        let Some((&first, rest)) = indices.split_first() else { return self.constant(int(0, Type::Index), Type::Index) };
        let ty = self.ty(first);
        let mut linear = first;
        for (d, i) in dims.iter().skip(1).zip(rest) {
            let size = self.constant(int(*d, Type::Index), ty.clone());
            linear = self.mul(linear, size, ty.clone());
            linear = self.add(linear, *i, ty.clone());
        }
        linear
    }

    /// The element of memref `memref` (converted: `converted`) at `indices`, an lvalue
    fn element(&mut self, memref_ty: &Type<'a>, converted: ValueId, indices: &[ValueId]) -> Option<ValueId> {
        let ct = self.ty(converted);
        if !is_ptr(&ct)
            && let Some((_, elem)) = EmitcType::array_parts(&ct)
        {
            let lv = EmitcType::lvalue(elem);
            return Some(self.subscript(converted, indices.to_vec(), lv));
        }
        let elem = pointee(&ct)?;
        let dims = memref_ty.dims().unwrap_or_default();
        let linear = self.linear_index(&dims, indices);
        Some(self.subscript(converted, vec![linear], EmitcType::lvalue(&elem)))
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Alloca,
    Alloc,
    Dealloc,
    Copy,
    Global,
    GetGlobal,
    Load,
    Store,
}

fn operands_convert<'a, O: MemrefEmitcRegistry<'a>, T: TypeConversion>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    ssa.operands(op).iter().all(|v| T::convert_one(ssa.value_type(*v)).is_some())
}

fn lower<'a, O: MemrefEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, kind: Kind) -> bool {
    rw.set_before(op);
    let ssa = rw.ssa();
    if !operands_convert::<O, T>(ssa, op) {
        return false;
    }
    let result_ty = ssa.results(op).first().map(|r| ssa.value_type(*r).clone());
    let converted = result_ty.as_ref().and_then(|t| T::convert_one(t));
    let init = Attribute::dialect("emitc.opaque", "<\"\">");
    match kind {
        Kind::Alloca => {
            let (Some(rt), Some(ty)) = (result_ty, converted) else { return false };
            if !static_shape(&rt) || alignment(rw.ssa(), op).unwrap_or(1) > 1 {
                return false;
            }
            let rank0 = rt.dims().is_some_and(|d| d.is_empty());
            let elem = if rank0 { pointee(&ty) } else { None };
            if rank0 && elem.is_none() {
                return false;
            }
            let e = &mut E { rw };
            let v = match elem {
                Some(elem) => {
                    let var = e.rw.put(emitc::VariableOp { value: init }, emitc::VariableOp::state(emitc::VariableOpParts { result: EmitcType::lvalue(&elem) }, Vec::new(), None));
                    e.address_of(var, ty)
                }
                None => e.rw.put(emitc::VariableOp { value: init }, emitc::VariableOp::state(emitc::VariableOpParts { result: ty }, Vec::new(), None)),
            };
            e.rw.replace_converted(op, &[v]);
        }
        Kind::Alloc => {
            let Some(s) = result_ty.as_ref().and_then(legal) else { return false };
            let Some(elem) = T::convert_one(&s.elem) else { return false };
            let align = alignment(rw.ssa(), op);
            let e = &mut E { rw };
            let total = e.total_size(&elem, s.dims().unwrap_or_default().iter().product());
            let (callee, args) = match align {
                Some(a) => {
                    let al = e.constant(int(a, Type::Index), EmitcType::size_t());
                    ("aligned_alloc", vec![al, total])
                }
                None => ("malloc", vec![total]),
            };
            let call = e.call(callee, None, args, vec![EmitcType::void_ptr()]);
            let p = e.rw.ssa().result(call, 0);
            let cast = e.cast(p, EmitcType::ptr(&elem));
            e.rw.replace_converted(op, &[cast]);
        }
        Kind::Dealloc => {
            // the pointer the alloc lowering made (the adaptor's value: what the cast back to the
            // memref is of)
            let ssa = rw.ssa();
            let v = ssa.operand(op, 0);
            let ptr = ssa.defining_op(v).filter(|d| ssa.is::<builtin::UnrealizedConversionCast<'a>>(*d)).and_then(|d| ssa.operands(d).first().copied()).filter(|p| is_ptr(ssa.value_type(*p)));
            let Some(ptr) = ptr.or_else(|| Some(v).filter(|v| is_ptr(ssa.value_type(*v)))) else { return false };
            let e = &mut E { rw };
            let arg = e.cast(ptr, EmitcType::void_ptr());
            e.call("free", None, vec![arg], Vec::new());
            e.rw.erase_op(op);
        }
        Kind::Copy => {
            let ssa = rw.ssa();
            let (src, dst) = (ssa.value_type(ssa.operand(op, 0)).clone(), ssa.value_type(ssa.operand(op, 1)).clone());
            let (Some(s), Some(_)) = (legal(&src), legal(&dst)) else { return false };
            let Some(elem) = T::convert_one(&s.elem) else { return false };
            let rank0 = s.dims().is_some_and(|d| d.is_empty());
            let (cs, cd) = (T::convert_one(&src), T::convert_one(&dst));
            let ok = if rank0 { cs.as_ref().is_some_and(is_ptr) && cd.as_ref().is_some_and(is_ptr) } else { cs.as_ref().is_some_and(|t| EmitcType::array_parts(t).is_some()) && cd.as_ref().is_some_and(|t| EmitcType::array_parts(t).is_some()) };
            if !ok {
                return false;
            }
            let Some(ops) = rw.converted_operands::<T>(op) else { return false };
            let e = &mut E { rw };
            if rank0 {
                let zero = e.constant(int(0, Type::Index), Type::Index);
                let from = e.subscript(ops[0], vec![zero], EmitcType::lvalue(&elem));
                let value = e.load(from, elem.clone());
                let to = e.subscript(ops[1], vec![zero], EmitcType::lvalue(&elem));
                let (var_ty, value_ty) = (e.ty(to), e.ty(value));
                e.rw.replace_with(op, emitc::AssignOp::default(), emitc::AssignOp::state(emitc::AssignOpParts { var: to, value, var_ty, value_ty }, Vec::new(), None));
                return true;
            }
            let (Some(sp), Some(dp)) = (e.first_element(ops[0]), e.first_element(ops[1])) else { return false };
            let size = e.total_size(&elem, s.dims().unwrap_or_default().iter().product());
            e.call("memcpy", None, vec![dp, sp, size], Vec::new());
            e.rw.erase_op(op);
        }
        Kind::Global => {
            let ssa = rw.ssa();
            let Some(g) = ssa.get::<memref::GlobalOp<'a>>(op).cloned() else { return false };
            let Attribute::Type(ty) = &g.type_ else { return false };
            let Type::Shaped(s) = ty else { return false };
            if s.shape.is_none() || s.dims().unwrap_or_default().contains(&Dim::DYNAMIC) || alignment(ssa, op).unwrap_or(1) > 1 {
                return false;
            }
            let Some(mut res) = T::convert_one(ty) else { return false };
            let private = match visibility(ssa, op) {
                Visibility::Nested => return false,
                v => v == Visibility::Private,
            };
            let mut init = g.initial_value.clone();
            if s.shape.as_ref().is_some_and(Vec::is_empty) {
                let Some(p) = pointee(&res) else { return false };
                res = p;
                if let Some(c) = init.as_ref().and_then(|a| Const::try_from(a).ok()) {
                    init = c.splat_value().map(|v| Const::scalar(v, (*s.elem).clone()).into());
                }
            }
            let init = init.filter(|a| *a != Attribute::Unit);
            let new = emitc::GlobalOp { sym_name: g.sym_name, type_: Attribute::Type(res), initial_value: init, extern_specifier: !private, static_specifier: private, const_specifier: g.constant };
            rw.replace_with(op, new, emitc::GlobalOp::state(emitc::GlobalOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
        }
        Kind::GetGlobal => {
            let (Some(ty), Some(res)) = (result_ty, converted) else { return false };
            let Some(name) = rw.ssa().get::<memref::GetGlobalOp<'a>>(op).map(|g| g.name.clone()) else { return false };
            let rank0 = matches!(&ty, Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.as_ref().is_some_and(Vec::is_empty));
            let e = &mut E { rw };
            let v = if rank0 {
                let Some(elem) = pointee(&res) else { return false };
                let lv = e.rw.put(emitc::GetGlobalOp { name }, emitc::GetGlobalOp::state(emitc::GetGlobalOpParts { result: EmitcType::lvalue(&elem) }, Vec::new(), None));
                e.address_of(lv, res)
            } else {
                e.rw.put(emitc::GetGlobalOp { name }, emitc::GetGlobalOp::state(emitc::GetGlobalOpParts { result: res }, Vec::new(), None))
            };
            e.rw.replace_converted(op, &[v]);
        }
        Kind::Load | Kind::Store => {
            let at = if let Kind::Load = kind { 0 } else { 1 };
            let ssa = rw.ssa();
            let memref_ty = ssa.value_type(ssa.operand(op, at)).clone();
            if !T::convert_one(&memref_ty).as_ref().is_some_and(indexable) {
                return false;
            }
            if let Kind::Load = kind
                && converted.is_none()
            {
                return false;
            }
            let Some(ops) = rw.converted_operands::<T>(op) else { return false };
            let e = &mut E { rw };
            let Some(sub) = e.element(&memref_ty, ops[at], &ops[at + 1..]) else { return false };
            if let Kind::Load = kind {
                let v = e.load(sub, converted.unwrap_or(Type::Index));
                e.rw.replace_converted(op, &[v]);
            } else {
                let (var_ty, value_ty) = (e.ty(sub), e.ty(ops[0]));
                e.rw.replace_with(op, emitc::AssignOp::default(), emitc::AssignOp::state(emitc::AssignOpParts { var: sub, value: ops[0], var_ty, value_ty }, Vec::new(), None));
            }
        }
    }
    true
}

/// `#include`s of the headers the calls made need, at the start of `module`
fn add_headers<'a, O: MemrefEmitcRegistry<'a>>(ssa: &mut SSA<'a, O>, module: OpId, cpp: bool) {
    let ops: Vec<OpId> = ssa.preorder(module).collect();
    let mut have: Vec<String> = ops.iter().filter_map(|o| ssa.get::<emitc::IncludeOp<'a>>(*o)).filter(|i| i.is_standard_include).filter_map(|i| mlirformat::str_of(&i.include).map(String::from)).collect();
    let Some(&block) = ssa.regions(module).first().and_then(|r| ssa.blocks(*r).first()) else { return };
    let first = ssa.first_op(block);
    for o in ops {
        let Some(c) = ssa.get::<emitc::CallOpaqueOp<'a>>(o) else { continue };
        let header = match mlirformat::str_of(&c.callee) {
            Some("aligned_alloc" | "free" | "malloc") => {
                if cpp {
                    "cstdlib"
                } else {
                    "stdlib.h"
                }
            }
            Some("memcpy") => {
                if cpp {
                    "cstring"
                } else {
                    "string.h"
                }
            }
            _ => continue,
        };
        if have.iter().any(|h| h == header) {
            continue;
        }
        let loc = ssa.loc(module).cloned();
        let inc = ssa.create(emitc::IncludeOp { include: Attribute::str(header), is_standard_include: true }, emitc::IncludeOp::state(emitc::IncludeOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), loc));
        ssa.insert(inc, first.map_or(At::End(block), At::Before));
        have.push(header.into());
    }
}

/// A lowering, as a type
pub(crate) trait Lowering {
    const KIND: Kind;
    const NAME: &'static str;
    fn is_for<'a, O: MemrefEmitcRegistry<'a>>(op: &O) -> bool;
}

macro_rules! lowering {
    ($($name:ident, $op:ident, $kind:ident;)*) => {$(
        #[doc = concat!("`", stringify!($name), "`")]
        pub struct $name;

        impl Lowering for $name {
            const KIND: Kind = Kind::$kind;
            const NAME: &'static str = stringify!($name);
            fn is_for<'a, O: MemrefEmitcRegistry<'a>>(op: &O) -> bool {
                Contains::<memref::$op<'a>>::as_op(op).is_some()
            }
        }
    )*};
}

lowering! {
    ConvertAlloca, AllocaOp, Alloca;
    ConvertAlloc, AllocOp, Alloc;
    ConvertDealloc, DeallocOp, Dealloc;
    ConvertCopy, CopyOp, Copy;
    ConvertGlobal, GlobalOp, Global;
    ConvertGetGlobal, GetGlobalOp, GetGlobal;
    ConvertLoad, LoadOp, Load;
    ConvertStore, StoreOp, Store;
}

/// The pattern of lowering `L`
pub struct ToEmitc<L, T = EmitcTypes<false, true>>(core::marker::PhantomData<(L, T)>);

impl<'a, O: MemrefEmitcRegistry<'a>, L: Lowering, T: TypeConversion> Pattern<'a, O> for ToEmitc<L, T> {
    const NAME: &'static str = L::NAME;

    fn matches(op: &O) -> bool {
        L::is_for(op)
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        lower::<O, T>(rw, op, L::KIND)
    }
}

/// The patterns, on type conversion `T`
pub(super) type PatternsOf<T> = (ToEmitc<ConvertAlloca, T>, (ToEmitc<ConvertAlloc, T>, (ToEmitc<ConvertDealloc, T>, (ToEmitc<ConvertCopy, T>, (ToEmitc<ConvertGlobal, T>, (ToEmitc<ConvertGetGlobal, T>, (ToEmitc<ConvertLoad, T>, (ToEmitc<ConvertStore, T>, ()))))))));

type Patterns = PatternsOf<EmitcTypes<false, true>>;

/// `convert-memref-to-emitc`, on a `builtin.module`: memref illegal; option `lower-to-cpp`
pub struct ConvertMemrefToEmitc;

impl<'a, O: MemrefEmitcRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertMemrefToEmitc {
    const NAME: &'static str = "convert-memref-to-emitc";
    const ANCHOR: Option<&'static str> = Some("builtin.module");
    const OPTIONS: &'static [&'static str] = &["lower-to-cpp"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let cpp = options.flag("lower-to-cpp", false)?;
        let patterns: Selection<'a, O, Patterns> = Selection::all();
        apply_type_conversion::<O, _, (), (InDialect<memref::MemrefDialect<'a>>, ())>(ssa, op, &patterns)?;
        add_headers(ssa, op, cpp);
        Ok(())
    }
}
