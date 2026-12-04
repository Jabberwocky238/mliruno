mod interfaces;
mod libcall;
mod map_to;
mod memref_desc;
mod pattern;
mod signature;

pub use interfaces::{LlvmEnv, ToLlvmInterfaces};
pub use libcall::{file_line_col, LibFns, LlvmLibcalls};
pub use map_to::{LlvmAttrs, LlvmMapTo, LlvmTarget, MakeLlvm};
pub use memref_desc::{MemrefDescAccess, MemrefDescBuild};
pub use pattern::{map_to_llvm, LlvmPatterns, MapFlags};
pub use signature::{LlvmSignature, LlvmSignatures};

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, Dim, FloatKind, Shaped, ShapedKind, Signedness, Type};

use crate::{Action, ConversionRewriter, ConversionTarget, MemrefLayout, OpId, TypeConverter, ValueId};
use mlirformat::llvm;
use mlirformat::builtin;

#[derive(Debug, Clone, Copy)]
pub struct LlvmOptions {
    pub index_bitwidth: u32,
    pub bare_ptr: bool,
    pub gpu_spaces: Option<GpuSpaces>,
    pub amdgpu_spaces: bool,
    pub ptr_spaces: bool,
}

impl Default for LlvmOptions {
    fn default() -> Self {
        Self { index_bitwidth: 64, bare_ptr: false, gpu_spaces: None, amdgpu_spaces: false, ptr_spaces: false }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuAddressSpace {
    Global,
    Workgroup,
    Private,
    Constant,
}

impl GpuAddressSpace {
    const NAMES: [(&'static str, Self); 4] = [("global", Self::Global), ("workgroup", Self::Workgroup), ("private", Self::Private), ("constant", Self::Constant)];
}

impl TryFrom<&Attribute<'_>> for GpuAddressSpace {
    type Error = ();
    fn try_from(a: &Attribute<'_>) -> Result<Self, ()> {
        let Attribute::Extended { ext, .. } = a else { return Err(()) };
        let body = ext.body.as_deref().filter(|_| ext.name == "gpu.address_space").ok_or(())?;
        let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).ok_or(())?.trim();
        Self::NAMES.iter().find(|(n, _)| *n == body).map(|(_, v)| *v).ok_or(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmdgpuAddressSpace {
    FatRawBuffer = 7,
    BufferRsrc = 8,
    FatStructuredBuffer = 9,
}

impl AmdgpuAddressSpace {
    const NAMES: [(&'static str, Self); 3] = [("fat_raw_buffer", Self::FatRawBuffer), ("buffer_rsrc", Self::BufferRsrc), ("fat_structured_buffer", Self::FatStructuredBuffer)];
}

impl TryFrom<&Attribute<'_>> for AmdgpuAddressSpace {
    type Error = ();
    fn try_from(a: &Attribute<'_>) -> Result<Self, ()> {
        let Attribute::Extended { ext, .. } = a else { return Err(()) };
        let body = ext.body.as_deref().filter(|_| ext.name == "amdgpu.address_space").ok_or(())?;
        let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).ok_or(())?.trim();
        Self::NAMES.iter().find(|(n, _)| *n == body).map(|(_, v)| *v).ok_or(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CConv {
    C,
    SpirFunc,
    SpirKernel,
    AmdgpuKernel,
    PtxKernel,
}

impl CConv {
    pub const fn name(self) -> &'static str {
        match self {
            CConv::C => "ccc",
            CConv::SpirFunc => "spir_funccc",
            CConv::SpirKernel => "spir_kernelcc",
            CConv::AmdgpuKernel => "amdgpu_kernelcc",
            CConv::PtxKernel => "ptx_kernelcc",
        }
    }
}

impl From<CConv> for Attribute<'static> {
    fn from(c: CConv) -> Self {
        Attribute::dialect_with("llvm.cconv", c.name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuSpaces {
    pub global: u32,
    pub workgroup: u32,
    pub private: u32,
    pub constant: u32,
}

impl GpuSpaces {
    pub const OPENCL: Self = Self { global: 1, workgroup: 3, private: 0, constant: 2 };

    pub fn of(self, s: GpuAddressSpace) -> u32 {
        match s {
            GpuAddressSpace::Global => self.global,
            GpuAddressSpace::Workgroup => self.workgroup,
            GpuAddressSpace::Private => self.private,
            GpuAddressSpace::Constant => self.constant,
        }
    }
}

impl LlvmOptions {
    pub fn bitwidth(index_bitwidth: u32) -> Self {
        Self { index_bitwidth, ..Self::default() }
    }

    pub fn derived() -> Self {
        Self { index_bitwidth: 0, ..Self::default() }
    }

    pub fn at(self, body: &crate::Body<'_>, op: crate::OpId) -> Self {
        if self.index_bitwidth != 0 {
            return self;
        }
        Self { index_bitwidth: crate::DataLayout::index_bitwidth(body, op), ..self }
    }

    pub fn index(&self) -> Type<'static> {
        Type::int(self.index_bitwidth)
    }

    pub fn address_space(&self, s: &Shaped<'_>) -> Option<u32> {
        let space = s.extras.iter().find(|a| !a.is_layout());
        match space {
            None => Some(0),
            Some(Attribute::Int { lit, ty: None | Some(Type::Index | Type::Integer { signedness: Signedness::Signless, .. }) }) => lit.parse().ok(),
            Some(a) if self.amdgpu_spaces && AmdgpuAddressSpace::try_from(a).is_ok() => AmdgpuAddressSpace::try_from(a).ok().map(|s| s as u32),
            Some(Attribute::Extended { ext, .. }) if self.ptr_spaces && ext.name == "ptr.generic_space" => Some(0),
            Some(a) => Some(self.gpu_spaces?.of(GpuAddressSpace::try_from(a).ok()?)),
        }
    }

    pub fn strided(&self, s: &Shaped<'_>) -> bool {
        s.extras.iter().all(|a| !matches!(a, Attribute::Builtin { name, .. } if name == "affine_map")) || s.strides_and_offset().is_some()
    }

    pub fn descriptor_fields<'a>(&self, s: &Shaped<'a>, elem_ok: bool, unpack: bool) -> Option<Vec<Type<'a>>> {
        if !self.strided(s) || !elem_ok {
            return None;
        }
        let ptr: Type<'a> = LlvmType::Ptr(self.address_space(s)?).into();
        let idx = self.index();
        let mut out = vec![ptr.clone(), ptr, idx.clone()];
        let rank = s.shape.as_ref().map_or(0, Vec::len);
        if rank > 0 {
            if unpack {
                out.extend(core::iter::repeat_n(idx, 2 * rank));
            } else {
                out.extend(core::iter::repeat_n(LlvmType::array(rank as u64, idx), 2));
            }
        }
        Some(out)
    }
}

pub struct LlvmConverter;

pub type IdentifiedStructs = core::cell::RefCell<alloc::collections::BTreeMap<String, (bool, String)>>;

impl LlvmConverter {
    pub fn identified_in(body: &crate::Body<'_>, top: OpId) -> IdentifiedStructs {
        fn visit(t: &Type<'_>, out: &mut alloc::collections::BTreeMap<String, (bool, String)>) {
            match t {
                Type::Function(f) => f.inputs.iter().chain(&f.results).for_each(|x| visit(x, out)),
                Type::Shaped(s) => visit(&s.elem, out),
                _ => {}
            }
            match LlvmType::try_from(t) {
                Ok(LlvmType::Struct { name, packed, body: Some(b), .. }) => {
                    if let Some(n) = name {
                        out.entry(n).or_insert((packed, LlvmConverter::body_text(&b)));
                    }
                    b.iter().for_each(|x| visit(x, out));
                }
                Ok(LlvmType::Array(_, e)) => visit(&e, out),
                Ok(LlvmType::Func { ret, params, .. }) => core::iter::once(&*ret).chain(&params).for_each(|x| visit(x, out)),
                _ => {}
            }
        }
        let mut out = alloc::collections::BTreeMap::new();
        for o in body.ops_in(top) {
            let d = &body[o];
            d.results.iter().for_each(|r| visit(&body[*r].ty, &mut out));
            for r in &d.regions() {
                for blk in &body[*r].blocks {
                    body[*blk].args.iter().for_each(|a| visit(&body[*a].ty, &mut out));
                }
            }
            for a in d.all_attrs() {
                if let Some(Attribute::Type(t)) = &a.value {
                    visit(t, &mut out);
                }
            }
        }
        core::cell::RefCell::new(out)
    }

    fn body_text(b: &[Type<'_>]) -> String {
        b.iter().map(|t| format!("{t}")).collect::<Vec<_>>().join(", ")
    }

    pub fn with_identified<'c>(tc: &mut TypeConverter<'c>, options: LlvmOptions, registry: &'c IdentifiedStructs) {
        tc.conversion(move |t| match LlvmType::try_from(t).ok()? {
            LlvmType::Struct { name: Some(n), packed, body: Some(b), opaque } if !LlvmType::compatible(t) => {
                let converted = format!("_Converted.{n}");
                let body = b
                    .iter()
                    .map(|e| match LlvmType::try_from(e) {
                        Ok(LlvmType::Struct { name: Some(m), body: None, packed, opaque }) if m == n => Some(LlvmType::Struct { name: Some(converted.clone()), packed, body: None, opaque }.into()),
                        _ => Self::scalar(e, options),
                    })
                    .collect::<Option<Vec<_>>>();
                let Some(body) = body else { return Some(None) };
                let text = Self::body_text(&body);
                let mut reg = registry.borrow_mut();
                match reg.get(&converted) {
                    Some((p, b)) if *p != packed || *b != text => return Some(None),
                    Some(_) => {}
                    None => {
                        reg.insert(converted.clone(), (packed, text));
                    }
                }
                Some(Some(vec![LlvmType::Struct { name: Some(converted), packed, body: Some(body), opaque }.into()]))
            }
            _ => None,
        });
    }
}

impl LlvmConverter {
    pub fn build<'c>(options: LlvmOptions) -> TypeConverter<'c> {
        let mut tc = TypeConverter::default();
        tc.conversion(move |t| match t {
            Type::Complex(e) => {
                let e = Self::scalar(e, options)?;
                Some(Some(vec![LlvmType::literal(vec![e.clone(), e])]))
            }
            _ => None,
        });
        tc.conversion(move |t| match t {
            Type::Float(k) => Some(Self::float(*k).map(|t| vec![t])),
            _ => None,
        });
        tc.conversion(|t| matches!(t, Type::Function(_)).then(|| Some(vec![LlvmType::ptr()])));
        tc.conversion(move |t| matches!(t, Type::Index).then(|| Some(vec![options.index()])));
        tc.conversion(|t| match t {
            Type::Integer { width, .. } => Some(Some(vec![Type::int(*width)])),
            _ => None,
        });
        tc.conversion(move |t| match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some() => {
                let ok = Self::scalar(&s.elem, options).is_some();
                Some(options.descriptor_fields(s, ok, false).map(|f| vec![LlvmType::literal(f)]))
            }
            _ => None,
        });
        tc.conversion(move |t| match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_none() => {
                Some(Self::scalar(&s.elem, options).map(|_| vec![LlvmType::literal(vec![options.index(), LlvmType::ptr()])]))
            }
            _ => None,
        });
        tc.conversion(move |t| match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => Some(Self::vector(s, options).map(|t| vec![t])),
            _ => None,
        });
        tc.conversion(|t| LlvmType::compatible(t).then(|| Some(vec![t.clone()])));
        tc.conversion(move |t| match LlvmType::try_from(t).ok()? {
            LlvmType::Struct { name: None, packed, body: Some(b), .. } if !LlvmType::compatible(t) => {
                let body = b.iter().map(|e| Self::scalar(e, options)).collect::<Option<Vec<_>>>();
                Some(body.map(|b| vec![LlvmType::Struct { name: None, packed, body: Some(b), opaque: false }.into()]))
            }
            LlvmType::Struct { name: Some(n), packed, body: Some(b), opaque } if !LlvmType::compatible(t) => {
                let converted = alloc::format!("_Converted.{n}");
                let body = b
                    .iter()
                    .map(|e| match LlvmType::try_from(e) {
                        Ok(LlvmType::Struct { name: Some(m), body: None, packed, opaque }) if m == n => Some(LlvmType::Struct { name: Some(converted.clone()), packed, body: None, opaque }.into()),
                        _ => Self::scalar(e, options),
                    })
                    .collect::<Option<Vec<_>>>();
                Some(body.map(|b| vec![LlvmType::Struct { name: Some(converted.clone()), packed, body: Some(b), opaque }.into()]))
            }
            _ => None,
        });
        tc.conversion(move |t| match LlvmType::try_from(t).ok()? {
            LlvmType::Array(n, e) => Some(Self::scalar(&e, options).map(|e| vec![LlvmType::array(n, e)])),
            _ => None,
        });
        tc.conversion(move |t| match LlvmType::try_from(t).ok()? {
            LlvmType::Func { ret, params, vararg } => {
                let r = Self::scalar(&ret, options);
                let ps = params.iter().map(|p| Self::scalar(p, options)).collect::<Option<Vec<_>>>();
                Some(r.zip(ps).map(|(r, ps)| vec![LlvmType::Func { ret: r.into(), params: ps, vararg }.into()]))
            }
            _ => None,
        });
        tc.source(|rw, ty, inputs| Some(Self::cast(rw, ty, inputs)));
        tc.target(|rw, tys, inputs, _| (tys.len() == 1).then(|| vec![Self::cast(rw, &tys[0], inputs)]));
        tc.source(move |rw, ty, inputs| match ty {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_none() => {
                let packed = Self::pack_unranked(rw, options, inputs)?;
                Some(Self::cast(rw, ty, &[packed]))
            }
            _ => None,
        });
        tc.source(move |rw, ty, inputs| match ty {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some() => {
                let packed = Self::pack_ranked(rw, options, s, inputs)?;
                Some(Self::cast(rw, ty, &[packed]))
            }
            _ => None,
        });
        tc.target(move |rw, tys, inputs, original| {
            let original = original?;
            let [ty] = tys else { return None };
            let Type::Shaped(s) = original else { return None };
            if s.kind != ShapedKind::MemRef || Self::convert_memref(options, s).as_ref() != Some(ty) {
                return None;
            }
            let packed = if s.shape.is_some() { Self::pack_ranked(rw, options, s, inputs)? } else { Self::pack_unranked(rw, options, inputs)? };
            Some(vec![packed])
        });
        tc
    }

    pub fn convert_memref<'a>(options: LlvmOptions, s: &Shaped<'a>) -> Option<Type<'a>> {
        if s.shape.is_none() {
            return Self::scalar(&s.elem, options).map(|_| LlvmType::literal(vec![options.index(), LlvmType::ptr()]));
        }
        let ok = Self::scalar(&s.elem, options).is_some();
        options.descriptor_fields(s, ok, false).map(LlvmType::literal)
    }

    fn pack_ranked<'a, L: crate::Listener<'a> + ?Sized>(rw: &mut crate::Rewriter<'_, 'a, L>, options: LlvmOptions, s: &Shaped<'a>, inputs: &[crate::ValueId]) -> Option<crate::ValueId> {
        let desc = Self::convert_memref(options, s)?;
        let input_types = rw.body.types(inputs);
        if let [p] = inputs
            && matches!(LlvmType::try_from(&rw.body[*p].ty), Ok(LlvmType::Ptr(_)))
        {
            return rw.desc_from_static(options, s, desc, *p, *p);
        }
        let ok = Self::scalar(&s.elem, options).is_some();
        if Some(input_types) != options.descriptor_fields(s, ok, true) {
            return None;
        }
        let rank = s.shape.as_ref().map_or(0, Vec::len);
        Some(rw.pack_desc(desc, rank, inputs))
    }

    fn pack_unranked<'a, L: crate::Listener<'a> + ?Sized>(rw: &mut crate::Rewriter<'_, 'a, L>, options: LlvmOptions, inputs: &[crate::ValueId]) -> Option<crate::ValueId> {
        if rw.body.types(inputs) != vec![options.index(), LlvmType::ptr()] {
            return None;
        }
        Some(rw.pack_unranked(LlvmType::literal(vec![options.index(), LlvmType::ptr()]), inputs))
    }

    fn cast<'a, L: crate::Listener<'a> + ?Sized>(rw: &mut crate::Rewriter<'_, 'a, L>, ty: &Type<'a>, inputs: &[crate::ValueId]) -> crate::ValueId {
        let c = { let o_: &[ValueId] = inputs; rw.emit(builtin::UnrealizedConversionCast { inputs: o_[0..].to_vec(), input_types: rw.body.types(&o_[0..]), outputs: (core::slice::from_ref(ty)).to_vec(), ..Default::default() }) };
        rw.body[c].results[0]
    }

    fn scalar<'a>(t: &Type<'a>, options: LlvmOptions) -> Option<Type<'a>> {
        match t {
            Type::Index => Some(options.index()),
            Type::Integer { width, .. } => Some(Type::int(*width)),
            Type::Float(k) => Self::float(*k),
            t if LlvmType::compatible(t) => Some(t.clone()),
            Type::Shaped(s) if s.kind == ShapedKind::Vector => Self::vector(s, options),
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => Self::convert_memref(options, s),
            _ => None,
        }
    }

    fn float<'a>(k: FloatKind) -> Option<Type<'a>> {
        match k {
            FloatKind::BF16 | FloatKind::F16 | FloatKind::F32 | FloatKind::F64 | FloatKind::F80 | FloatKind::F128 => Some(Type::Float(k)),
            FloatKind::TF32 => None,
            k => Type::Float(k).bit_width().map(Type::int),
        }
    }

    fn vector<'a>(s: &Shaped<'a>, options: LlvmOptions) -> Option<Type<'a>> {
        let elem = Self::scalar(&s.elem, options)?;
        let shape = s.shape.as_ref()?;
        let vec1 = |d: Dim| Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(vec![d]), elem: elem.clone().into(), extras: Vec::new() }));
        let Some(last) = shape.last() else { return Some(vec1(Dim::Static(1))) };
        if shape[..shape.len() - 1].iter().any(|d| matches!(d, Dim::Scalable(_))) {
            return None;
        }
        let mut t = vec1(last.clone());
        for d in shape[..shape.len() - 1].iter().rev() {
            let Dim::Static(n) = d else { return None };
            t = LlvmType::array(*n as u64, t);
        }
        Some(t)
    }
}

