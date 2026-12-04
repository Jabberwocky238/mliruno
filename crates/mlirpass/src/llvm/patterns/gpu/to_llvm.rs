use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::{gpu, gpu_hand};

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, Dim, NamedAttr, Shaped, ShapedKind, Type};

use crate::patterns;
use crate::{CConv, ConversionRewriter, LlvmConverter, LlvmOptions, MemrefToLlvm, OpId, ValueId};
use crate::prelude::*;
use mlirformat::{llvm, Op};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

#[derive(Debug, Clone, Copy)]
pub struct PrintfCall {
    pub space: u32,
    pub cconv: CConv,
    pub name: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub enum Printf {
    Call(PrintfCall),
    VPrintf,
    Hip,
}

#[derive(Debug, Clone, Copy)]
pub struct GpuLlvmOptions {
    pub llvm: LlvmOptions,
    pub alloca_space: u32,
    pub workgroup_space: u32,
    pub kernel_attr: Option<&'static str>,
    pub block_size_attr: Option<&'static str>,
    pub cluster_size_attr: Option<&'static str>,
    pub kernel_cconv: CConv,
    pub func_cconv: CConv,
    pub workgroup_args: bool,
    pub printf: Option<Printf>,
    pub dynamic_shmem_align: Option<u32>,
}

pub struct GpuToLlvm;

const COPIED: [&str; 3] = ["llvm.returned", "llvm.noundef", "llvm.inreg"];
const POINTER_COPIED: [&str; 11] = ["llvm.noalias", "llvm.nocapture", "llvm.nofree", "llvm.align", "llvm.readonly", "llvm.writeonly", "llvm.readnone", "llvm.nonnull", "llvm.dereferenceable", "llvm.dereferenceable_or_null", "llvm.workgroup_attribution"];

struct Attribution<'a> {
    ty: Shaped<'a>,
    elems: i64,
    elem: Type<'a>,
}

impl<'a> Attribution<'a> {
    fn of(cr: &Cr<'_, 'a, '_>, t: &Type<'a>) -> Option<Self> {
        let Type::Shaped(s) = t else { return None };
        if s.kind != ShapedKind::MemRef {
            return None;
        }
        let elems = s.shape.as_ref()?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).product::<Option<i64>>()?;
        let elem = cr.type_converter()?.convert(&s.elem)?;
        Some(Self { ty: *s.clone(), elems, elem })
    }

    fn descriptor(&self, cr: &mut Cr<'_, 'a, '_>, o: LlvmOptions, ptr: ValueId) -> Option<ValueId> {
        let desc = LlvmConverter::convert_memref(o, &self.ty)?;
        cr.desc_from_static(o, &self.ty, desc, ptr, ptr)
    }
}

