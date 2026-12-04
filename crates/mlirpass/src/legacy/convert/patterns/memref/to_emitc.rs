use alloc::vec;
use alloc::vec::Vec;
use mlirformat::memref;

use crate::patterns;
use mlirformat::{emitc, Attribute, Dim, ShapedKind, Type};
use mlirformat::emitc_types::EmitcType;

use crate::Emitc;
use crate::{Body, ConversionRewriter, OpId, ValueId};
use mlirformat::interfaces::types::{Visibility};
use mlirformat::Const;
use crate::prelude::*;
use mlirformat::builtin;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct MemrefToEmitc;

#[patterns(converter)]
impl MemrefToEmitc {
    fn legal<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Option<mlirformat::Shaped<'a>> {
        match cr.ty(v) {
            Type::Shaped(s) if Emitc::memref_legal(&s) => Some(*s),
            _ => None,
        }
    }

    fn static_shape(cr: &Cr<'_, '_, '_>, v: ValueId) -> bool {
        matches!(cr.ty(v), Type::Shaped(s) if s.shape.is_some() && !s.dims().unwrap_or_default().contains(&Dim::DYNAMIC))
    }

    fn alignment(cr: &Cr<'_, '_, '_>, op: OpId) -> Option<i64> {
        match cr.rw.body[op].get("alignment") {
            Some(Attribute::Int { lit, .. }) => lit.parse().ok(),
            _ => None,
        }
    }

    fn elem<'a>(cr: &Cr<'_, 'a, '_>, s: &mlirformat::Shaped<'a>) -> Option<Type<'a>> {
        cr.type_converter()?.convert(&s.elem)
    }

    fn pointee<'a>(t: &Type<'a>) -> Option<Type<'a>> {
        let Type::Extended(e) = t else { return None };
        (e.name == "emitc.ptr").then_some(())?;
        let inner = e.inner()?;
        mlirformat::Parser::read(inner, |p| p.ty()).ok().map(|t| t.owned())
    }

    fn pointer(cr: &Cr<'_, '_, '_>, v: ValueId) -> Option<ValueId> {
        let is_ptr = |v: ValueId| matches!(&cr.rw.body[v].ty, Type::Extended(e) if e.name == "emitc.ptr");
        if is_ptr(v) {
            return Some(v);
        }
        let c = cr.rw.body.def_of::<builtin::UnrealizedConversionCast>(v)?;
        match cr.rw.body[c].operands().as_slice() {
            [x] if is_ptr(*x) => Some(*x),
            _ => None,
        }
    }

    fn total_size<'a>(cr: &mut Cr<'_, 'a, '_>, elem: &Type<'a>, count: i64) -> ValueId {
        let size = cr.emit(emitc::CallOpaqueOp { callee: Attribute::str("sizeof"), args: Some(Attribute::Array(vec![Attribute::Type(elem.clone())])), result: vec![EmitcType::size_t()], ..Default::default() });
        let n = cr.emitc_constant(Emitc::int(count, Type::Index), Type::Index);
        cr.emitc(&[size, n], EmitcType::size_t(), crate::map_target!(emitc::MulOp))
    }

    fn first_element(cr: &mut Cr<'_, '_, '_>, array: ValueId) -> Option<ValueId> {
        let ty = cr.ty(array);
        let (rank, elem) = EmitcType::array_parts(&ty)?;
        let zero = cr.emitc_constant(Emitc::int(0, Type::Index), Type::Index);
        let mut ops = vec![array];
        ops.extend(core::iter::repeat_n(zero, rank));
        let sub = cr.emitc(&ops, EmitcType::lvalue(elem), crate::map_target!(emitc::SubscriptOp));
        Some(cr.emitc(&[sub], EmitcType::ptr(elem), crate::map_target!(emitc::AddressOfOp)))
    }

    fn linear_index(cr: &mut Cr<'_, '_, '_>, dims: &[i64], indices: &[ValueId]) -> ValueId {
        let Some((&first, rest)) = indices.split_first() else { return cr.emitc_constant(Emitc::int(0, Type::Index), Type::Index) };
        let ty = cr.ty(first);
        let mut linear = first;
        for (d, i) in dims.iter().skip(1).zip(rest) {
            let size = cr.emitc_constant(Emitc::int(*d, Type::Index), ty.clone());
            linear = cr.emitc(&[linear, size], ty.clone(), crate::map_target!(emitc::MulOp));
            linear = cr.emitc(&[linear, *i], ty.clone(), crate::map_target!(emitc::AddOp));
        }
        linear
    }

    fn element(cr: &mut Cr<'_, '_, '_>, memref: ValueId, converted: ValueId, indices: &[ValueId]) -> Option<ValueId> {
        let ptr = Self::pointer(cr, converted);
        if ptr.is_none() && let Some((_, elem)) = EmitcType::array_parts(&cr.ty(converted)) {
            let lv = EmitcType::lvalue(elem);
            let mut ops = vec![converted];
            ops.extend(indices);
            return Some(cr.emitc(&ops, lv, crate::map_target!(emitc::SubscriptOp)));
        }
        let ptr = ptr?;
        let elem = Self::pointee(&cr.ty(ptr))?;
        let dims = cr.ty(memref).dims().unwrap_or_default();
        let linear = Self::linear_index(cr, &dims, indices);
        Some(cr.emitc(&[ptr, linear], EmitcType::lvalue(&elem), crate::map_target!(emitc::SubscriptOp)))
    }

    #[convert(memref::AllocaOp)]
    fn alloca<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: memref::AllocaOp<'a>) -> bool {
        let r = cr.rw.body[op].results[0];
        if !Self::static_shape(cr, r) || Self::alignment(cr, op).unwrap_or(1) > 1 {
            return false;
        }
        let Some(ty) = cr.converted_result(op) else { return false };
        let init = Attribute::dialect("emitc.opaque", "<\"\">");
        if cr.ty(r).dims().is_some_and(|d| d.is_empty()) {
            let Some(elem) = Self::pointee(&ty) else { return false };
            let var = cr.emit(emitc::VariableOp { value: init, result: EmitcType::lvalue(&elem), ..Default::default() });
            cr.replace_by(op, emitc::AddressOfOp { reference: var, reference_ty: cr.ty(var), result: ty, ..Default::default() });
            return true;
        }
        cr.replace_by(op, emitc::VariableOp { value: init, result: ty, ..Default::default() });
        true
    }

    #[convert(memref::AllocOp)]
    fn alloc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: memref::AllocOp<'a>) -> bool {
        let Some(s) = Self::legal(cr, cr.rw.body[op].results[0]) else { return false };
        let Some(elem) = Self::elem(cr, &s) else { return false };
        let total = Self::total_size(cr, &elem, s.dims().unwrap_or_default().iter().product());
        let (callee, args) = match Self::alignment(cr, op) {
            Some(a) => {
                let align = cr.emitc_constant(Emitc::int(a, Type::Index), EmitcType::size_t());
                ("aligned_alloc", vec![align, total])
            }
            None => ("malloc", vec![total]),
        };
        let call = { let o_: &[ValueId] = &args; cr.emit(emitc::CallOpaqueOp { arg_operands: o_[0..].to_vec(), callee: Attribute::str(callee), arg_operands_ty: cr.rw.body.types(&o_[0..]), result: alloc::vec![EmitcType::void_ptr()], ..Default::default() }) };
        let cast = cr.emitc(&[call], EmitcType::ptr(&elem), crate::map_target!(emitc::CastOp));
        cr.replace_values(op, &[cast]);
        true
    }

    #[convert(memref::DeallocOp)]
    fn dealloc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: memref::DeallocOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ptr) = Self::pointer(cr, ops[0]) else { return false };
        let arg = cr.emitc(&[ptr], EmitcType::void_ptr(), crate::map_target!(emitc::CastOp));
        cr.replace_by(op, emitc::CallOpaqueOp { arg_operands: alloc::vec![arg], callee: Attribute::str("free"), arg_operands_ty: alloc::vec![cr.ty(arg)], ..Default::default() });
        true
    }

    #[convert(memref::CopyOp)]
    fn copy<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: memref::CopyOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let (src, dst) = (cr.rw.body[op].operands()[0], cr.rw.body[op].operands()[1]);
        let (Some(s), Some(_)) = (Self::legal(cr, src), Self::legal(cr, dst)) else { return false };
        let Some(elem) = Self::elem(cr, &s) else { return false };
        if s.dims().is_some_and(|d| d.is_empty()) {
            let (Some(sp), Some(dp)) = (Self::pointer(cr, ops[0]), Self::pointer(cr, ops[1])) else { return false };
            let zero = cr.emitc_constant(Emitc::int(0, Type::Index), Type::Index);
            let from = cr.emitc(&[sp, zero], EmitcType::lvalue(&elem), crate::map_target!(emitc::SubscriptOp));
            let value = cr.emitc(&[from], elem.clone(), crate::map_target!(emitc::LoadOp));
            let to = cr.emitc(&[dp, zero], EmitcType::lvalue(&elem), crate::map_target!(emitc::SubscriptOp));
            cr.replace_by(op, emitc::AssignOp { var: to, value, var_ty: cr.ty(to), value_ty: cr.ty(value), ..Default::default() });
            return true;
        }
        let Some(src_ptr) = Self::first_element(cr, ops[0]) else { return false };
        let Some(dst_ptr) = Self::first_element(cr, ops[1]) else { return false };
        let size = Self::total_size(cr, &elem, s.dims().unwrap_or_default().iter().product());
        cr.rw.emit_or_fold(emitc::CallOpaqueOp { arg_operands: alloc::vec![dst_ptr, src_ptr, size], callee: Attribute::str("memcpy"), arg_operands_ty: alloc::vec![cr.rw.body[dst_ptr].ty.clone(), cr.rw.body[src_ptr].ty.clone(), cr.rw.body[size].ty.clone()], ..Default::default() });
        cr.erase(op);
        true
    }

    #[convert(memref::GlobalOp)]
    fn global<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], g: memref::GlobalOp<'a>) -> bool {
        let Attribute::Type(ty) = g.type_.clone() else { return false };
        let Type::Shaped(s) = &ty else { return false };
        if s.shape.is_none() || s.dims().unwrap_or_default().contains(&Dim::DYNAMIC) || Self::alignment(cr, op).unwrap_or(1) > 1 {
            return false;
        }
        let Some(mut res) = cr.type_converter().and_then(|tc| tc.convert(&ty)) else { return false };
        let private = match cr.rw.body.visibility(op) {
            Visibility::Nested => return false,
            v => v == Visibility::Private,
        };
        let mut init = g.initial_value.clone();
        if s.shape.as_ref().is_some_and(Vec::is_empty) {
            let Some(p) = Self::pointee(&res) else { return false };
            res = p;
            if let Some(c) = init.as_ref().and_then(|a| Const::try_from(a).ok()) {
                init = c.splat_value().map(|v| Const::scalar(v, (*s.elem).clone()).into());
            }
        }
        let init = init.filter(|a| *a != Attribute::Unit);
        cr.replace_by(op, emitc::GlobalOp { sym_name: g.sym_name, type_: Attribute::Type(res), initial_value: init, extern_specifier: !private, static_specifier: private, const_specifier: g.constant, ..Default::default() });
        true
    }

    #[convert(memref::GetGlobalOp)]
    fn get_global<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], g: memref::GetGlobalOp<'a>) -> bool {
        let ty = cr.ty(cr.rw.body[op].results[0]);
        let Some(res) = cr.type_converter().and_then(|tc| tc.convert(&ty)) else { return false };
        if matches!(&ty, Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.as_ref().is_some_and(Vec::is_empty)) {
            let Some(elem) = Self::pointee(&res) else { return false };
            let lv = cr.emit(emitc::GetGlobalOp { name: g.name, result: EmitcType::lvalue(&elem), ..Default::default() });
            cr.replace_by(op, emitc::AddressOfOp { reference: lv, reference_ty: cr.ty(lv), result: res, ..Default::default() });
        } else {
            cr.replace_by(op, emitc::GetGlobalOp { name: g.name, result: res, ..Default::default() });
        }
        true
    }

    #[convert(memref::LoadOp)]
    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: memref::LoadOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = cr.converted_result(op) else { return false };
        let memref = cr.rw.body[op].operands()[0];
        let Some(sub) = Self::element(cr, memref, ops[0], &ops[1..]) else { return false };
        cr.replace_by(op, emitc::LoadOp { operand: sub, operand_ty: cr.ty(sub), result: ty, ..Default::default() });
        true
    }

    #[convert(memref::StoreOp)]
    fn store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: memref::StoreOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let memref = cr.rw.body[op].operands()[1];
        let Some(sub) = Self::element(cr, memref, ops[1], &ops[2..]) else { return false };
        cr.replace_by(op, emitc::AssignOp { var: sub, value: ops[0], var_ty: cr.ty(sub), value_ty: cr.ty(ops[0]), ..Default::default() });
        true
    }

    pub fn add_headers(body: &mut Body<'_>, module: OpId, cpp: bool) {
        let ops = body.ops_in(module);
        let mut have: Vec<alloc::string::String> = ops
            .iter()
            .filter(|o| body[**o].is::<emitc::IncludeOp>() && body[**o].get("is_standard_include").is_some())
            .filter_map(|o| body[*o].get_str("include").map(alloc::string::String::from))
            .collect();
        let block = body.top_block(module);
        let first = body.first_op(block);
        for o in ops {
            if !body[o].is::<emitc::CallOpaqueOp>() {
                continue;
            }
            let header = match body[o].get_str("callee").as_deref() {
                Some("aligned_alloc" | "free" | "malloc") => if cpp { "cstdlib" } else { "stdlib.h" },
                Some("memcpy") => if cpp { "cstring" } else { "string.h" },
                _ => continue,
            };
            if have.iter().any(|h| h == header) {
                continue;
            }
            let loc = body[module].loc();
            let inc = body.emit(emitc::IncludeOp { include: Attribute::str(header), is_standard_include: true, ..Default::default() });
            body[inc].set_loc(loc);
            match first {
                Some(f) => body.insert_before(inc, f),
                None => body.insert(inc, block, None),
            }
            have.push(header.into());
        }
    }
}