const LLVM_FASTMATH: [&str; 7] = ["nnan", "ninf", "nsz", "arcp", "contract", "afn", "reassoc"];

pub fn llvm_fastmath<'a>(arith: Option<&Attribute<'_>>) -> Attribute<'a> {
    let names: Vec<&str> = match arith {
        Some(Attribute::Extended { ext, .. }) => {
            let body = ext.body.as_deref().unwrap_or("<none>");
            body.trim_start_matches('<').trim_end_matches('>').split(',').map(str::trim).collect()
        }
        _ => Vec::new(),
    };
    let all = names.contains(&"fast");
    let set: Vec<&str> = LLVM_FASTMATH.iter().copied().filter(|f| all || names.contains(f)).collect();
    let body = match set.len() {
        0 => String::from("<none>"),
        7 => String::from("<fast>"),
        _ => format!("<{}>", set.join(", ")),
    };
    Attribute::dialect("llvm.fastmath", &body)
}

pub fn llvm_overflow<'a>(arith: Option<&Attribute<'_>>) -> Attribute<'a> {
    let body = match arith {
        Some(Attribute::Extended { ext, .. }) => ext.body.as_deref().unwrap_or(""),
        _ => "",
    };
    let v = i64::from(body.contains("nsw")) | (i64::from(body.contains("nuw")) << 1);
    Attribute::i32(v)
}

