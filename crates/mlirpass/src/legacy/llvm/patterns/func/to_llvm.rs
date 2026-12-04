use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::func;

use crate::patterns;
use mlirformat::{Attribute, NamedAttr, Shaped, ShapedKind, Type};

use crate::{ConversionRewriter, LlvmConverter, LlvmOptions, OpId, ValueId};
use mlirformat::interfaces::types::Visibility;
use mlirformat::llvm_types::LlvmType;
use crate::prelude::*;
use mlirformat::llvm;

pub struct FuncToLlvm;

#[patterns(converter, options = LlvmOptions)]
impl FuncToLlvm {
    fn memref<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Shaped<'a>> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => Some(s),
            _ => None,
        }
    }

    fn func_attrs<'a>(cr: &ConversionRewriter<'_, 'a, '_>, op: OpId) -> Vec<NamedAttr<'a>> {
        cr.rw.body.discardable(op).into_iter().filter(|a| !matches!(&*a.name, "llvm.linkage" | "func.varargs" | "llvm.readnone")).collect()
    }

    /// An `llvm.func` with `linkage`, its body a new region
    fn llvm_func_op<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, name: &str, ty: Type<'a>, linkage: &str, loc: Option<mlirformat::Str<'a>>) -> llvm::LLVMFuncOp<'a> {
        let body = cr.rw.new_region();
        llvm::LLVMFuncOp { linkage: Some(Attribute::dialect_with("llvm.linkage", linkage)), loc, ..crate::func_op(name, ty, body) }
    }

    /// Gives `op` the attributes `attrs` it does not have yet, carried over from the op it replaces:
    /// inherent where `op`'s op has the name, discardable otherwise
    fn carry_attrs<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, attrs: Vec<NamedAttr<'a>>) {
        for a in attrs {
            if cr.rw.body[op].get(&a.name).is_none() {
                cr.rw.body[op].set(&a.name, a.value.unwrap_or(Attribute::Unit));
            }
        }
    }

    #[convert(func::FuncOp)]
    fn func<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], opts: LlvmOptions, func: func::FuncOp<'a>) -> bool {
        let Type::Function(fty) = func.function_type else { return false };
        let b = &*cr.rw.body;
        let vararg = b[op].has_flag("func.varargs");
        let bare = opts.bare_ptr || b[op].get("llvm.bareptr").is_some();
        let Some(sig) = cr.llvm_signature(opts, &fty.inputs, &fty.results, vararg, bare) else { return false };
        let b = &*cr.rw.body;
        let c_iface = !bare && b[op].get("llvm.emit_c_interface").is_some();
        if c_iface && vararg {
            return false;
        }
        let linkage = match b[op].get("llvm.linkage") {
            Some(Attribute::Extended { ext, .. }) => String::from(ext.inner().unwrap_or("external")),
            Some(_) => return false,
            None => String::from("external"),
        };
        let readnone = b[op].get("llvm.readnone").is_some();
        let name = b.sym_name(op).unwrap_or_default();
        let visibility = b.visibility(op);
        let llvm_func = b.ctx.opt.op_info("llvm.func").map_or(&[][..], |i| i.inherent);
        let attrs: Vec<NamedAttr<'_>> = b
            .discardable(op)
            .into_iter()
            .filter(|a| !llvm_func.contains(&&*a.name) && &*a.name != "llvm.linkage")
            .map(|a| match a.name.strip_prefix("llvm.").filter(|n| llvm_func.contains(n)) {
                Some(n) => NamedAttr { name: String::from(n).into(), value: a.value },
                None => a,
            })
            .collect();
        let loc = cr.rw.body[op].loc().clone();
        let (arg_attrs, res_attrs) = (func.arg_attrs, func.res_attrs);
        cr.rw.set_before(op);
        let mut f = Self::llvm_func_op(cr, &name, sig.llvm.clone(), &linkage, loc.clone());
        if visibility != Visibility::Public {
            f.sym_visibility = Some(Attribute::str(if visibility == Visibility::Private { "private" } else { "nested" }));
        }
        if readnone {
            f.memory_effects = Some(Attribute::dialect("llvm.memory_effects", "<other = none, argMem = none, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>"));
        }
        if let (Some(r), 1) = (res_attrs, fty.results.len()) {
            f.res_attrs = Some(r);
        }
        if let Some(Attribute::Array(dicts)) = arg_attrs {
            let n = sig.conversion.converted_types().len();
            let mut new: Vec<Attribute> = vec![Attribute::Dict(Vec::new()); n];
            for (i, d) in dicts.into_iter().enumerate() {
                let Some(&crate::InputMap::New { at, count }) = sig.conversion.mapping(i) else { continue };
                if count == 1 {
                    new[at] = Self::convert_arg_attrs(cr, d);
                }
            }
            if !new.is_empty() {
                f.arg_attrs = Some(Attribute::Array(new));
            }
        }
        let new = cr.rw.emit(f);
        Self::carry_attrs(cr, new, attrs);
        let (from, into) = (cr.rw.body[op].regions()[0], cr.rw.body[new].regions()[0]);
        cr.inline_region(from, into, None);
        if let Some(&entry) = cr.rw.body[into].blocks.first() {
            let current = cr.current;
            cr.apply_signature_conversion(entry, &sig.conversion, current);
        }
        if c_iface {
            cr.rw.set_after(new);
            if cr.rw.body[into].blocks.is_empty() {
                Self::wrap_external(cr, opts, &name, &fty, op, new, loc);
            } else {
                Self::wrap_for_callers(cr, opts, &name, &fty, op, new, loc);
            }
        }
        cr.erase(op);
        true
    }

    fn convert_arg_attrs<'a>(cr: &ConversionRewriter<'_, 'a, '_>, d: Attribute<'a>) -> Attribute<'a> {
        let Attribute::Dict(entries) = d else { return d };
        let tc = cr.type_converter();
        Attribute::Dict(
            entries
                .into_iter()
                .map(|n| match (&*n.name, &n.value) {
                    ("llvm.byval" | "llvm.byref" | "llvm.sret" | "llvm.inalloca", Some(Attribute::Type(t))) => {
                        let c = tc.and_then(|tc| tc.convert(t)).unwrap_or_else(|| t.clone());
                        NamedAttr { name: n.name, value: Some(Attribute::Type(c)) }
                    }
                    _ => n,
                })
                .collect(),
        )
    }

    fn c_wrapper_type<'a>(cr: &ConversionRewriter<'_, 'a, '_>, opts: LlvmOptions, fty: &mlirformat::FunctionType<'a>) -> Option<(Type<'a>, Option<Type<'a>>)> {
        let tc = cr.type_converter()?;
        let mut ret = if fty.results.is_empty() { LlvmType::void() } else { cr.llvm_pack_results(opts, &fty.results, false)?.0 };
        let mut params = Vec::new();
        let structured = matches!(LlvmType::try_from(&ret), Ok(LlvmType::Struct { .. })).then(|| ret.clone());
        if structured.is_some() {
            params.push(LlvmType::ptr());
            ret = LlvmType::void();
        }
        for t in &fty.inputs {
            let c = tc.convert(t).filter(LlvmType::compatible)?;
            params.push(if Self::memref(t).is_some() { LlvmType::ptr() } else { c });
        }
        Some((LlvmType::Func { ret: ret.into(), params, vararg: false }.into(), structured))
    }

    fn wrapper<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, orig: OpId, name: &str, ty: Type<'a>, structured: bool, loc: Option<mlirformat::Str<'a>>) -> OpId {
        let attrs = Self::func_attrs(cr, orig);
        let mut f = Self::llvm_func_op(cr, &format!("_mlir_ciface_{name}"), ty, "external", loc);
        let (args, res) = cr.rw.body[orig].typed::<func::FuncOp>().map_or((None, None), |o| (o.arg_attrs.clone(), o.res_attrs.clone()));
        match (structured, args) {
            (false, args) => {
                f.res_attrs = res;
                f.arg_attrs = args;
            }
            (true, Some(Attribute::Array(a))) => {
                f.arg_attrs = Some(Attribute::Array(core::iter::once(Attribute::Dict(Vec::new())).chain(a).collect()));
            }
            (true, _) => {}
        }
        match cr.rw.body.visibility(orig) {
            Visibility::Public => {}
            v => f.sym_visibility = Some(Attribute::str(if v == Visibility::Private { "private" } else { "nested" })),
        }
        let new = cr.rw.emit(f);
        Self::carry_attrs(cr, new, attrs);
        new
    }

    fn entry_block<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, f: OpId, ty: &Type<'a>) -> crate::BlockId {
        let Ok(LlvmType::Func { params, .. }) = LlvmType::try_from(ty) else { unreachable!("llvm.func type") };
        let r = cr.rw.body[f].regions()[0];
        let loc = cr.rw.body[f].loc().clone();
        let args: Vec<_> = params.into_iter().map(|t| (t, loc.clone())).collect();
        cr.rw.body.add_block(r, &args)
    }

    fn load<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, ty: Type<'a>, ptr: ValueId) -> ValueId {
        cr.emit(llvm::LoadOp { addr: ptr, ordering: Some(llvm::AtomicOrdering::NotAtomic), addr_ty: cr.rw.body[ptr].ty.clone(), res: ty, ..Default::default() })
    }

    fn store<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, v: ValueId, ptr: ValueId) {
        cr.rw.emit(llvm::StoreOp { value: v, addr: ptr, ordering: Some(llvm::AtomicOrdering::NotAtomic), value_ty: cr.rw.body[v].ty.clone(), addr_ty: cr.rw.body[ptr].ty.clone(), ..Default::default() });
    }

    fn alloca<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, elem: Type<'a>, n: ValueId) -> ValueId {
        cr.emit(llvm::AllocaOp { array_size: n, elem_type: Attribute::Type(elem), array_size_ty: cr.ty(n), res: LlvmType::ptr(), ..Default::default() })
    }

    fn wrap_for_callers<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, opts: LlvmOptions, name: &str, fty: &mlirformat::FunctionType<'a>, orig: OpId, f: OpId, loc: Option<mlirformat::Str<'a>>) {
        let Some((wty, structured)) = Self::c_wrapper_type(cr, opts, fty) else { return };
        let w = Self::wrapper(cr, orig, name, wty.clone(), structured.is_some(), loc);
        let entry = Self::entry_block(cr, w, &wty);
        let saved = cr.rw.ip;
        cr.rw.set_end(entry);
        let offset = usize::from(structured.is_some());
        let mut args = Vec::new();
        for (i, t) in fty.inputs.iter().enumerate() {
            let arg = cr.rw.body[entry].args[i + offset];
            if let Some(s) = Self::memref(t) {
                let Some(desc) = LlvmConverter::convert_memref(opts, s) else { return };
                let loaded = Self::load(cr, desc, arg);
                if s.shape.is_some() {
                    let rank = s.shape.as_ref().map_or(0, Vec::len);
                    args.extend(cr.unpack_desc(loaded, rank));
                } else {
                    args.push(cr.extract(loaded, &[0]));
                    args.push(cr.extract(loaded, &[1]));
                }
                continue;
            }
            args.push(arg);
        }
        let llvm_fty = cr.rw.body[f].typed::<llvm::LLVMFuncOp>().and_then(|f| if let Attribute::Type(t) = &f.function_type { Some(t.clone()) } else { None });
        let results: Vec<Type<'a>> = match LlvmType::try_from(&llvm_fty.unwrap_or_else(LlvmType::void)) {
            Ok(LlvmType::Func { ret, .. }) if !matches!(*ret, Type::Extended(ref e) if e.name == "llvm.void") => vec![*ret],
            _ => Vec::new(),
        };
        let call = cr.llvm_call(name, &args, &results);
        let res = cr.rw.body[call].results.clone();
        if structured.is_some() {
            let out = cr.rw.body[entry].args[0];
            Self::store(cr, res[0], out);
            cr.rw.emit(llvm::ReturnOp { ..Default::default() });
        } else {
            { let o_: &[ValueId] = &res; cr.rw.emit(llvm::ReturnOp { arg: o_[0..].to_vec(), arg_ty: cr.rw.body.types(&o_[0..]), ..Default::default() }) };
        }
        cr.rw.ip = saved;
    }

    fn wrap_external<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, opts: LlvmOptions, name: &str, fty: &mlirformat::FunctionType<'a>, orig: OpId, f: OpId, loc: Option<mlirformat::Str<'a>>) {
        let Some((wty, structured)) = Self::c_wrapper_type(cr, opts, fty) else { return };
        Self::wrapper(cr, orig, name, wty.clone(), structured.is_some(), loc);
        let Some(llvm_f) = cr.rw.body[f].typed_mut::<llvm::LLVMFuncOp>() else { return };
        llvm_f.linkage = Some(Attribute::dialect("llvm.linkage", "<private>"));
        let Attribute::Type(fty_llvm) = llvm_f.function_type.clone() else { return };
        let entry = Self::entry_block(cr, f, &fty_llvm);
        let saved = cr.rw.ip;
        cr.rw.set_start(entry);
        let idx = opts.index();
        let mut args = Vec::new();
        let mut rest: Vec<ValueId> = cr.rw.body[entry].args.clone().to_vec();
        if let Some(st) = &structured {
            let one = cr.index_const(&idx, 1);
            let r = Self::alloca(cr, st.clone(), one);
            args.push(r);
        }
        for t in &fty.inputs {
            if let Some(s) = Self::memref(t) {
                let n = s.shape.as_ref().map_or(2, |sh| 3 + 2 * sh.len());
                let fields: Vec<ValueId> = rest.drain(..n).collect();
                let Some(desc) = LlvmConverter::convert_memref(opts, s) else { return };
                let packed = if s.shape.is_some() { cr.pack_desc(desc.clone(), n.saturating_sub(3) / 2, &fields) } else { cr.rw.pack_unranked(desc.clone(), &fields) };
                let one = cr.index_const(&idx, 1);
                let a = Self::alloca(cr, desc, one);
                Self::store(cr, packed, a);
                args.push(a);
            } else {
                args.push(rest.remove(0));
            }
        }
        let results: Vec<Type<'a>> = match LlvmType::try_from(&wty) {
            Ok(LlvmType::Func { ret, .. }) if !matches!(*ret, Type::Extended(ref e) if e.name == "llvm.void") => vec![*ret],
            _ => Vec::new(),
        };
        let call = cr.llvm_call(&format!("_mlir_ciface_{name}"), &args, &results);
        if let Some(st) = structured {
            let r = Self::load(cr, st, args[0]);
            cr.rw.emit(llvm::ReturnOp { arg: alloc::vec![r], arg_ty: alloc::vec![cr.rw.body[r].ty.clone()], ..Default::default() });
        } else {
            let res = cr.rw.body[call].results.clone();
            { let o_: &[ValueId] = &res; cr.rw.emit(llvm::ReturnOp { arg: o_[0..].to_vec(), arg_ty: cr.rw.body.types(&o_[0..]), ..Default::default() }) };
        }
        cr.rw.ip = saved;
    }

    #[convert(func::Constant, plain)]
    fn constant<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], c: func::Constant<'a>) -> bool {
        let Some(tc) = cr.type_converter() else { return false };
        let Some(ty) = tc.convert(&cr.rw.body[cr.rw.body[op].results[0]].ty.clone()).filter(LlvmType::compatible) else { return false };
        let attrs = cr.rw.body.discardable(op);
        cr.replace_by(op, llvm::AddressOfOp { global_name: c.value, res: ty, attrs, ..Default::default() });
        true
    }

    fn promote(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], bare: bool) -> Option<Vec<ValueId>> {
        let originals = cr.rw.body[op].operands().clone();
        Self::promote_values(cr, &originals, operands, bare)
    }

    /// `promoteOperands`: the values `originals`, as `operands` (their converted values), passed
    /// to a function: a memref as its descriptor's fields, or its aligned pointer (`bare`)
    pub(crate) fn promote_values(cr: &mut ConversionRewriter<'_, '_, '_>, originals: &[ValueId], operands: &[Vec<ValueId>], bare: bool) -> Option<Vec<ValueId>> {
        let originals = originals.to_vec();
        let mut out = Vec::new();
        for (o, adapted) in originals.into_iter().zip(operands) {
            let ty = cr.rw.body[o].ty.clone();
            match Self::memref(&ty) {
                Some(s) if bare => {
                    if s.shape.is_none() {
                        return None;
                    }
                    out.push(cr.extract(adapted[0], &[1]));
                }
                Some(s) if s.shape.is_none() => {
                    out.push(cr.extract(adapted[0], &[0]));
                    out.push(cr.extract(adapted[0], &[1]));
                }
                Some(s) => {
                    let rank = s.shape.as_ref().map_or(0, Vec::len);
                    out.extend(cr.unpack_desc(adapted[0], rank));
                }
                None => out.extend(adapted.iter().copied()),
            }
        }
        Some(out)
    }

    fn call_impl(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], opts: LlvmOptions, bare: bool, indirect: bool) -> bool {
        let result_types = cr.rw.body.types(&cr.rw.body[op].results.clone());
        let packed = if result_types.is_empty() {
            None
        } else {
            match cr.llvm_pack_results(opts, &result_types, bare) {
                Some(p) => Some(p),
                None => return false,
            }
        };
        let Some(promoted) = Self::promote(cr, op, operands, bare) else { return false };
        let attrs: Vec<NamedAttr> = cr.all_attrs(op).into_iter().filter(|a| !(indirect && a.name == "callee")).collect();
        let types: Vec<Type> = packed.iter().map(|p| p.0.clone()).collect();
        let call = cr.rw.emit(llvm::CallOp { callee_operands_ty: cr.rw.body.types(&promoted), callee_operands: promoted, op_bundle_sizes: Attribute::dense_i32::<i32>(&[]), result: types, ..Default::default() });
        Self::carry_attrs(cr, call, attrs);
        let mut results = Vec::new();
        if let Some((_, groups)) = packed {
            let n: usize = groups.iter().map(Vec::len).sum();
            let r = cr.rw.body[call].results[0];
            let mut k = 0i64;
            for g in &groups {
                let mut group = Vec::new();
                for _ in g {
                    group.push(if n == 1 { r } else { cr.extract(r, &[k]) });
                    k += 1;
                }
                results.push(group);
            }
            for (i, group) in results.iter_mut().enumerate() {
                match Self::memref(&result_types[i]) {
                    Some(s) if bare && s.shape.is_some() => {
                        let Some(desc) = LlvmConverter::convert_memref(opts, s) else { return false };
                        let Some(d) = cr.desc_from_static(opts, s, desc, group[0], group[0]) else { return false };
                        *group = vec![d];
                    }
                    Some(s) if s.shape.is_none() => {
                        let Some(d) = cr.copy_unranked(opts, s, group[0], false, op) else { return false };
                        *group = vec![d];
                    }
                    _ => {}
                }
            }
        }
        cr.replace(op, results);
        true
    }

    #[convert(func::Call)]
    fn call<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], opts: LlvmOptions, call: func::Call<'a>) -> bool {
        let callee = match &call.callee {
            Attribute::SymbolRef(p) => p.last().map(|s| String::from(&**s)),
            _ => None,
        };
        let module = cr.module_of(op);
        let bare = opts.bare_ptr || module.zip(callee).is_some_and(|(m, c)| cr.rw.body.symbol_attr(m, &c, "llvm.bareptr").is_some());
        Self::call_impl(cr, op, operands, opts, bare, false)
    }

    #[convert(func::Return)]
    fn ret<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], opts: LlvmOptions, _: func::Return<'a>) -> bool {
        let func = {
            let mut at = cr.rw.body.parent_op(op);
            while let Some(o) = at.filter(|o| cr.rw.body[*o].typed::<llvm::LLVMFuncOp>().is_none()) {
                at = cr.rw.body.parent_op(o);
            }
            at
        };
        let bare = opts.bare_ptr || func.is_some_and(|f| cr.rw.body[f].get("llvm.bareptr").is_some());
        cr.llvm_return(op, operands, opts, bare)
    }

    #[convert(func::CallIndirect)]
    fn call_indirect<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], opts: LlvmOptions, _: func::CallIndirect<'a>) -> bool {
        Self::call_impl(cr, op, o, opts, false, true)
    }
}