#[patterns(converter, options = GpuLlvmOptions)]
impl GpuToLlvm {
    #[convert(gpu::DynamicSharedMemoryOp)]
    fn dynamic_shared_memory<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuLlvmOptions, _: gpu::DynamicSharedMemoryOp<'a>) -> bool {
        let Some(bits) = o.dynamic_shmem_align else { return false };
        let b = &*cr.rw.body;
        let Type::Shaped(s) = b[b[op].results[0]].ty.clone() else { return false };
        let Some(elem) = MemrefToLlvm::elem(cr, &s.elem) else { return false };
        let zero = Shaped { shape: Some(vec![mlirformat::Dim::Static(0)]), elem: elem.clone().into(), extras: s.extras.iter().filter(|x| !x.is_layout()).cloned().collect(), ..*s.clone() };
        let Some(desc_ty) = cr.converted(&Type::Shaped(alloc::boxed::Box::new(zero.clone()))) else { return false };
        let Some(LlvmType::Ptr(space)) = LlvmType::try_from(&desc_ty).ok().and_then(|t| if let LlvmType::Struct { body: Some(f), .. } = t { f.first().and_then(|p| LlvmType::try_from(p).ok()) } else { None }) else { return false };
        let align = i64::from(bits / zero.elem.bit_width().unwrap_or(8).max(1));
        let b = &*cr.rw.body;
        let mut module = b.parent_op(op);
        while let Some(m) = module.filter(|m| b[*m].typed::<gpu::GPUModuleOp>().is_none()) {
            module = b.parent_op(m);
        }
        let Some(module) = module else { return false };
        let top = b.top_block(module);
        let array = LlvmType::array(0, elem.clone());
        let globals: Vec<OpId> = b.ops(top).filter(|g| b[*g].typed::<llvm::GlobalOp>().is_some()).collect();
        let int = |a: &Option<Attribute<'_>>| a.as_ref().and_then(MemrefToLlvm::int).unwrap_or(0);
        let existing = globals.iter().copied().find(|g| {
            b[*g].typed::<llvm::GlobalOp>().is_some_and(|g| g.global_type == Attribute::Type(array.clone()) && int(&g.addr_space) == i64::from(space) && int(&g.alignment) == align)
        });
        let name = match existing {
            Some(g) => b.sym_name(g).unwrap_or_default(),
            None => {
                let taken: Vec<String> = globals.iter().filter_map(|g| b.sym_name(*g)).collect();
                let name = (0..).map(|i| format!("__dynamic_shmem__{i}")).find(|n| !taken.contains(n)).expect("a free name");
                let loc = b[op].loc().clone();
                let saved = cr.rw.ip;
                cr.rw.set_start(top);
                let initializer = cr.rw.new_region();
                let g = cr.rw.emit(llvm::GlobalOp {
                    addr_space: Some(Attribute::i32(space.into())),
                    global_type: Attribute::Type(array),
                    linkage: Attribute::dialect("llvm.linkage", "<internal>"),
                    sym_name: Attribute::str(&name),
                    alignment: (align != 0).then(|| Attribute::i64(align)),
                    initializer,
                    ..Default::default()
                });
                cr.rw.body[g].set_loc(loc);
                cr.rw.ip = saved;
                name
            }
        };
        cr.rw.set_before(op);
        let ptr: Type<'_> = LlvmType::Ptr(space).into();
        let base = cr.emit(llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![name.into()]), res: ptr.clone(), ..Default::default() });
        let shmem = MemrefToLlvm::gep(cr, ptr, elem, base, &[crate::patterns::LlvmGep::C(0)], 0);
        let Some((sizes, strides, _)) = MemrefToLlvm::desc_sizes(cr, o.llvm, &zero, &[], true) else { return false };
        let Some(d) = MemrefToLlvm::create_desc(cr, o.llvm, &zero, shmem, shmem, &sizes, &strides) else { return false };
        cr.replace(op, vec![vec![d]]);
        true
    }

    fn count(a: Option<&Attribute<'_>>) -> usize {
        match a {
            Some(Attribute::Int { lit, .. }) => lit.parse().unwrap_or(0),
            _ => 0,
        }
    }

    fn dict<'a>(a: Option<&Attribute<'a>>, i: usize) -> Vec<NamedAttr<'a>> {
        match a {
            Some(Attribute::Array(ds)) => match ds.get(i) {
                Some(Attribute::Dict(d)) => d.clone(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    #[convert(gpu_hand::Func)]
    fn func<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: GpuLlvmOptions, func: gpu_hand::Func<'a>) -> bool {
        let b = &*cr.rw.body;
        let Type::Function(fty) = &func.function_type else { return false };
        let Some(&entry) = b[func.body].blocks.first() else { return false };
        let n_in = fty.inputs.len();
        let n_wg = Self::count(func.workgroup_attributions.as_ref());
        let block_types = b.types(&b[entry].args);
        let wg: Option<Vec<Attribution<'a>>> = block_types[n_in..n_in + n_wg].iter().map(|t| Attribution::of(cr, t)).collect();
        let private: Option<Vec<Attribution<'a>>> = block_types[n_in + n_wg..].iter().map(|t| Attribution::of(cr, t)).collect();
        let (Some(wg), Some(private)) = (wg, private) else { return false };
        let wg_ptr: Type<'a> = LlvmType::Ptr(o.workgroup_space).into();
        let n_ptr = if o.workgroup_args { n_wg } else { 0 };
        let inputs: Vec<Type<'a>> = fty.inputs.iter().cloned().chain(core::iter::repeat_n(wg_ptr.clone(), n_ptr)).collect();
        let Some(mut sig) = cr.llvm_signature_of(o.llvm, &inputs, block_types.len() + n_ptr, &fty.results, false, o.llvm.bare_ptr) else { return false };

        let b = &*cr.rw.body;
        let name = b.sym_name(op).unwrap_or_default();
        let loc = b[op].loc().clone();
        let kernel = func.kernel;
        let mut arg_attrs: Vec<Vec<NamedAttr<'a>>> = (0..n_in).map(|i| Self::dict(func.arg_attrs.as_ref(), i)).collect();
        for a in &wg[..n_ptr] {
            let attribution = Attribute::dialect_with("llvm.mlir.workgroup_attribution", format_args!("{} : i64, {}", a.elems, a.elem));
            arg_attrs.push(vec![NamedAttr { name: "llvm.noalias".into(), value: None }, NamedAttr { name: "llvm.workgroup_attribution".into(), value: Some(attribution) }]);
        }
        let align = |a: &Option<Attribute<'a>>, i: usize| Self::dict(a.as_ref(), i).into_iter().find(|a| a.name == "llvm.align").and_then(|a| a.value);
        let private_align: Vec<Option<Attribute<'a>>> = (0..private.len()).map(|i| align(&func.private_attrib_attrs, i)).collect();
        let wg_align: Vec<Option<Attribute<'a>>> = (0..n_wg).map(|i| align(&func.workgroup_attrib_attrs, i)).collect();
        let body = cr.rw.new_region();
        let mut f = llvm::LLVMFuncOp {
            linkage: Some(Attribute::dialect("llvm.linkage", "<external>")),
            c_conv: Some((if kernel { o.kernel_cconv } else { o.func_cconv }).into()),
            ..crate::func_op(&name, sig.llvm.clone(), body)
        };
        let (block, grid, cluster) = (func.known_block_size.clone(), func.known_grid_size.clone(), func.known_cluster_size.clone());
        // The discardable attributes go along; an `llvm.`-prefixed one names a property of llvm.func
        let llvm_func = cr.rw.body.ctx.opt.op_info("llvm.func").map_or(&[][..], |i| i.inherent);
        let set = |f: &mut llvm::LLVMFuncOp<'a>, n: &str, v: Attribute<'a>| f.set_attr(n, Some(v)).is_ok();
        for a in cr.rw.body.discardable(op) {
            if llvm_func.contains(&&*a.name) {
                continue;
            }
            let name = a.name.strip_prefix("llvm.").filter(|n| llvm_func.contains(n)).unwrap_or(&a.name);
            if !set(&mut f, name, a.value.unwrap_or(Attribute::Unit)) {
                return false;
            }
        }
        for (n, v) in [("gpu.known_block_size", &block), ("gpu.known_grid_size", &grid), ("gpu.known_cluster_size", &cluster)] {
            if let Some(v) = v {
                set(&mut f, n, v.clone());
            }
        }
        if kernel {
            set(&mut f, "gpu.kernel", Attribute::Unit);
            if let Some(k) = o.kernel_attr {
                set(&mut f, k, Attribute::Unit);
            }
            for (n, v) in [(o.block_size_attr, &block), (o.cluster_size_attr, &cluster)] {
                if let (Some(n), Some(v)) = (n, v) {
                    set(&mut f, n, v.clone());
                }
            }
        }
        cr.rw.set_before(op);
        let mut globals = Vec::new();
        if !o.workgroup_args {
            for (i, a) in wg.iter().enumerate() {
                let g = format!("__wg_{name}_{i}");
                let initializer = cr.rw.new_region();
                let gd = cr.rw.emit(llvm::GlobalOp {
                    global_type: Attribute::Type(LlvmType::array(a.elems as u64, a.elem.clone())),
                    linkage: Attribute::dialect("llvm.linkage", "<internal>"),
                    sym_name: Attribute::str(&g),
                    addr_space: Some(Attribute::i32(o.workgroup_space.into())),
                    alignment: wg_align[i].clone(),
                    initializer,
                    ..Default::default()
                });
                cr.rw.body[gd].set_loc(loc.clone());
                globals.push(g);
            }
        }
        let new = cr.rw.emit(f);
        cr.rw.body[new].set_loc(loc.clone());

        let mut ptrs = Vec::new();
        for i in 0..n_ptr {
            let v = cr.rw.body.insert_arg(entry, n_in + i, wg_ptr.clone(), loc.clone());
            ptrs.push(v);
        }
        cr.rw.set_start(entry);
        let n_proper = n_in + n_ptr;
        for (i, a) in wg.iter().enumerate() {
            let ptr = match ptrs.get(i) {
                Some(p) => *p,
                None => {
                    let ty: Type<'a> = LlvmType::Ptr(o.workgroup_space).into();
                    let addr = cr.emit(llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![mlirformat::Str::Owned(globals[i].clone())]), res: ty.clone(), ..Default::default() });
                    let arr = LlvmType::array(a.elems as u64, a.elem.clone());
                    cr.emit(llvm::GEPOp { base: addr, raw_constant_indices: Attribute::dense_i32(&[0, 0]), elem_type: Attribute::Type(arr), base_ty: cr.ty(addr), res: ty, ..Default::default() })
                }
            };
            let Some(d) = a.descriptor(cr, o.llvm, ptr) else { return false };
            sig.conversion.remap_values(n_proper + i, vec![d]);
        }
        for (i, a) in private.iter().enumerate() {
            let n = cr.llvm_constant(Attribute::i64(a.elems), Type::int(64));
            let p = cr.emit(llvm::AllocaOp {
                array_size: n,
                elem_type: Attribute::Type(a.elem.clone()),
                alignment: private_align[i].clone(),
                array_size_ty: cr.ty(n),
                res: LlvmType::Ptr(o.alloca_space).into(),
                ..Default::default()
            });
            let Some(d) = a.descriptor(cr, o.llvm, p) else { return false };
            sig.conversion.remap_values(n_proper + n_wg + i, vec![d]);
        }

        let (from, into) = (func.body, body);
        cr.inline_region(from, into, None);
        let Some(conv) = cr.current else { return false };
        if cr.convert_region_types(into, conv, Some(&sig.conversion)).is_none() {
            return false;
        }
        Self::copy_arg_attrs(cr, new, &sig, &arg_attrs);
        cr.erase(op);
        true
    }

    fn copy_arg_attrs<'a>(cr: &mut Cr<'_, 'a, '_>, f: OpId, sig: &crate::LlvmSignature<'a>, arg_attrs: &[Vec<NamedAttr<'a>>]) {
        let types = sig.conversion.converted_types();
        let mut out: Vec<Vec<NamedAttr<'a>>> = vec![Vec::new(); types.len()];
        for (i, attrs) in arg_attrs.iter().enumerate() {
            let Some(&crate::InputMap::New { at, count }) = sig.conversion.mapping(i) else { continue };
            let is_ptr = |j: usize| matches!(LlvmType::try_from(&types[j]), Ok(LlvmType::Ptr(_)));
            let to_ptr = (at..at + count).any(is_ptr);
            for a in attrs {
                if COPIED.contains(&&*a.name) {
                    (at..at + count).for_each(|j| out[j].push(a.clone()));
                } else if to_ptr && POINTER_COPIED.contains(&&*a.name) && !(count > 1 && a.name == "llvm.noalias") {
                    (at..at + count).filter(|j| is_ptr(*j)).for_each(|j| out[j].push(a.clone()));
                }
            }
        }
        if out.iter().all(Vec::is_empty) {
            return;
        }
        let array = Attribute::Array(
            out.into_iter()
                .map(|mut d| {
                    d.sort_by(|x, y| x.name.cmp(&y.name));
                    Attribute::Dict(d)
                })
                .collect(),
        );
        cr.modify(f, |b| b[f].set("arg_attrs", array));
    }

    #[convert(gpu::ReturnOp)]
    fn ret<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuLlvmOptions, _: gpu::ReturnOp<'a>) -> bool {
        cr.llvm_return(op, operands, o.llvm, o.llvm.bare_ptr)
    }

    fn escaped(bytes: &[u8]) -> String {
        let mut lit = String::with_capacity(bytes.len());
        for &b in bytes {
            match b {
                b'\\' => lit.push_str("\\\\"),
                b' '..=b'~' if b != b'"' => lit.push(b as char),
                b => lit.push_str(&format!("\\{b:02X}")),
            }
        }
        lit
    }

    pub(crate) fn string_constant<'a>(cr: &mut Cr<'_, 'a, '_>, module: OpId, prefix: &str, bytes: &[u8], space: u32, loc: Option<mlirformat::Str<'a>>) -> (String, Type<'a>) {
        let mut data = bytes.to_vec();
        data.push(0);
        let ty = LlvmType::array(data.len() as u64, Type::int(8));
        let value = Attribute::Str { lit: mlirformat::Str::Owned(Self::escaped(&data)), ty: None };
        let block = cr.rw.body.top_block(module);
        let space_attr = Attribute::i32(space.into());
        let b = &*cr.rw.body;
        let found = b.ops(block).find(|g| {
            b[*g].typed::<llvm::GlobalOp>().is_some_and(|g| {
                g.global_type == Attribute::Type(ty.clone()) && g.constant && g.value.as_ref() == Some(&value) && g.alignment.as_ref().is_none_or(|a| *a == Attribute::i64(0)) && g.addr_space.as_ref().map_or(space == 0, |a| *a == space_attr)
            })
        });
        if let Some(g) = found {
            return (b.sym_name(g).unwrap_or_default(), ty);
        }
        let name = (0..).map(|i| format!("{prefix}{i}")).find(|n| cr.rw.body.lookup(module, n).is_none()).unwrap_or_default();
        let saved = cr.rw.ip;
        cr.rw.set_start(block);
        let initializer = cr.rw.new_region();
        let g = cr.rw.emit(llvm::GlobalOp {
            constant: true,
            global_type: Attribute::Type(ty.clone()),
            linkage: Attribute::dialect("llvm.linkage", "<internal>"),
            sym_name: Attribute::str(&name),
            value: Some(value),
            addr_space: Some(space_attr),
            initializer,
            ..Default::default()
        });
        cr.rw.body[g].set_loc(loc);
        cr.rw.ip = saved;
        (name, ty)
    }

    #[convert(gpu::PrintfOp)]
    fn printf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: GpuLlvmOptions, printf: gpu::PrintfOp<'a>) -> bool {
        let Attribute::Str { lit, .. } = &printf.format else { return false };
        let bytes = crate::unescape(lit);
        let p = match o.printf {
            Some(Printf::Call(p)) => p,
            Some(Printf::VPrintf) => return Self::vprintf(cr, op, operands, &bytes),
            Some(Printf::Hip) => return Self::hip_printf(cr, op, operands, &bytes),
            None => return false,
        };
        let Some(module) = cr.module_of(op) else { return false };
        let ptr: Type<'a> = LlvmType::Ptr(p.space).into();
        let fty: Type<'a> = LlvmType::Func { ret: Type::int(32).into(), params: vec![ptr.clone()], vararg: true }.into();
        let f = match cr.rw.body.lookup(module, p.name).filter(|f| cr.rw.body[*f].typed::<llvm::LLVMFuncOp>().is_some()) {
            Some(f) => f,
            None => match cr.llvm_func(module, p.name, vec![ptr.clone()], Type::int(32), true) {
                Some(f) => f,
                None => return false,
            },
        };
        let callee_ty = match cr.rw.body[f].typed::<llvm::LLVMFuncOp>().map(|f| &f.function_type) {
            Some(Attribute::Type(t)) => t.clone(),
            _ => fty,
        };
        cr.modify(f, |b| {
            if let Some(func) = b[f].typed_mut::<llvm::LLVMFuncOp>() {
                func.c_conv = Some(p.cconv.into());
            }
        });
        let loc = cr.rw.body[op].loc().clone();
        let (global, arr) = Self::string_constant(cr, module, "printfFormat_", &bytes, p.space, loc);
        cr.rw.set_before(op);
        let addr = cr.emit(llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![mlirformat::Str::Owned(global)]), res: ptr.clone(), ..Default::default() });
        let start = cr.emit(llvm::GEPOp { base: addr, raw_constant_indices: Attribute::dense_i32(&[0, 0]), elem_type: Attribute::Type(arr), base_ty: cr.ty(addr), res: ptr, ..Default::default() });
        let mut args = vec![start];
        args.extend(operands.iter().flatten().copied());
        let ret = match LlvmType::try_from(&callee_ty) {
            Ok(LlvmType::Func { ret, .. }) if !matches!(LlvmType::try_from(&*ret), Ok(LlvmType::Void)) => vec![*ret],
            _ => Vec::new(),
        };
        let call = cr.llvm_call(p.name, &args, &ret);
        cr.modify(call, |b| {
            if let Some(c) = b[call].typed_mut::<llvm::CallOp>() {
                c.c_conv = Some(p.cconv.into());
                c.var_callee_type = Some(Attribute::Type(callee_ty));
            }
        });
        cr.erase(op);
        true
    }

    fn hip_printf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], bytes: &[u8]) -> bool {
        let Some(module) = cr.module_of(op) else { return false };
        let args: Vec<ValueId> = operands.iter().flatten().copied().collect();
        let (i32t, i64t, ptr) = (Type::int(32), Type::int(64), LlvmType::ptr());
        let loc = cr.rw.body[op].loc().clone();
        let define = |cr: &mut Cr<'_, 'a, '_>, name: &str, params: Vec<Type<'a>>| -> bool {
            if cr.rw.body.lookup(module, name).is_some() {
                return true;
            }
            match cr.llvm_func(module, name, params, Type::int(64), false) {
                Some(f) => {
                    cr.rw.body[f].set_loc(loc.clone());
                    true
                }
                None => false,
            }
        };
        if !define(cr, "__ockl_printf_begin", vec![i64t.clone()]) {
            return false;
        }
        if !args.is_empty() {
            let mut p = vec![i64t.clone(), i32t.clone()];
            p.extend(core::iter::repeat_n(i64t.clone(), 7));
            p.push(i32t.clone());
            if !define(cr, "__ockl_printf_append_args", p) {
                return false;
            }
        }
        if !define(cr, "__ockl_printf_append_string_n", vec![i64t.clone(), ptr.clone(), i64t.clone(), i32t.clone()]) {
            return false;
        }
        cr.rw.set_before(op);
        fn c<'a>(cr: &mut Cr<'_, 'a, '_>, v: i64, t: &Type<'a>) -> ValueId {
            cr.llvm_constant(Attribute::of_int(v.into(), Type::int(t.bit_width().unwrap_or(64))), t.clone())
        }
        let zero64 = c(cr, 0, &i64t);
        let begin = cr.llvm_call("__ockl_printf_begin", &[zero64], &[i64t.clone()]);
        let mut desc = cr.rw.body[begin].results[0];
        let (global, arr) = Self::string_constant(cr, module, "printfFormat_", &bytes, 0, loc.clone());
        cr.rw.set_before(op);
        let addr = cr.emit(llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![mlirformat::Str::Owned(global)]), res: ptr.clone(), ..Default::default() });
        let start = cr.emit(llvm::GEPOp { base: addr, raw_constant_indices: Attribute::dense_i32(&[0, 0]), elem_type: Attribute::Type(arr), base_ty: cr.ty(addr), res: ptr, ..Default::default() });
        let len = c(cr, bytes.len() as i64 + 1, &i64t);
        let one = c(cr, 1, &i32t);
        let zero = c(cr, 0, &i32t);
        let last = if args.is_empty() { one } else { zero };
        let call = cr.llvm_call("__ockl_printf_append_string_n", &[desc, start, len, last], &[i64t.clone()]);
        desc = cr.rw.body[call].results[0];
        for (g, chunk) in args.chunks(7).enumerate() {
            let n = c(cr, chunk.len() as i64, &i32t);
            let mut call_args = vec![desc, n];
            for a in chunk {
                let mut v = *a;
                let t = cr.rw.body[v].ty.clone();
                if let Type::Float(k) = t {
                    if k != mlirformat::FloatKind::F64 {
                        v = cr.emit(llvm::FPExtOp { arg: v, arg_ty: cr.ty(v), res: Type::Float(mlirformat::FloatKind::F64), ..Default::default() });
                    }
                    v = cr.emit(llvm::BitcastOp { arg: v, arg_ty: cr.ty(v), res: i64t.clone(), ..Default::default() });
                }
                if cr.rw.body[v].ty.bit_width() != Some(64) {
                    v = cr.emit(llvm::ZExtOp { arg: v, arg_ty: cr.ty(v), res: i64t.clone(), ..Default::default() });
                }
                call_args.push(v);
            }
            call_args.extend(core::iter::repeat_n(zero64, 7 - chunk.len()));
            call_args.push(if (g + 1) * 7 >= args.len() { one } else { zero });
            let call = cr.llvm_call("__ockl_printf_append_args", &call_args, &[i64t.clone()]);
            desc = cr.rw.body[call].results[0];
        }
        cr.erase(op);
        true
    }

    fn vprintf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], bytes: &[u8]) -> bool {
        let Some(module) = cr.module_of(op) else { return false };
        let ptr: Type<'a> = LlvmType::ptr();
        let gloc: Option<mlirformat::Str<'a>> = Some(cr.rw.body[op].loc().as_deref().and_then(crate::file_line_col).unwrap_or_else(|| String::from("unknown")).into());
        if cr.rw.body.lookup(module, "vprintf").is_none() {
            let Some(f) = cr.llvm_func(module, "vprintf", vec![ptr.clone(), ptr.clone()], Type::int(32), false) else { return false };
            cr.rw.body[f].set_loc(gloc.clone());
        }
        let (global, arr) = Self::string_constant(cr, module, "printfFormat_", &bytes, 0, gloc);
        cr.rw.set_before(op);
        let addr = cr.emit(llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![mlirformat::Str::Owned(global)]), res: ptr.clone(), ..Default::default() });
        let start = cr.emit(llvm::GEPOp { base: addr, raw_constant_indices: Attribute::dense_i32(&[0, 0]), elem_type: Attribute::Type(arr), base_ty: cr.ty(addr), res: ptr.clone(), ..Default::default() });
        let mut types = Vec::new();
        let mut args = Vec::new();
        for v in operands.iter().flatten().copied() {
            let ty = cr.rw.body[v].ty.clone();
            if matches!(ty, Type::Float(_)) {
                let f64t = Type::Float(mlirformat::FloatKind::F64);
                args.push(cr.emit(llvm::FPExtOp { arg: v, arg_ty: cr.ty(v), res: f64t.clone(), ..Default::default() }));
                types.push(f64t);
            } else {
                args.push(v);
                types.push(ty);
            }
        }
        let st = LlvmType::literal(types);
        let one = cr.llvm_constant(Attribute::index(1), Type::int(64));
        let alloc = cr.emit(llvm::AllocaOp { array_size: one, elem_type: Attribute::Type(st.clone()), array_size_ty: cr.ty(one), res: ptr.clone(), ..Default::default() });
        for (i, a) in args.into_iter().enumerate() {
            let p = cr.emit(llvm::GEPOp { base: alloc, raw_constant_indices: Attribute::dense_i32(&[0, i as i32]), elem_type: Attribute::Type(st.clone()), base_ty: cr.ty(alloc), res: ptr.clone(), ..Default::default() });
            cr.rw.emit(llvm::StoreOp { value: a, addr: p, ordering: Some(llvm::AtomicOrdering::NotAtomic), value_ty: cr.rw.body[a].ty.clone(), addr_ty: cr.rw.body[p].ty.clone(), ..Default::default() });
        }
        cr.llvm_call("vprintf", &[start, alloc], &[Type::int(32)]);
        cr.erase(op);
        true
    }
}