pub fn llvm_target<'c>() -> ConversionTarget<'c> {
    let mut t = ConversionTarget::default();
    t.legal_dialect("llvm").op(mlirpass::op_key!(mlirformat::builtin::UnrealizedConversionCast), Action::Legal);
    t
}

/// The LLVM type converter's questions asked of a conversion rewriter.
pub trait LlvmTypes<'a> {
    fn extract(&mut self, agg: ValueId, pos: &[i64]) -> ValueId;
    fn insert_value(&mut self, agg: ValueId, v: ValueId, pos: &[i64]) -> ValueId;
    fn poison(&mut self, ty: Type<'a>) -> ValueId;
    fn llvm_constant(&mut self, value: Attribute<'a>, ty: Type<'a>) -> ValueId;
    fn unsupported_float(&self, t: &Type<'a>) -> bool;
    fn unsupported_fp_op(&self, op: OpId) -> bool;
}

impl<'a> LlvmTypes<'a> for crate::ConversionRewriter<'_, 'a, '_> {
    fn extract(&mut self, agg: ValueId, pos: &[i64]) -> ValueId {
        let mut ty = self.rw.body[agg].ty.clone();
        for p in pos {
            ty = match LlvmType::try_from(&ty) {
                Ok(LlvmType::Array(_, e)) => *e,
                Ok(LlvmType::Struct { body: Some(b), .. }) => b[*p as usize].clone(),
                _ => ty,
            };
        }
        self.emit(llvm::ExtractValueOp { container: agg, position: Attribute::dense_i64(pos), container_ty: self.ty(agg), res: ty, ..Default::default() })
    }

    fn insert_value(&mut self, agg: ValueId, v: ValueId, pos: &[i64]) -> ValueId {
        let ty = self.rw.body[agg].ty.clone();
        self.emit(llvm::InsertValueOp { container: agg, value: v, position: Attribute::dense_i64(pos), value_ty: self.ty(v), res: ty, ..Default::default() })
    }

    fn poison(&mut self, ty: Type<'a>) -> ValueId {
        self.emit(llvm::PoisonOp { res: ty, ..Default::default() })
    }

    fn llvm_constant(&mut self, value: Attribute<'a>, ty: Type<'a>) -> ValueId {
        self.emit(llvm::ConstantOp { value, res: ty, ..Default::default() })
    }

    fn unsupported_float(&self, t: &Type<'a>) -> bool {
        let e = t.element_type();
        if !matches!(e, Type::Float(_)) {
            return false;
        }
        self.type_converter().and_then(|tc| tc.convert(e)).is_none_or(|c| !matches!(c, Type::Float(_)))
    }

    fn unsupported_fp_op(&self, op: OpId) -> bool {
        let b = &*self.rw.body;
        b[op].operands().iter().chain(&b[op].results).any(|v| self.unsupported_float(&b[*v].ty))
    }


}

