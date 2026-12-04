//! `raise-wasm-mlir`: WasmSSA as `func`, `arith`, `math` and `memref`
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{Attribute, Const, Dim, FunctionType, Scalar, Shaped, ShapedKind, Str, Type, arith, func, math, memref, wasmssa};

use crate::patterns;
use crate::{ConversionRewriter, OpId, SignatureConversion, ValueId};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

/// The patterns of `raise-wasm-mlir`
pub struct RaiseWasm;

#[patterns(converter)]
impl RaiseWasm {
    fn fastmath<'a>() -> Attribute<'a> {
        Attribute::dialect_with("arith.fastmath", "none")
    }

    fn overflow<'a>() -> Attribute<'a> {
        Attribute::dialect_with("arith.overflow", "none")
    }

    /// `memref<shape x elem>`
    pub fn memref<'a>(shape: &[i64], elem: Type<'a>) -> Type<'a> {
        Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(shape.iter().map(|d| Dim::Static(*d)).collect()), elem: elem.into(), extras: Vec::new() }))
    }

    /// The element type of a `!wasmssa<local ref to t>`
    pub fn local_elem<'a>(t: &Type<'a>) -> Option<Type<'static>> {
        t.extended().filter(|e| e.name == "wasmssa")?.shaped_elem()
    }

    fn sym<'a>(name: &str) -> Attribute<'a> {
        Attribute::SymbolRef(vec![Str::Owned(name.into())])
    }

    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, memref: ValueId, indices: Vec<ValueId>, result: Type<'a>) -> memref::LoadOp<'a> {
        memref::LoadOp { memref, indices, nontemporal: Some(Attribute::Bool(false)), invariant: Some(Attribute::Bool(false)), memref_ty: cr.ty(memref), indices_ty: Type::Index, result, ..Default::default() }
    }

    fn store<'a>(cr: &Cr<'_, 'a, '_>, value: ValueId, memref: ValueId, indices: Vec<ValueId>, nontemporal: Option<Attribute<'a>>) -> memref::StoreOp<'a> {
        memref::StoreOp { value, memref, indices, nontemporal, value_ty: cr.ty(value), memref_ty: cr.ty(memref), indices_ty: Type::Index, ..Default::default() }
    }

    #[convert(wasmssa::ConstOp)]
    fn raise_wasm_const<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], w: wasmssa::ConstOp<'a>) -> bool {
        cr.replace_by(op, arith::Constant { value: w.value.clone(), result: w.result.clone(), ..Default::default() });
        true
    }

    #[convert(wasmssa::FuncCallOp)]
    fn raise_wasm_call<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::FuncCallOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let arg_types = cr.rw.body.types(&o);
        cr.replace_by(op, func::Call { callee: w.callee.clone(), operands: o, arg_types, results: w.results.clone(), ..Default::default() });
        true
    }

    #[convert(wasmssa::ReturnOp)]
    fn raise_wasm_return<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: wasmssa::ReturnOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let types = cr.rw.body.types(&o);
        cr.replace_by(op, func::Return { operands: o, types, ..Default::default() });
        true
    }

    #[convert(wasmssa::FuncImportOp)]
    fn raise_wasm_func_import<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], w: wasmssa::FuncImportOp<'a>) -> bool {
        let (Ok(name), Attribute::Type(ty)) = (w.sym_name.text(), &w.type_) else { return false };
        cr.rw.set_before(op);
        let body = cr.rw.new_region();
        let f = func::FuncOp { sym_name: name, function_type: ty.clone(), sym_visibility: Some("private".into()), body, ..Default::default() };
        cr.rw.emit_with(alloc::boxed::Box::new(f), |b, f| {
            b.add_region(f);
        });
        cr.erase(op);
        true
    }

    #[convert(wasmssa::FuncOp)]
    fn raise_wasm_func<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], w: wasmssa::FuncOp<'a>) -> bool {
        let (Ok(name), Attribute::Type(ty)) = (w.sym_name.text(), &w.function_type) else { return false };
        let Some(&entry) = cr.rw.body[w.body].blocks.first() else { return false };
        let args = cr.rw.body[entry].args.clone();
        let mut sig = SignatureConversion::new(args.len());
        for (i, a) in args.iter().enumerate() {
            let Some(elem) = Self::local_elem(&cr.ty(*a)) else { return false };
            sig.add_inputs(i, vec![elem]);
        }
        cr.rw.set_before(op);
        let body = cr.rw.new_region();
        let f = func::FuncOp { sym_name: name, function_type: ty.clone(), body, ..Default::default() };
        let new = cr.rw.emit_with(alloc::boxed::Box::new(f), |b, f| {
            b.add_region(f);
        });
        let into = cr.rw.body[new].regions()[0];
        cr.inline_region(w.body, into, None);
        let Some(&entry) = cr.rw.body[into].blocks.first() else { return false };
        let current = cr.current;
        cr.apply_signature_conversion(entry, &sig, current);
        cr.erase(op);
        true
    }

    #[convert(wasmssa::GlobalImportOp)]
    fn raise_wasm_global_import<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], w: wasmssa::GlobalImportOp<'a>) -> bool {
        let Attribute::Type(ty) = &w.type_ else { return false };
        let g = memref::GlobalOp { sym_name: w.sym_name.clone(), sym_visibility: Some(Attribute::str("nested")), type_: Attribute::Type(Self::memref(&[1], ty.clone())), constant: !w.is_mutable, ..Default::default() };
        cr.replace_by(op, g);
        true
    }

    #[convert(wasmssa::GlobalOp)]
    fn raise_wasm_global<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], w: wasmssa::GlobalOp<'a>) -> bool {
        let (Ok(name), Attribute::Type(ty)) = (w.sym_name.text(), &w.type_) else { return false };
        let Some(&block) = cr.rw.body[w.initializer].blocks.first() else { return false };
        let Some(ret) = cr.terminator(block) else { return false };
        let [init] = cr.rw.body[ret].operands()[..] else { return false };
        let Some(def) = cr.rw.body.def_op(init) else { return false };
        let ty = ty.clone();
        let memref_ty = Self::memref(&[1], ty.clone());
        let mut g = memref::GlobalOp { sym_name: w.sym_name.clone(), sym_visibility: Some(Attribute::str("private")), type_: Attribute::Type(memref_ty.clone()), constant: !w.is_mutable, ..Default::default() };
        if let Some(c) = cr.rw.body[def].typed::<wasmssa::ConstOp<'a>>() {
            let Ok(v) = Const::try_from(&c.value) else { return false };
            g.initial_value = Some(Const { ty: Type::tensor(&[1], ty), values: v.values, elements: true }.into());
            cr.replace_by(op, g);
            return true;
        }
        let Some(get) = cr.rw.body[def].typed::<wasmssa::GlobalGetOp<'a>>().cloned() else { return false };
        g.initial_value = Some(Attribute::Unit);
        cr.replace_by(op, g);
        cr.rw.set_before(op);
        let body = cr.rw.new_region();
        let f = func::FuncOp { sym_name: format!("{name}::initializer"), function_type: Type::Function(alloc::boxed::Box::new(FunctionType { inputs: Vec::new(), results: Vec::new() })), body, ..Default::default() };
        let f = cr.rw.emit_with(alloc::boxed::Box::new(f), |b, f| {
            b[f].set("initializer", Attribute::Unit);
            let r = b.add_region(f);
            b.add_block(r, &[]);
        });
        let entry = cr.rw.body[cr.rw.body[f].regions()[0]].blocks[0];
        cr.rw.set_end(entry);
        let src = cr.emit(memref::GetGlobalOp { name: get.global.clone(), result: Self::memref(&[1], get.global_val.clone()), ..Default::default() });
        let dst = cr.emit(memref::GetGlobalOp { name: Self::sym(&name), result: memref_ty, ..Default::default() });
        let idx = cr.emit(arith::Constant { value: Attribute::index(0), result: Type::Index, ..Default::default() });
        let load = Self::load(cr, src, vec![idx], get.global_val.clone());
        let v = cr.emit(load);
        let store = Self::store(cr, v, dst, vec![idx], Some(Attribute::Bool(false)));
        cr.rw.emit(store);
        cr.rw.emit(func::Return { ..Default::default() });
        true
    }

    #[convert(wasmssa::LocalOp)]
    fn raise_wasm_local<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], w: wasmssa::LocalOp<'a>) -> bool {
        let Some(elem) = Self::local_elem(&w.result) else { return false };
        let Some(zero) = Scalar::zero(&elem) else { return false };
        cr.rw.set_before(op);
        let alloca = cr.emit(memref::AllocaOp { memref: Self::memref(&[], elem.clone()), ..Default::default() });
        let init = cr.emit(arith::Constant { value: Const::scalar(zero, elem.clone()).into(), result: elem, ..Default::default() });
        let store = Self::store(cr, init, alloca, Vec::new(), None);
        cr.rw.emit(store);
        cr.replace_values(op, &[alloca]);
        true
    }

    #[convert(wasmssa::LocalGetOp)]
    fn raise_wasm_local_get<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::LocalGetOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let load = Self::load(cr, o[0], Vec::new(), w.result.clone());
        cr.replace_by(op, load);
        true
    }

    #[convert(wasmssa::LocalSetOp)]
    fn raise_wasm_local_set<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: wasmssa::LocalSetOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let store = Self::store(cr, o[1], o[0], Vec::new(), Some(Attribute::Bool(false)));
        cr.replace_by(op, store);
        true
    }

    #[convert(wasmssa::LocalTeeOp)]
    fn raise_wasm_local_tee<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: wasmssa::LocalTeeOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        cr.rw.set_before(op);
        let store = Self::store(cr, o[1], o[0], Vec::new(), None);
        cr.rw.emit(store);
        cr.replace_values(op, &[o[1]]);
        true
    }

    #[convert(wasmssa::AndOp)]
    fn raise_wasm_and<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::AndOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::AndI { lhs: o[0], rhs: o[1], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::OrOp)]
    fn raise_wasm_or<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::OrOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::OrI { lhs: o[0], rhs: o[1], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::XOrOp)]
    fn raise_wasm_xor<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::XOrOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::XOrI { lhs: o[0], rhs: o[1], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::RemSIOp)]
    fn raise_wasm_rem_si<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::RemSIOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::RemSI { lhs: o[0], rhs: o[1], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::RemUIOp)]
    fn raise_wasm_rem_ui<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::RemUIOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::RemUI { lhs: o[0], rhs: o[1], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::DivSIOp)]
    fn raise_wasm_div_si<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::DivSIOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::DivSI { lhs: o[0], rhs: o[1], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::DivUIOp)]
    fn raise_wasm_div_ui<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::DivUIOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::DivUI { lhs: o[0], rhs: o[1], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::ShRSOp)]
    fn raise_wasm_sh_rs<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::ShRSOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::ShRSI { lhs: o[0], rhs: o[1], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::ShRUOp)]
    fn raise_wasm_sh_ru<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::ShRUOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::ShRUI { lhs: o[0], rhs: o[1], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::ShLOp)]
    fn raise_wasm_sh_l<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::ShLOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::ShLI { lhs: o[0], rhs: o[1], overflow_flags: Some(Self::overflow()), result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::DivOp)]
    fn raise_wasm_div<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::DivOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::DivF { lhs: o[0], rhs: o[1], fastmath: Some(Self::fastmath()), result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::MaxOp)]
    fn raise_wasm_max<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::MaxOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::MaximumF { lhs: o[0], rhs: o[1], fastmath: Some(Self::fastmath()), result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::MinOp)]
    fn raise_wasm_min<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::MinOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::MinimumF { lhs: o[0], rhs: o[1], fastmath: Some(Self::fastmath()), result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::NegOp)]
    fn raise_wasm_neg<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::NegOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::NegF { operand: o[0], fastmath: Some(Self::fastmath()), result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::ConvertSOp)]
    fn raise_wasm_convert_s<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::ConvertSOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::SIToFP { input: o[0], in_ty: cr.ty(o[0]), out: result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::ConvertUOp)]
    fn raise_wasm_convert_u<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::ConvertUOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::UIToFP { input: o[0], in_ty: cr.ty(o[0]), out: result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::ExtendSI32Op)]
    fn raise_wasm_extend_si32<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::ExtendSI32Op<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::ExtSI { input: o[0], in_ty: cr.ty(o[0]), out: result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::ExtendUI32Op)]
    fn raise_wasm_extend_ui32<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::ExtendUI32Op<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::ExtUI { input: o[0], in_ty: cr.ty(o[0]), out: result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::ReinterpretOp)]
    fn raise_wasm_reinterpret<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::ReinterpretOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::Bitcast { input: o[0], in_ty: cr.ty(o[0]), out: result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::PromoteOp)]
    fn raise_wasm_promote<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::PromoteOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::ExtF { input: o[0], in_ty: cr.ty(o[0]), out: result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::DemoteOp)]
    fn raise_wasm_demote<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::DemoteOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::TruncF { input: o[0], in_ty: cr.ty(o[0]), out: result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::WrapOp)]
    fn raise_wasm_wrap<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::WrapOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = arith::TruncI { input: o[0], overflow_flags: Some(Self::overflow()), in_ty: cr.ty(o[0]), out: result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::CopySignOp)]
    fn raise_wasm_copy_sign<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::CopySignOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = math::CopySignOp { lhs: o[0], rhs: o[1], fastmath: Some(Self::fastmath()), result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::AbsOp)]
    fn raise_wasm_abs<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::AbsOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = math::AbsF { operand: o[0], fastmath: Some(Self::fastmath()), result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::CeilOp)]
    fn raise_wasm_ceil<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::CeilOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = math::CeilOp { operand: o[0], fastmath: Some(Self::fastmath()), result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::FloorOp)]
    fn raise_wasm_floor<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::FloorOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = math::FloorOp { operand: o[0], fastmath: Some(Self::fastmath()), result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::TruncOp)]
    fn raise_wasm_trunc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::TruncOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = math::TruncOp { operand: o[0], fastmath: Some(Self::fastmath()), result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::SqrtOp)]
    fn raise_wasm_sqrt<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::SqrtOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = math::SqrtOp { operand: o[0], fastmath: Some(Self::fastmath()), result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::ClzOp)]
    fn raise_wasm_clz<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::ClzOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = math::CountLeadingZerosOp { operand: o[0], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::CtzOp)]
    fn raise_wasm_ctz<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::CtzOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = math::CountTrailingZerosOp { operand: o[0], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::PopCntOp)]
    fn raise_wasm_pop_cnt<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::PopCntOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        let new = math::CtPopOp { operand: o[0], result, ..Default::default() };
        cr.replace_by(op, new);
        true
    }

    #[convert(wasmssa::AddOp)]
    fn raise_wasm_add<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::AddOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        match cr.ty(w.rhs) {
            Type::Integer { .. } => cr.replace_by(op, arith::AddI { lhs: o[0], rhs: o[1], overflow_flags: Some(Self::overflow()), result, ..Default::default() }),
            Type::Float(_) => cr.replace_by(op, arith::AddF { lhs: o[0], rhs: o[1], fastmath: Some(Self::fastmath()), result, ..Default::default() }),
            _ => return false,
        };
        true
    }

    #[convert(wasmssa::MulOp)]
    fn raise_wasm_mul<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::MulOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        match cr.ty(w.rhs) {
            Type::Integer { .. } => cr.replace_by(op, arith::MulI { lhs: o[0], rhs: o[1], overflow_flags: Some(Self::overflow()), result, ..Default::default() }),
            Type::Float(_) => cr.replace_by(op, arith::MulF { lhs: o[0], rhs: o[1], fastmath: Some(Self::fastmath()), result, ..Default::default() }),
            _ => return false,
        };
        true
    }

    #[convert(wasmssa::SubOp)]
    fn raise_wasm_sub<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], w: wasmssa::SubOp<'a>) -> bool {
        let Some(o) = Cr::one_to_one(operands) else { return false };
        let result = w.result.clone();
        match cr.ty(w.rhs) {
            Type::Integer { .. } => cr.replace_by(op, arith::SubI { lhs: o[0], rhs: o[1], overflow_flags: Some(Self::overflow()), result, ..Default::default() }),
            Type::Float(_) => cr.replace_by(op, arith::SubF { lhs: o[0], rhs: o[1], fastmath: Some(Self::fastmath()), result, ..Default::default() }),
            _ => return false,
        };
        true
    }
}