/// `llvm.call @callee(args)`, of `results`, with no other attributes
pub fn call_op<'a>(callee: &str, args: Vec<ValueId>, arg_tys: Vec<Type<'a>>, results: Vec<Type<'a>>) -> llvm::CallOp<'a> {
    llvm::CallOp { callee_operands: args, callee: Some(Attribute::SymbolRef(vec![mlirformat::Str::Owned(String::from(callee))])), op_bundle_sizes: Attribute::dense_i32::<i32>(&[]), callee_operands_ty: arg_tys, result: results, ..Default::default() }
}

/// An `llvm.func` named `name` of type `fty`, its body the region `body`
pub fn func_op<'a>(name: &str, fty: Type<'a>, body: crate::RegionId) -> llvm::LLVMFuncOp<'a> {
    llvm::LLVMFuncOp { sym_name: Attribute::str(name), function_type: Attribute::Type(fty), body, ..Default::default() }
}

/// llvm dialect values built with a conversion rewriter: constants, poison, inserts and extracts.
pub trait LlvmValues<'a> {
    fn module_of(&self, op: OpId) -> Option<OpId>;
    fn llvm_func(&mut self, module: OpId, name: &str, params: Vec<Type<'a>>, ret: Type<'a>, vararg: bool) -> Option<OpId>;
    fn llvm_call(&mut self, callee: &str, args: &[ValueId], results: &[Type<'a>]) -> OpId;
    fn unique_symbol(&self, module: OpId, base: &str, counter: &core::sync::atomic::AtomicU32) -> String;
    fn print_str_call(&mut self, module: OpId, symbol: &str, bytes: &[u8], runtime: &str, counter: &core::sync::atomic::AtomicU32) -> Option<()>;
}

impl<'a> LlvmValues<'a> for ConversionRewriter<'_, 'a, '_> {
    fn module_of(&self, op: OpId) -> Option<OpId> {
        let mut at = self.rw.body.parent_op(op);
        while let Some(o) = at {
            if self.rw.body.is_symbol_table(o) {
                return Some(o);
            }
            at = self.rw.body.parent_op(o);
        }
        None
    }

    fn llvm_func(&mut self, module: OpId, name: &str, params: Vec<Type<'a>>, ret: Type<'a>, vararg: bool) -> Option<OpId> {
        let fty: Type<'a> = LlvmType::Func { ret: ret.into(), params, vararg }.into();
        let same = |f: &crate::OpNode<'a>| f.typed::<llvm::LLVMFuncOp>().is_some_and(|f| f.function_type == Attribute::Type(fty.clone()));
        if let Some(f) = self.rw.body.find_symbol(module, name) {
            return same(&self.rw.body[f]).then_some(f);
        }
        if self.rw.body.outside_symbol(module, name).is_some_and(|f| !same(f)) {
            return None;
        }
        let saved = self.rw.ip;
        let block = self.rw.body.top_block(module);
        self.rw.set_start(block);
        let loc = self.rw.body[module].loc().clone();
        let body = self.rw.new_region();
        let f = self.rw.emit(func_op(name, fty, body));
        self.rw.body[f].set_loc(loc);
        self.rw.ip = saved;
        if module == self.rw.body.root {
            self.rw.body.declared(f);
        }
        Some(f)
    }

    fn llvm_call(&mut self, callee: &str, args: &[ValueId], results: &[Type<'a>]) -> OpId {
        let arg_tys = self.rw.body.types(args);
        self.rw.emit(call_op(callee, args.to_vec(), arg_tys, results.to_vec()))
    }

    fn unique_symbol(&self, module: OpId, base: &str, counter: &core::sync::atomic::AtomicU32) -> String {
        let mut name = String::from(base);
        while self.rw.body.lookup(module, &name).is_some() {
            name = format!("{base}_{}", counter.fetch_add(1, core::sync::atomic::Ordering::Relaxed));
        }
        name
    }

    fn print_str_call(&mut self, module: OpId, symbol: &str, bytes: &[u8], runtime: &str, counter: &core::sync::atomic::AtomicU32) -> Option<()> {
        let mut data: Vec<u8> = bytes.to_vec();
        data.push(0);
        let n = data.len();
        let arr = LlvmType::array(n as u64, Type::int(8));
        let tensor = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Tensor, shape: Some(vec![Dim::Static(n as i64)]), elem: Type::int(8).into(), extras: Vec::new() }));
        let value = mlirformat::Const { ty: tensor, values: data.iter().map(|b| mlirformat::Scalar::Int(mlirformat::ApInt::new(8, *b as i8 as i128))).collect(), elements: true };
        let name = self.unique_symbol(module, symbol, counter);
        let saved = self.rw.ip;
        let block = self.rw.body.top_block(module);
        self.rw.set_start(block);
        let loc = saved.and_then(|ip| ip.before).and_then(|o| self.rw.body[o].loc().clone());
        let init = self.rw.new_region();
        let g = self.rw.emit(llvm::GlobalOp {
            global_type: Attribute::Type(arr.clone()),
            constant: true,
            sym_name: Attribute::str(&name),
            linkage: Attribute::dialect("llvm.linkage", "<private>"),
            value: Some(value.into()),
            addr_space: Some(Attribute::i32(0)),
            initializer: init,
            ..Default::default()
        });
        self.rw.body[g].set_loc(loc);
        self.rw.ip = saved;
        let addr = self.emit(llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![mlirformat::Str::Owned(name)]), res: LlvmType::ptr(), ..Default::default() });
        let gep = self.emit(llvm::GEPOp { base: addr, raw_constant_indices: Attribute::DenseArray { ty: Type::int(32), values: vec![mlirformat::Str::Borrowed("0")].into() }, elem_type: Attribute::Type(arr), base_ty: self.ty(addr), res: LlvmType::ptr(), ..Default::default() });
        self.llvm_func(module, runtime, vec![LlvmType::ptr()], LlvmType::void(), false)?;
        self.llvm_call(runtime, &[gep], &[]);
        Some(())
    }
}

/// The sizes in `op`'s `operandSegmentSizes`, `None` when it has none. A typed op keeps them in
/// its operand groups: its generic form's properties carry them.
pub(crate) fn operand_segments(body: &crate::Body<'_>, op: OpId) -> Option<Vec<usize>> {
    let n = &body[op];
    let a = n.get("operandSegmentSizes").or_else(|| n.properties().into_iter().find(|a| a.name == "operandSegmentSizes").and_then(|a| a.value))?;
    match a {
        Attribute::DenseArray { values, .. } => Some(values.iter().map(|v| v.parse().unwrap_or(0)).collect()),
        _ => None,
    }
}
