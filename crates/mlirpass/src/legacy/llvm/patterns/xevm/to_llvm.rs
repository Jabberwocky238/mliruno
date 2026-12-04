use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::{llvm, xevm};

use mlirformat::llvm::{AllocaOp, BitcastOp, InsertElementOp, LoadOp, StoreOp, UndefOp};
use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, Dim, FloatKind, NamedAttr, Shaped, ShapedKind, Type};

use core::sync::atomic::{AtomicU32, Ordering};

use crate::patterns;
use crate::{ConversionRewriter, OpId, ValueId};
use crate::prelude::*;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoadCacheControl {
    UseDefault,
    L1ucL2ucL3uc,
    L1ucL2ucL3c,
    L1ucL2cL3uc,
    L1ucL2cL3c,
    L1cL2ucL3uc,
    L1cL2ucL3c,
    L1cL2cL3uc,
    L1cL2cL3c,
    L1sL2ucL3uc,
    L1sL2ucL3c,
    L1sL2cL3uc,
    L1sL2cL3c,
    InvalidateRead,
}

impl LoadCacheControl {
    const NAMES: [(&'static str, Self); 14] = [
        ("Use_Default", Self::UseDefault),
        ("L1uc_L2uc_L3uc", Self::L1ucL2ucL3uc),
        ("L1uc_L2uc_L3c", Self::L1ucL2ucL3c),
        ("L1uc_L2c_L3uc", Self::L1ucL2cL3uc),
        ("L1uc_L2c_L3c", Self::L1ucL2cL3c),
        ("L1c_L2uc_L3uc", Self::L1cL2ucL3uc),
        ("L1c_L2uc_L3c", Self::L1cL2ucL3c),
        ("L1c_L2c_L3uc", Self::L1cL2cL3uc),
        ("L1c_L2c_L3c", Self::L1cL2cL3c),
        ("L1s_L2uc_L3uc", Self::L1sL2ucL3uc),
        ("L1s_L2uc_L3c", Self::L1sL2ucL3c),
        ("L1s_L2c_L3uc", Self::L1sL2cL3uc),
        ("L1s_L2c_L3c", Self::L1sL2cL3c),
        ("ir", Self::InvalidateRead),
    ];

    fn l1(self) -> i32 {
        use LoadCacheControl::*;
        match self {
            UseDefault => -1,
            L1ucL2ucL3uc | L1ucL2ucL3c | L1ucL2cL3uc | L1ucL2cL3c => 0,
            L1cL2ucL3uc | L1cL2ucL3c | L1cL2cL3uc | L1cL2cL3c => 1,
            L1sL2ucL3uc | L1sL2ucL3c | L1sL2cL3uc | L1sL2cL3c => 2,
            InvalidateRead => 3,
        }
    }

    fn l3(self) -> i32 {
        use LoadCacheControl::*;
        match self {
            UseDefault => -1,
            L1ucL2ucL3uc | L1ucL2cL3uc | L1cL2ucL3uc | L1cL2cL3uc | L1sL2ucL3uc | L1sL2cL3uc => 0,
            L1ucL2ucL3c | L1ucL2cL3c | L1cL2ucL3c | L1cL2cL3c | L1sL2ucL3c | L1sL2cL3c => 1,
            InvalidateRead => 3,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoreCacheControl {
    UseDefault,
    L1ucL2ucL3uc,
    L1ucL2ucL3wb,
    L1ucL2wbL3uc,
    L1ucL2wbL3wb,
    L1wtL2ucL3uc,
    L1wtL2ucL3wb,
    L1wtL2wbL3uc,
    L1wtL2wbL3wb,
    L1sL2ucL3uc,
    L1sL2ucL3wb,
    L1sL2wbL3uc,
    L1sL2wbL3wb,
    L1wbL2ucL3uc,
    L1wbL2wbL3uc,
    L1wbL2ucL3wb,
}

impl StoreCacheControl {
    const NAMES: [(&'static str, Self); 16] = [
        ("Use_Default", Self::UseDefault),
        ("L1uc_L2uc_L3uc", Self::L1ucL2ucL3uc),
        ("L1uc_L2uc_L3wb", Self::L1ucL2ucL3wb),
        ("L1uc_L2wb_L3uc", Self::L1ucL2wbL3uc),
        ("L1uc_L2wb_L3wb", Self::L1ucL2wbL3wb),
        ("L1wt_L2uc_L3uc", Self::L1wtL2ucL3uc),
        ("L1wt_L2uc_L3wb", Self::L1wtL2ucL3wb),
        ("L1wt_L2wb_L3uc", Self::L1wtL2wbL3uc),
        ("L1wt_L2wb_L3wb", Self::L1wtL2wbL3wb),
        ("L1s_L2uc_L3uc", Self::L1sL2ucL3uc),
        ("L1s_L2uc_L3wb", Self::L1sL2ucL3wb),
        ("L1s_L2wb_L3uc", Self::L1sL2wbL3uc),
        ("L1s_L2wb_L3wb", Self::L1sL2wbL3wb),
        ("L1wb_L2uc_L3uc", Self::L1wbL2ucL3uc),
        ("L1wb_L2wb_L3uc", Self::L1wbL2wbL3uc),
        ("L1wb_L2uc_L3wb", Self::L1wbL2ucL3wb),
    ];

    fn l1(self) -> i32 {
        use StoreCacheControl::*;
        match self {
            UseDefault => -1,
            L1ucL2ucL3uc | L1ucL2ucL3wb | L1ucL2wbL3uc | L1ucL2wbL3wb => 0,
            L1wtL2ucL3uc | L1wtL2ucL3wb | L1wtL2wbL3uc | L1wtL2wbL3wb => 1,
            L1wbL2ucL3uc | L1wbL2wbL3uc | L1wbL2ucL3wb => 2,
            L1sL2ucL3uc | L1sL2ucL3wb | L1sL2wbL3uc | L1sL2wbL3wb => 3,
        }
    }

    fn l3(self) -> i32 {
        use StoreCacheControl::*;
        match self {
            UseDefault => -1,
            L1ucL2ucL3uc | L1ucL2wbL3uc | L1wtL2ucL3uc | L1wtL2wbL3uc | L1sL2ucL3uc | L1sL2wbL3uc | L1wbL2ucL3uc | L1wbL2wbL3uc => 0,
            L1ucL2ucL3wb | L1ucL2wbL3wb | L1wtL2ucL3wb | L1wtL2wbL3wb | L1sL2ucL3wb | L1sL2wbL3wb | L1wbL2ucL3wb => 2,
        }
    }
}

impl From<LoadCacheControl> for Attribute<'static> {
    fn from(c: LoadCacheControl) -> Self {
        let name = LoadCacheControl::NAMES.iter().find(|(_, v)| *v == c).map_or("", |(n, _)| n);
        Attribute::dialect_with("xevm.load_cache_control", name)
    }
}

impl From<StoreCacheControl> for Attribute<'static> {
    fn from(c: StoreCacheControl) -> Self {
        let name = StoreCacheControl::NAMES.iter().find(|(_, v)| *v == c).map_or("", |(n, _)| n);
        Attribute::dialect_with("xevm.store_cache_control", name)
    }
}

fn case_of<T: Copy>(a: &Attribute<'_>, names: &[(&'static str, T)]) -> Option<T> {
    let Attribute::Extended { ext, .. } = a else { return None };
    let body = ext.inner()?.trim();
    names.iter().find(|(n, _)| *n == body).map(|(_, v)| *v)
}

impl TryFrom<&Attribute<'_>> for LoadCacheControl {
    type Error = ();
    fn try_from(a: &Attribute<'_>) -> Result<Self, ()> {
        case_of(a, &Self::NAMES).ok_or(())
    }
}

impl TryFrom<&Attribute<'_>> for StoreCacheControl {
    type Error = ();
    fn try_from(a: &Attribute<'_>) -> Result<Self, ()> {
        case_of(a, &Self::NAMES).ok_or(())
    }
}

#[derive(Clone, Copy)]
enum CacheControl {
    Load(LoadCacheControl),
    Store(StoreCacheControl),
}

impl CacheControl {
    fn payloads(self) -> Vec<String> {
        const LOAD_KEY: i32 = 6442;
        const STORE_KEY: i32 = 6443;
        let (key, l1, l3) = match self {
            CacheControl::Load(c) => (LOAD_KEY, c.l1(), c.l3()),
            CacheControl::Store(c) => (STORE_KEY, c.l1(), c.l3()),
        };
        if l1 == -1 && l3 == -1 {
            return Vec::new();
        }
        let (a, b) = (format!("{{{key}:\"0,{l1}\"}}"), format!("{{{key}:\"1,{l3}\"}}"));
        if a == b { vec![a] } else { vec![a, b] }
    }

    fn of(a: Option<&Attribute<'_>>, store: bool) -> Option<Self> {
        let a = a?;
        if store { StoreCacheControl::try_from(a).ok().map(CacheControl::Store) } else { LoadCacheControl::try_from(a).ok().map(CacheControl::Load) }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ElemType {
    Bf16,
    F16,
    S8,
    U8,
    S4,
    U4,
    Tf32,
    F32,
    S32,
    E2m1,
    Bf8,
    F8,
}

impl ElemType {
    const NAMES: [(&'static str, Self); 12] = [
        ("bf16", Self::Bf16),
        ("f16", Self::F16),
        ("s8", Self::S8),
        ("u8", Self::U8),
        ("s4", Self::S4),
        ("u4", Self::U4),
        ("tf32", Self::Tf32),
        ("f32", Self::F32),
        ("s32", Self::S32),
        ("e2m1", Self::E2m1),
        ("bf8", Self::Bf8),
        ("f8", Self::F8),
    ];

    fn builtin(self) -> &'static str {
        match self {
            ElemType::Bf8 => "bf8",
            ElemType::F8 => "hf8",
            ElemType::Bf16 => "bf",
            ElemType::F16 => "hf",
            ElemType::F32 => "f",
            t => t.name(),
        }
    }

    fn of_etype(a: &Attribute<'_>) -> Option<Self> {
        let Attribute::Extended { ext, .. } = a else { return None };
        let case = ext.body.as_deref()?.strip_suffix('>')?.rsplit('=').next()?.trim();
        Self::NAMES.iter().find(|(n, _)| *n == case).map(|(_, t)| *t)
    }

    fn name(self) -> &'static str {
        Self::NAMES.iter().find(|(_, v)| *v == self).map_or("", |(n, _)| n)
    }

    fn per_dword(self) -> Option<i32> {
        match self {
            ElemType::Tf32 | ElemType::F32 => Some(1),
            ElemType::Bf16 | ElemType::F16 => Some(2),
            ElemType::U8 | ElemType::S8 | ElemType::Bf8 | ElemType::F8 => Some(4),
            ElemType::E2m1 | ElemType::U4 | ElemType::S4 => Some(8),
            ElemType::S32 => None,
        }
    }

    fn mma(a: &Attribute<'_>) -> Option<[Self; 4]> {
        let Attribute::Extended { ext, .. } = a else { return None };
        let body = ext.inner()?;
        let get = |key: &str| {
            body.split(',').find_map(|kv| {
                let (k, v) = kv.split_once('=')?;
                (k.trim() == key).then(|| Self::NAMES.iter().find(|(n, _)| *n == v.trim()).map(|(_, t)| *t)).flatten()
            })
        };
        Some([get("d")?, get("a")?, get("b")?, get("c")?])
    }
}

#[derive(Clone, Copy)]
enum MemScope {
    Lane,
    Subgroup,
    Workgroup,
    Cluster,
    Device,
    System,
}

impl MemScope {
    const NAMES: [(&'static str, Self); 6] = [("lane", Self::Lane), ("subgroup", Self::Subgroup), ("workgroup", Self::Workgroup), ("cluster", Self::Cluster), ("device", Self::Device), ("system", Self::System)];

    fn opencl(self) -> Option<i32> {
        match self {
            MemScope::Workgroup => Some(1),
            MemScope::Device => Some(2),
            MemScope::Lane | MemScope::Subgroup | MemScope::Cluster | MemScope::System => None,
        }
    }
}

#[derive(Clone, Copy)]
enum AddrSpace {
    Private,
    Global,
    Constant,
    Shared,
    Generic,
}

impl AddrSpace {
    const NAMES: [(&'static str, Self); 5] = [("private", Self::Private), ("global", Self::Global), ("constant", Self::Constant), ("shared", Self::Shared), ("generic", Self::Generic)];

    fn fence_flags(self) -> Option<i32> {
        match self {
            AddrSpace::Shared => Some(1),
            AddrSpace::Global => Some(2),
            AddrSpace::Private | AddrSpace::Constant | AddrSpace::Generic => None,
        }
    }
}

#[derive(Clone, Copy)]
enum Memory {
    None,
    ArgRead,
}

impl From<Memory> for Attribute<'static> {
    fn from(m: Memory) -> Self {
        let arg = match m {
            Memory::None => "none",
            Memory::ArgRead => "read",
        };
        Attribute::dialect_with("llvm.memory_effects", format_args!("other = none, argMem = {arg}, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none"))
    }
}

#[derive(Clone, Copy)]
struct FnAttrs {
    convergent: bool,
    will_return: bool,
    memory: Option<Memory>,
}

impl FnAttrs {
    const NO_UNWIND: FnAttrs = FnAttrs { convergent: false, will_return: false, memory: None };
    const WILL_RETURN: FnAttrs = FnAttrs { convergent: false, will_return: true, memory: None };
    const CONVERGENT: FnAttrs = FnAttrs { convergent: true, will_return: true, memory: None };

    fn with(self, memory: Memory) -> Self {
        FnAttrs { memory: Some(memory), ..self }
    }
}

fn mangled(t: &Type<'_>, unsigned: bool) -> String {
    match t {
        Type::Shaped(s) if let Shaped { kind: ShapedKind::Vector, shape: Some(dims), elem, .. } = &**s => {
            let n: i64 = dims.iter().map(|d| if let Dim::Static(n) = d { *n } else { 0 }).product();
            format!("Dv{n}_{}", mangled(elem, unsigned))
        }
        Type::Float(FloatKind::F16) => String::from("Dh"),
        Type::Float(FloatKind::F32) => String::from("f"),
        Type::Float(FloatKind::F64) => String::from("d"),
        Type::Integer { width, .. } => String::from(match (width, unsigned) {
            (8, true) => "h",
            (8, false) => "c",
            (16, true) => "t",
            (16, false) => "s",
            (32, true) => "j",
            (32, false) => "i",
            (64, true) => "m",
            _ => "l",
        }),
        _ => String::new(),
    }
}

fn mangle(name: &str, types: &[Type<'_>], unsigned: &[bool]) -> String {
    let mut s = format!("_Z{}{name}", name.len());
    let mut seen: Vec<&Type<'_>> = Vec::new();
    for (i, t) in types.iter().enumerate() {
        if let Some(k) = seen.iter().position(|u| *u == t) {
            s.push('S');
            if k > 0 {
                s.push_str(&format!("{}", k - 1));
            }
            s.push('_');
        } else {
            if !matches!(t, Type::Integer { .. } | Type::Float(_)) {
                seen.push(t);
            }
            s.push_str(&mangled(t, unsigned.get(i).copied().unwrap_or(false)));
        }
    }
    s
}

fn int(a: &Attribute<'_>) -> Option<i64> {
    match a {
        Attribute::Int { lit, .. } => lit.parse().ok(),
        Attribute::Bool(b) => Some(i64::from(*b)),
        _ => None,
    }
}

fn vector<'a>(t: &Type<'a>) -> Option<(Type<'a>, i64)> {
    let Some(Shaped { kind: ShapedKind::Vector, shape: Some(dims), elem, .. }) = t.shaped() else { return None };
    let n = dims.iter().map(|d| if let Dim::Static(n) = d { *n } else { 0 }).product();
    Some(((**elem).clone(), n))
}

fn vector_of<'a>(n: i64, elem: Type<'a>) -> Type<'a> {
    Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(vec![Dim::Static(n)]), elem: elem.into(), extras: Vec::new() }))
}

struct DeviceFn<'s, 'a> {
    name: &'s str,
    ret: Type<'a>,
    params: Vec<Type<'a>>,
    param_attrs: &'s [(usize, &'static str)],
    attrs: FnAttrs,
}

impl<'a> DeviceFn<'_, 'a> {
    fn call(&self, cr: &mut Cr<'_, 'a, '_>, op: OpId, args: &[ValueId]) -> Option<OpId> {
        let module = cr.module_of(op)?;
        let f = cr.llvm_func(module, self.name, self.params.clone(), self.ret.clone(), false)?;
        let mut fn_attrs: Vec<(&'static str, Attribute<'a>)> = vec![("CConv", Attribute::dialect("llvm.cconv", "<spir_funccc>"))];
        if self.attrs.convergent {
            fn_attrs.push(("convergent", Attribute::Unit));
        }
        fn_attrs.push(("no_unwind", Attribute::Unit));
        if self.attrs.will_return {
            fn_attrs.push(("will_return", Attribute::Unit));
        }
        if let Some(m) = self.attrs.memory {
            fn_attrs.push(("memory_effects", m.into()));
        }
        if !self.param_attrs.is_empty() {
            let dicts = (0..self.params.len())
                .map(|i| {
                    let mut names: Vec<&str> = self.param_attrs.iter().filter(|(k, _)| *k == i).map(|(_, n)| *n).collect();
                    names.sort_unstable();
                    names.dedup();
                    Attribute::Dict(names.into_iter().map(|n| NamedAttr { name: mlirformat::Str::Borrowed(n), value: None }).collect())
                })
                .collect();
            fn_attrs.push(("arg_attrs", Attribute::Array(dicts)));
        }
        cr.modify(f, |b| {
            for (n, a) in &fn_attrs {
                b[f].set(n, a.clone());
            }
        });
        let results: Vec<Type<'a>> = if matches!(LlvmType::try_from(&self.ret), Ok(LlvmType::Void)) { Vec::new() } else { vec![self.ret.clone()] };
        let call = cr.llvm_call(self.name, args, &results);
        let fty: Type<'a> = LlvmType::Func { ret: self.ret.clone().into(), params: self.params.clone(), vararg: false }.into();
        let mut call_attrs = fn_attrs;
        call_attrs.push(("function_type", Attribute::Type(fty)));
        call_attrs.push(("linkage", Attribute::dialect("llvm.linkage", "<external>")));
        call_attrs.push(("sym_name", Attribute::str(self.name)));
        call_attrs.push(("visibility_", Attribute::i64(0)));
        cr.modify(call, |b| {
            for (n, a) in call_attrs {
                b[call].set(n, a);
            }
        });
        Some(call)
    }
}

const SIXTEEN: i64 = 16;


const SHARED_SPACE: u32 = 3;

const GLOBAL_SPACE: u32 = 1;

pub struct XevmToLlvm;

#[derive(Clone, Copy)]
pub struct XevmOptions<'c> {
    pub names: &'c AtomicU32,
    pub allocas: &'c AtomicU32,
}

impl XevmToLlvm {
    pub fn target(target: &mut crate::ConversionTarget<'_>) {
        target.dialect(
            "llvm",
            crate::Action::Dynamic(alloc::boxed::Box::new(|b: &crate::Body<'_>, o: OpId| {
                if b[o].typed::<llvm::AllocaOp>().is_some() {
                    return Some(!matches!(LlvmType::try_from(&b[b[o].results[0]].ty), Ok(LlvmType::Ptr(SHARED_SPACE))));
                }
                Some(b[o].get("cache_control").is_none())
            })),
        );
        target.illegal_dialect("xevm");
    }
}

#[patterns(options = XevmOptions<'p>)]
impl XevmToLlvm {
    fn constant(cr: &mut Cr<'_, '_, '_>, v: i64, ty: Type<'static>) -> ValueId {
        cr.llvm_constant(Attribute::of_int(i128::from(v), ty.clone()), ty)
    }

    fn metadata_string<'a>(cr: &mut Cr<'_, 'a, '_>, module: OpId, text: &str, hint: &str, o: XevmOptions<'_>) -> Option<ValueId> {
        let mut bytes = text.as_bytes().to_vec();
        bytes.push(0);
        let lit = crate::escape(&bytes);
        let as1: Type<'a> = LlvmType::Ptr(GLOBAL_SPACE).into();
        let block = *cr.rw.body[*cr.rw.body[module].regions().first()?].blocks.first()?;
        let b = &*cr.rw.body;
        let existing = b.block_ops(block).into_iter().filter_map(|g| b[g].typed::<llvm::GlobalOp>()).find(|g| {
            matches!(&g.section, Some(Attribute::Str { lit, .. }) if lit == "llvm.metadata")
                && matches!(&g.value, Some(Attribute::Str { lit: l, .. }) if *l == lit)
        });
        let name = match existing {
            Some(g) => match &g.sym_name {
                Attribute::Str { lit, .. } => String::from(&**lit),
                _ => return None,
            },
            None => {
                let name = format!("{hint}.{}", o.names.fetch_add(1, Ordering::Relaxed));
                let saved = cr.rw.ip;
                cr.rw.set_start(block);
                let initializer = cr.rw.new_region();
                cr.rw.emit(llvm::GlobalOp {
                    addr_space: Some(Attribute::i32(GLOBAL_SPACE.into())),
                    alignment: Some(Attribute::i64(1)),
                    constant: true,
                    global_type: Attribute::Type(LlvmType::array(bytes.len() as u64, Type::int(8))),
                    linkage: Attribute::dialect("llvm.linkage", "<private>"),
                    section: Some(Attribute::str("llvm.metadata")),
                    sym_name: Attribute::str(&name),
                    unnamed_addr: Some(llvm::UnnamedAddr::UnnamedAddr),
                    value: Some(Attribute::Str { lit: lit.into(), ty: None }),
                    initializer,
                    ..Default::default()
                });
                cr.rw.ip = saved;
                name
            }
        };
        Some(cr.emit(llvm::AddressOfOp { global_name: Self::symbol(&name), res: as1, ..Default::default() }))
    }

    fn builtin<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, name: &str, ret: Type<'a>, args: &[ValueId]) -> Option<ValueId> {
        let params = args.iter().map(|a| cr.rw.body[*a].ty.clone()).collect();
        let c = DeviceFn { name, ret, params, param_attrs: &[], attrs: FnAttrs::CONVERGENT.with(Memory::None) }.call(cr, op, args)?;
        Some(cr.rw.body[c].results[0])
    }

    fn pack<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, packed: Type<'a>) -> ValueId {
        let ty = cr.rw.body[v].ty.clone();
        let Some((elem, n)) = vector(&ty) else { return v };
        let bits = |t: &Type<'_>| t.bit_width().unwrap_or(32);
        let new = vector_of(n * i64::from(bits(&elem)) / i64::from(bits(&packed)), packed);
        if new == ty { v } else { cr.emit(BitcastOp { arg: v, arg_ty: ty, res: new, ..Default::default() }) }
    }

    fn symbol<'a>(name: &str) -> Attribute<'a> {
        let bare = name.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.'));
        let text = if bare { String::from(name) } else { format!("\"{name}\"") };
        Attribute::SymbolRef(vec![text.into()])
    }

    fn annotate(cr: &mut Cr<'_, '_, '_>, op: OpId, ptr: ValueId, cc: Option<CacheControl>, o: XevmOptions<'_>) -> Option<ValueId> {
        let payloads = cc.map(CacheControl::payloads).unwrap_or_default();
        if payloads.is_empty() {
            return Some(ptr);
        }
        let module = cr.module_of(op)?;
        let pt = cr.rw.body[ptr].ty.clone();
        let file = Self::metadata_string(cr, module, "", ".str.file", o)?;
        let line = Self::constant(cr, 0, Type::int(32));
        let null = cr.emit(llvm::ZeroOp { res: LlvmType::Ptr(GLOBAL_SPACE).into(), ..Default::default() });
        let mut cur = ptr;
        for p in payloads {
            let ann = Self::metadata_string(cr, module, &p, ".str.cachecontrol", o)?;
            cur = cr.emit(llvm::PtrAnnotation { ptr: cur, annotation: ann, file_name: file, line, attr: null, annotation_ty: cr.ty(ann), line_ty: Type::int(32), res: pt.clone(), ..Default::default() });
        }
        Some(cur)
    }

    #[convert(xevm::BlockLoad2dOp)]
    fn block_load2d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: XevmOptions<'_>, l: xevm::BlockLoad2dOp<'a>) -> bool {
        let tile = Tile2d { load: true, store: false, bits: &l.elem_size_in_bits, width: &l.tile_width, height: &l.tile_height, v_blocks: Some(&l.v_blocks), transpose: Some(&l.transpose), pack: Some(&l.pack_register), cache: l.cache_control.as_ref() };
        Self::block2d(cr, op, o, &tile)
    }

    #[convert(xevm::BlockStore2dOp)]
    fn block_store2d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: XevmOptions<'_>, s: xevm::BlockStore2dOp<'a>) -> bool {
        let tile = Tile2d { load: false, store: true, bits: &s.elem_size_in_bits, width: &s.tile_width, height: &s.tile_height, v_blocks: None, transpose: None, pack: None, cache: s.cache_control.as_ref() };
        Self::block2d(cr, op, o, &tile)
    }

    #[convert(xevm::BlockPrefetch2dOp)]
    fn block_prefetch2d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: XevmOptions<'_>, p: xevm::BlockPrefetch2dOp<'a>) -> bool {
        let tile = Tile2d { load: false, store: false, bits: &p.elem_size_in_bits, width: &p.tile_width, height: &p.tile_height, v_blocks: Some(&p.v_blocks), transpose: None, pack: None, cache: p.cache_control.as_ref() };
        Self::block2d(cr, op, o, &tile)
    }

    fn block2d(cr: &mut Cr<'_, '_, '_>, op: OpId, o: XevmOptions<'_>, tile: &Tile2d<'_, '_>) -> bool {
        let operands = cr.rw.body[op].operands().to_vec();
        let (load, store) = (tile.load, tile.store);
        let flag = |a: Option<&Attribute<'_>>| a.and_then(int).unwrap_or(0) != 0;
        let (Some(bits), Some(tw), Some(th)) = (int(tile.bits), int(tile.width), int(tile.height)) else { return false };
        let v_blocks = if store { 1 } else { tile.v_blocks.and_then(int).unwrap_or(1) };
        let (transpose, pack) = (flag(tile.transpose), flag(tile.pack));
        let cc = CacheControl::of(tile.cache, store);
        let vec_ty = if load { Some(cr.rw.body[cr.rw.body[op].results[0]].ty.clone()) } else if store { Some(cr.rw.body[operands[6]].ty.clone()) } else { None };
        let i32t = Type::int(32);
        let v2 = vector_of(2, i32t.clone());
        let undef = cr.emit(UndefOp::new(v2.clone()));
        let zero = Self::constant(cr, 0, i32t.clone());
        let one = Self::constant(cr, 1, i32t.clone());
        let c0 = cr.emit(InsertElementOp::new(undef.into(), operands[4].into(), zero.into(), i32t.clone(), i32t.clone(), v2.clone()));
        let coord = cr.emit(InsertElementOp::new(c0.into(), operands[5].into(), one.into(), i32t.clone(), i32t.clone(), v2.clone()));
        let Some(ptr) = Self::annotate(cr, op, operands[0], cc, o) else { return false };
        let mut args = vec![ptr, operands[1], operands[2], operands[3], coord];
        let (mut fname, mut width_id) = (String::from("intel_sub_group_2d_block_"), String::new());
        let mut fattrs = FnAttrs::WILL_RETURN;
        let param_attrs: &[(usize, &'static str)];
        let mut dst = None;
        match vec_ty.as_ref().and_then(vector) {
            None => {
                fname.push_str("prefetch");
                param_attrs = &[(0, "llvm.nonnull")];
                fattrs = FnAttrs::NO_UNWIND.with(Memory::ArgRead);
            }
            Some((elem, n)) => {
                let (elem, n) = if bits == 8 && tw == 32 { (Type::int(16), n / 2) } else { (elem, n) };
                let count = Self::constant(cr, n, i32t.clone());
                let ptr = cr.emit(AllocaOp::new(count.into(), None, Attribute::Type(elem.clone()), false, i32t.clone(), LlvmType::ptr()));
                args.push(ptr);
                if load {
                    fname.push_str("read");
                    width_id = mangled(&elem, true);
                    if pack {
                        fname.push_str("_transform");
                    } else if transpose {
                        fname.push_str("_transpose");
                    }
                    dst = Some(ptr);
                    param_attrs = &[(0, "llvm.nonnull"), (0, "llvm.readonly"), (5, "llvm.nonnull"), (5, "llvm.writeonly")];
                } else {
                    fname.push_str("write");
                    let ew = match &elem {
                        Type::Integer { width, .. } => *width,
                        Type::Float(FloatKind::F16 | FloatKind::BF16) => 16,
                        Type::Float(FloatKind::F32) => 32,
                        _ => 8,
                    };
                    width_id = String::from(match ew {
                        32 => "j",
                        16 => "t",
                        _ => "h",
                    });
                    let vt = vec_ty.clone().unwrap_or(Type::NoneType);
                    cr.rw.emit(StoreOp::new(operands[6].into(), ptr.into(), None, false, false, false, None, None, None, None, None, None, vt, LlvmType::ptr()));
                    param_attrs = &[(0, "llvm.nonnull"), (0, "llvm.writeonly"), (5, "llvm.nonnull"), (5, "llvm.readonly")];
                }
            }
        }
        let fname = format!("{fname}_{bits}b_{th}r{tw}x{v_blocks}c");
        let p = if dst.is_some() || store { "P" } else { "" };
        let mangled_name = format!("_Z{}{fname}PU3AS1viiiDv2_i{p}{width_id}", fname.len());
        let params: Vec<Type<'_>> = args.iter().map(|a| cr.rw.body[*a].ty.clone()).collect();
        let f = DeviceFn { name: &mangled_name, ret: LlvmType::void(), params, param_attrs, attrs: fattrs };
        if f.call(cr, op, &args).is_none() {
            return false;
        }
        match (dst, vec_ty) {
            (Some(ptr), Some(vt)) => {
                let v = cr.emit(LoadOp::new(ptr.into(), None, false, false, false, false, None, None, None, None, None, None, None, LlvmType::ptr(), vt));
                cr.replace(op, vec![vec![v]]);
            }
            _ => cr.erase(op),
        }
        true
    }

    #[convert(xevm::BlockLoadOp)]
    fn block_load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: XevmOptions<'_>, l: xevm::BlockLoadOp<'a>) -> bool {
        Self::block1d(cr, op, o, false, l.cache_control.as_ref())
    }

    #[convert(xevm::BlockStoreOp)]
    fn block_store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: XevmOptions<'_>, s: xevm::BlockStoreOp<'a>) -> bool {
        Self::block1d(cr, op, o, true, s.cache_control.as_ref())
    }

    fn block1d(cr: &mut Cr<'_, '_, '_>, op: OpId, o: XevmOptions<'_>, store: bool, cache: Option<&Attribute<'_>>) -> bool {
        let operands = cr.rw.body[op].operands().to_vec();
        let ptr_ty = cr.rw.body[operands[0]].ty.clone();
        let Ok(LlvmType::Ptr(space)) = LlvmType::try_from(&ptr_ty) else { return false };
        let val_ty = if store { cr.rw.body[operands[1]].ty.clone() } else { cr.rw.body[cr.rw.body[op].results[0]].ty.clone() };
        let (elem, n) = vector(&val_ty).map_or((val_ty.clone(), None), |(e, n)| (e, Some(n)));
        let mut fname = format!("intel_sub_group_block_{}_u{}", if store { "write" } else { "read" }, mangled(&elem, false));
        if let Some(n) = n {
            fname.push_str(&format!("{n}"));
        }
        let mut name = format!("_Z{}{fname}PU3AS{space}{}", fname.len(), mangled(&elem, true));
        if store {
            name.push_str(&mangled(&val_ty, true));
        }
        let Some(ptr) = Self::annotate(cr, op, operands[0], CacheControl::of(cache, store), o) else { return false };
        let (args, params, ret) = if store { (vec![ptr, operands[1]], vec![ptr_ty, val_ty], LlvmType::void()) } else { (vec![ptr], vec![ptr_ty], val_ty) };
        let f = DeviceFn { name: &name, ret, params, param_attrs: &[], attrs: FnAttrs::WILL_RETURN };
        let Some(call) = f.call(cr, op, &args) else { return false };
        if store {
            cr.erase(op);
        } else {
            let v = cr.rw.body[call].results[0];
            cr.replace(op, vec![vec![v]]);
        }
        true
    }

    #[convert(xevm::MMAOp)]
    fn mma<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: XevmOptions<'_>, mma: xevm::MMAOp<'a>) -> bool {
        let operands = cr.rw.body[op].operands().to_vec();
        let [a, b, c] = operands[..] else { return false };
        let Some([d_ty, a_ty, b_ty, c_ty]) = ElemType::mma(&mma.types) else { return false };
        if c_ty != d_ty || !matches!(c_ty, ElemType::S32 | ElemType::F32 | ElemType::F16 | ElemType::Bf16) || matches!(a_ty, ElemType::S32 | ElemType::F32) || matches!(b_ty, ElemType::S32 | ElemType::F32) {
            return false;
        }
        let Some(per_dword) = a_ty.per_dword() else { return false };
        let packed = |t: ElemType, bits: u32| if t == ElemType::Tf32 { Type::Float(FloatKind::F32) } else { Type::int(bits) };
        let cast = |cr: &mut Cr<'_, 'a, '_>, v: ValueId, to: Type<'a>| -> ValueId {
            let ty = cr.rw.body[v].ty.clone();
            let Some((elem, n)) = vector(&ty) else { return v };
            let bits = |t: &Type<'_>| match t {
                Type::Integer { width, .. } => *width,
                Type::Float(FloatKind::F16 | FloatKind::BF16) => 16,
                Type::Float(FloatKind::F64) => 64,
                _ => 32,
            };
            let new = vector_of(n * i64::from(bits(&elem)) / i64::from(bits(&to)), to);
            if new == ty { v } else { cr.emit(BitcastOp { arg: v, arg_ty: ty, res: new, ..Default::default() }) }
        };
        let a = cast(cr, a, packed(a_ty, 16));
        let b = cast(cr, b, packed(b_ty, 32));
        let c_orig = cr.rw.body[c].ty.clone();
        let Some((c_elem, c_n)) = vector(&c_orig) else { return false };
        let c_new = if c_elem == Type::Float(FloatKind::BF16) { vector_of(c_n, Type::int(16)) } else { c_orig.clone() };
        let c = if c_new != c_orig { cr.emit(BitcastOp { arg: c, arg_ty: c_orig.clone(), res: c_new.clone(), ..Default::default() }) } else { c };
        let fname = format!("intel_sub_group_{}_{}_matrix_mad_k{}", a_ty.name(), b_ty.name(), 8 * per_dword);
        let params: Vec<Type<'_>> = [a, b, c].iter().map(|v| cr.rw.body[*v].ty.clone()).collect();
        let name = mangle(&fname, &params, &[]);
        let f = DeviceFn { name: &name, ret: c_new.clone(), params, param_attrs: &[], attrs: FnAttrs::CONVERGENT.with(Memory::None) };
        let Some(call) = f.call(cr, op, &[a, b, c]) else { return false };
        let mut r = cr.rw.body[call].results[0];
        if c_new != c_orig {
            r = cr.emit(BitcastOp { arg: r, arg_ty: c_new, res: c_orig, ..Default::default() });
        }
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(xevm::PrefetchOp)]
    fn prefetch<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], o: XevmOptions<'_>, prefetch: xevm::PrefetchOp<'a>) -> bool {
        let ptr = cr.rw.body[op].operands()[0];
        let one = Self::constant(cr, 1, Type::int(64));
        let Some(ptr) = Self::annotate(cr, op, ptr, CacheControl::of(prefetch.cache_control.as_ref(), false), o) else { return false };
        let params = vec![cr.rw.body[ptr].ty.clone(), Type::int(64)];
        let f = DeviceFn { name: "_Z8prefetchPU3AS1Kcm", ret: LlvmType::void(), params, param_attrs: &[], attrs: FnAttrs::NO_UNWIND.with(Memory::ArgRead) };
        if f.call(cr, op, &[ptr, one]).is_none() {
            return false;
        }
        cr.erase(op);
        true
    }

    #[convert(xevm::MemfenceOp)]
    fn memfence<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: XevmOptions<'_>, fence: xevm::MemfenceOp<'a>) -> bool {
        let space = fence.addrspace.as_ref().map_or(Some(AddrSpace::Generic), |a| case_of(a, &AddrSpace::NAMES));
        let scope = case_of(&fence.scope, &MemScope::NAMES);
        let (Some(flags), Some(scope)) = (space.and_then(AddrSpace::fence_flags), scope.and_then(MemScope::opencl)) else { return false };
        let i32t = Type::int(32);
        let acq_rel = Self::constant(cr, 4, i32t.clone());
        let s = Self::constant(cr, i64::from(scope), i32t.clone());
        let f_ = Self::constant(cr, i64::from(flags), i32t.clone());
        let params = vec![i32t.clone(); 3];
        let name = mangle("atomic_work_item_fence", &params, &[]);
        let f = DeviceFn { name: &name, ret: LlvmType::void(), params, param_attrs: &[], attrs: FnAttrs::NO_UNWIND };
        if f.call(cr, op, &[f_, acq_rel, s]).is_none() {
            return false;
        }
        cr.erase(op);
        true
    }

    #[convert(mlirformat::xevm::WorkitemIdXOp, mlirformat::xevm::WorkitemIdYOp, mlirformat::xevm::WorkitemIdZOp, mlirformat::xevm::WorkgroupDimXOp, mlirformat::xevm::WorkgroupDimYOp, mlirformat::xevm::WorkgroupDimZOp, mlirformat::xevm::WorkgroupIdXOp, mlirformat::xevm::WorkgroupIdYOp, mlirformat::xevm::WorkgroupIdZOp, mlirformat::xevm::GridDimXOp, mlirformat::xevm::GridDimYOp, mlirformat::xevm::GridDimZOp)]
    fn launch(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: XevmOptions<'_>) -> bool {
        let name = alloc::string::String::from(cr.rw.body[op].name());
        let Some((base, dim)) = name.strip_prefix("xevm.").and_then(|n| n.rsplit_once('.')) else { return false };
        let base = match base {
            "local_id" => "get_local_id",
            "local_size" => "get_local_size",
            "group_id" => "get_group_id",
            _ => "get_num_groups",
        };
        let dim = match dim {
            "x" => 0,
            "y" => 1,
            _ => 2,
        };
        let i32t = Type::int(32);
        let d = Self::constant(cr, dim, i32t.clone());
        let fname = mangle(base, core::slice::from_ref(&i32t), &[true]);
        let ret = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let f = DeviceFn { name: &fname, ret, params: vec![i32t], param_attrs: &[], attrs: FnAttrs::WILL_RETURN };
        let Some(call) = f.call(cr, op, &[d]) else { return false };
        cr.modify(call, |b| b[call].set("memory_effects", Memory::None.into()));
        let v = cr.rw.body[call].results[0];
        cr.replace(op, vec![vec![v]]);
        true
    }

    #[convert(mlirformat::xevm::LaneIdOp, mlirformat::xevm::SubgroupIdOp, mlirformat::xevm::SubgroupSizeOp)]
    fn subgroup(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: XevmOptions<'_>) -> bool {
        let base = match &*cr.rw.body[op].name() {
            "xevm.lane_id" => "get_sub_group_local_id",
            "xevm.subgroup_id" => "get_sub_group_id",
            _ => "get_sub_group_size",
        };
        let fname = mangle(base, &[], &[]);
        let ret = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let f = DeviceFn { name: &fname, ret, params: Vec::new(), param_attrs: &[], attrs: FnAttrs::WILL_RETURN };
        let Some(call) = f.call(cr, op, &[]) else { return false };
        cr.modify(call, |b| b[call].set("memory_effects", Memory::None.into()));
        let v = cr.rw.body[call].results[0];
        cr.replace(op, vec![vec![v]]);
        true
    }

    #[convert(llvm::LoadOp)]
    fn llvm_load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: XevmOptions<'_>, _: llvm::LoadOp<'a>) -> bool {
        Self::llvm_mem(cr, op, o, false)
    }

    #[convert(llvm::StoreOp)]
    fn llvm_store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: XevmOptions<'_>, _: llvm::StoreOp<'a>) -> bool {
        Self::llvm_mem(cr, op, o, true)
    }

    /// An llvm load or store with the discardable `cache_control` xevm puts on it: its pointer
    /// annotated instead
    fn llvm_mem(cr: &mut Cr<'_, '_, '_>, op: OpId, o: XevmOptions<'_>, store: bool) -> bool {
        let Some(cache) = cr.rw.body[op].get("cache_control") else { return false };
        let at = usize::from(store);
        let ptr = cr.rw.body[op].operands()[at];
        let Some(annotated) = Self::annotate(cr, op, ptr, CacheControl::of(Some(&cache), store), o) else { return false };
        cr.modify(op, |b| {
            b.set_operand(op, at, annotated);
            b[op].remove("cache_control");
        });
        true
    }

    #[convert(xevm::TruncfOp)]
    fn truncf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: XevmOptions<'_>, truncf: xevm::TruncfOp<'a>) -> bool {
        let b = &cr.rw.body;
        let (Some(src_t), Some(dst_t)) = (ElemType::of_etype(&truncf.src_etype), ElemType::of_etype(&truncf.dst_etype)) else { return false };
        let mut src = b[op].operands()[0];
        let dst_ty = b[b[op].results[0]].ty.clone();
        let Some((_, n)) = vector(&b[src].ty) else { return false };
        if n != SIXTEEN || vector(&dst_ty).is_none() {
            return false;
        }
        let i32t = Type::int(32);
        if dst_t == ElemType::E2m1 {
            let cast = cr.emit(llvm::BitcastOp { arg: src, arg_ty: cr.ty(src), res: vector_of(8, i32t.clone()), ..Default::default() });
            let name = if src_t == ElemType::F16 { "__builtin_IB_dnscl_hf16" } else { "__builtin_IB_dnscl_bf16" };
            let c: Vec<ValueId> = (0..4).map(|k| Self::constant(cr, k, i32t.clone())).collect();
            let dnscl = |cr: &mut Cr<'_, '_, '_>, i0: ValueId, i1: ValueId, ty: ValueId, mode: ValueId| -> Option<ValueId> {
                let a = cr.emit(llvm::ExtractElementOp { vector: cast, position: i0, vector_ty: cr.ty(cast), position_ty: cr.ty(i0), res: Type::int(32), ..Default::default() });
                let b = cr.emit(llvm::ExtractElementOp { vector: cast, position: i1, vector_ty: cr.ty(cast), position_ty: cr.ty(i1), res: Type::int(32), ..Default::default() });
                Self::builtin(cr, op, name, Type::int(32), &[a, b, ty, mode])
            };
            let half = |cr: &mut Cr<'_, '_, '_>, idx: [ValueId; 4]| -> Option<ValueId> {
                let even = dnscl(cr, idx[0], idx[2], c[1], c[0])?;
                let odd = dnscl(cr, idx[1], idx[3], c[1], c[2])?;
                Some(cr.emit(llvm::OrOp { lhs: even, rhs: odd, res: Type::int(32), ..Default::default() }))
            };
            let Some(first) = half(cr, [c[0], c[1], c[2], c[3]]) else { return false };
            let hi: Vec<ValueId> = (4..8).map(|k| Self::constant(cr, k, i32t.clone())).collect();
            let Some(second) = half(cr, [hi[0], hi[1], hi[2], hi[3]]) else { return false };
            let v2 = vector_of(2, i32t.clone());
            let undef = cr.emit(llvm::UndefOp { res: v2.clone(), ..Default::default() });
            let x = cr.emit(llvm::InsertElementOp { vector: undef, value: first, position: c[0], value_ty: cr.ty(first), position_ty: cr.ty(c[0]), res: v2.clone(), ..Default::default() });
            let x = cr.emit(llvm::InsertElementOp { vector: x, value: second, position: c[1], value_ty: cr.ty(second), position_ty: cr.ty(c[1]), res: v2, ..Default::default() });
            let r = cr.emit(llvm::BitcastOp { arg: x, arg_ty: cr.ty(x), res: dst_ty, ..Default::default() });
            cr.replace(op, vec![vec![r]]);
            return true;
        }
        if src_t == ElemType::Bf16 {
            src = cr.emit(llvm::BitcastOp { arg: src, arg_ty: cr.ty(src), res: vector_of(n, Type::int(16)), ..Default::default() });
            let Some(f) = Self::builtin(cr, op, "__builtin_IB_bftof_16", vector_of(n, Type::Float(FloatKind::F32)), &[src]) else { return false };
            let ft = cr.rw.body[f].ty.clone();
            let name = mangle("convert_half16", core::slice::from_ref(&ft), &[]);
            let Some(h) = Self::builtin(cr, op, &name, vector_of(n, Type::Float(FloatKind::F16)), &[f]) else { return false };
            src = h;
        }
        let name = match dst_t {
            ElemType::Bf8 => "__builtin_IB_hftobf8_16",
            ElemType::F8 => "__builtin_IB_hftohf8_16",
            _ => return false,
        };
        let Some(r) = Self::builtin(cr, op, name, dst_ty, &[src]) else { return false };
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(xevm::ExtfOp)]
    fn extf<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: XevmOptions<'_>, extf: xevm::ExtfOp<'a>) -> bool {
        const LUT_E2M1_TO_F16: i64 = 7;
        const LUT_E2M1_TO_BF16: i64 = 5;
        let b = &cr.rw.body;
        let (Some(src_t), Some(dst_t)) = (ElemType::of_etype(&extf.src_etype), ElemType::of_etype(&extf.dst_etype)) else { return false };
        let src = b[op].operands()[0];
        let dst_ty = b[b[op].results[0]].ty.clone();
        let (Some((_, n)), Some((_, dn))) = (vector(&b[src].ty), vector(&dst_ty)) else { return false };
        let i32t = Type::int(32);
        if src_t == ElemType::E2m1 {
            if n != 8 || dn != SIXTEEN {
                return false;
            }
            let idx = Self::constant(cr, if dst_t == ElemType::F16 { LUT_E2M1_TO_F16 } else { LUT_E2M1_TO_BF16 }, i32t.clone());
            let Some(lut) = Self::builtin(cr, op, "__builtin_IB_shfl_idx4_lut", vector_of(SIXTEEN, i32t.clone()), &[idx]) else { return false };
            let Some(r) = Self::builtin(cr, op, "__builtin_IB_shfl_idx4_to_fp16_8_packed", vector_of(8, i32t), &[lut, src]) else { return false };
            let r = cr.emit(llvm::BitcastOp { arg: r, arg_ty: cr.ty(r), res: dst_ty, ..Default::default() });
            cr.replace(op, vec![vec![r]]);
            return true;
        }
        if n != SIXTEEN {
            return false;
        }
        let name = if src_t == ElemType::Bf8 { "__builtin_IB_bf8tohf_16" } else { "__builtin_IB_hf8tohf_16" };
        let Some(h) = Self::builtin(cr, op, name, vector_of(n, Type::Float(FloatKind::F16)), &[src]) else { return false };
        if dst_t == ElemType::F16 {
            cr.replace(op, vec![vec![h]]);
            return true;
        }
        let ht = cr.rw.body[h].ty.clone();
        let conv = mangle("convert_float16", core::slice::from_ref(&ht), &[]);
        let Some(f) = Self::builtin(cr, op, &conv, vector_of(n, Type::Float(FloatKind::F32)), &[h]) else { return false };
        let Some(i) = Self::builtin(cr, op, "__builtin_IB_ftobf_16", vector_of(n, Type::int(16)), &[f]) else { return false };
        let r = cr.emit(llvm::BitcastOp { arg: i, arg_ty: cr.ty(i), res: dst_ty, ..Default::default() });
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(xevm::MMAMxOp)]
    fn mma_mx<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: XevmOptions<'_>, mma: xevm::MMAMxOp<'a>) -> bool {
        let operands = cr.rw.body[op].operands().to_vec();
        let [a, b, scale_a, scale_b, c] = operands[..] else { return false };
        let Some([d_ty, a_ty, b_ty, c_ty]) = ElemType::mma(&mma.types) else { return false };
        if c_ty != d_ty {
            return false;
        }
        let a = Self::pack(cr, a, if a_ty == ElemType::Tf32 { Type::Float(FloatKind::F32) } else { Type::int(16) });
        let b = Self::pack(cr, b, if b_ty == ElemType::Tf32 { Type::Float(FloatKind::F32) } else { Type::int(32) });
        let c_orig = cr.rw.body[c].ty.clone();
        let Some((c_elem, c_n)) = vector(&c_orig) else { return false };
        let c_new = if c_elem == Type::Float(FloatKind::BF16) { vector_of(c_n, Type::int(16)) } else { c_orig.clone() };
        let c = if c_new != c_orig { cr.emit(BitcastOp { arg: c, arg_ty: c_orig.clone(), res: c_new.clone(), ..Default::default() }) } else { c };
        let name = format!("__builtin_IB_sub_group16_bdpas_{}_{}_{}_{}_8_8", d_ty.builtin(), c_ty.builtin(), a_ty.builtin(), b_ty.builtin());
        let args = [c, a, b, scale_a, scale_b];
        let params: Vec<Type<'_>> = args.iter().map(|v| cr.rw.body[*v].ty.clone()).collect();
        let f = DeviceFn { name: &name, ret: c_new.clone(), params, param_attrs: &[], attrs: FnAttrs::CONVERGENT.with(Memory::None) };
        let Some(call) = f.call(cr, op, &args) else { return false };
        let mut r = cr.rw.body[call].results[0];
        if c_new != c_orig {
            r = cr.emit(BitcastOp { arg: r, arg_ty: c_new, res: c_orig, ..Default::default() });
        }
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(llvm::AllocaOp)]
    fn alloca_to_global<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], o: XevmOptions<'_>, alloca: llvm::AllocaOp<'a>) -> bool {
        let b = &cr.rw.body;
        let rt = b[b[op].results[0]].ty.clone();
        if !matches!(LlvmType::try_from(&rt), Ok(LlvmType::Ptr(SHARED_SPACE))) {
            return false;
        }
        let Some(module) = cr.module_of(op).filter(|m| matches!(&*cr.rw.body[*m].name(), "builtin.module" | "gpu.module")) else { return false };
        let Some(count) = cr.rw.body.int_constant(cr.rw.body[op].operands()[0]) else { return false };
        let Attribute::Type(elem) = alloca.elem_type else { return false };
        let align = alloca.alignment.as_ref().and_then(int).unwrap_or(0);
        let name = format!("__global_alloca_{}", o.allocas.fetch_add(1, Ordering::Relaxed));
        let Some(&block) = cr.rw.body[cr.rw.body[module].regions()[0]].blocks.first() else { return false };
        let saved = cr.rw.ip;
        cr.rw.set_start(block);
        let initializer = cr.rw.new_region();
        cr.rw.emit(llvm::GlobalOp {
            addr_space: Some(Attribute::i32(SHARED_SPACE.into())),
            global_type: Attribute::Type(LlvmType::array(count as u64, elem)),
            linkage: Attribute::dialect("llvm.linkage", "<internal>"),
            sym_name: Attribute::str(&name),
            alignment: (align != 0).then(|| Attribute::i64(align)),
            initializer,
            ..Default::default()
        });
        cr.rw.ip = saved;
        cr.replace_by(op, llvm::AddressOfOp { global_name: Attribute::SymbolRef(vec![name.into()]), res: rt, ..Default::default() });
        true
    }
}

pub struct XevmVectorExtract;

/// The fields of a 2D block load, store or prefetch (`store` and `load` both false: a prefetch)
struct Tile2d<'r, 'a> {
    load: bool,
    store: bool,
    bits: &'r Attribute<'a>,
    width: &'r Attribute<'a>,
    height: &'r Attribute<'a>,
    v_blocks: Option<&'r Attribute<'a>>,
    transpose: Option<&'r Attribute<'a>>,
    pack: Option<&'r Attribute<'a>>,
    cache: Option<&'r Attribute<'a>>,
}

/// The op that produces the vector a contiguous shufflevector extracts from.
#[derive(Clone, Copy)]
enum Producer {
    FpExt,
    FpTrunc,
    Bitcast,
    Shuffle,
    Load,
}

impl XevmVectorExtract {
    fn contiguous(b: &crate::Body<'_>, op: OpId) -> bool {
        let (v1, v2) = (b[op].operands()[0], b[op].operands()[1]);
        let Some(shuffle) = b[op].typed::<llvm::ShuffleVectorOp>() else { return false };
        let mask = shuffle.mask.dense_values().unwrap_or_default();
        let Some((_, size)) = vector(&b[v1].ty) else { return false };
        v1 == v2 && !mask.is_empty() && mask.len() as i64 <= size && mask.iter().enumerate().all(|(i, m)| *m == mask[0] + i as i64 && *m < size)
    }

    fn shuffle<'a>(rw: &mut crate::Rewriter<'_, 'a>, v: ValueId, mask: &[i64], ty: Type<'a>) -> ValueId {
        let m: Vec<i32> = mask.iter().map(|x| *x as i32).collect();
        rw.put(llvm::ShuffleVectorOp { v1: v, v2: v, mask: Attribute::dense_i32(&m), v1_ty: rw.body[v].ty.clone(), res: ty, ..Default::default() })
    }
}

#[crate::patterns]
impl XevmVectorExtract {
    #[rewrite(llvm::ShuffleVectorOp)]
    fn handle_vector_extract_pattern<'a>(rw: &mut crate::Rewriter<'_, '_>, op: OpId, shuffle: llvm::ShuffleVectorOp<'a>) -> bool {
        let b = &*rw.body;
        if !Self::contiguous(b, op) {
            return false;
        }
        let mut mask = shuffle.mask.dense_values().unwrap_or_default();
        let ty = b[b[op].results[0]].ty.clone();
        let src = b[op].operands()[0];
        let Some(def) = b.def_op(src) else { return false };
        let d = &b[def];
        let kind = if d.typed::<llvm::FPExtOp>().is_some() {
            Producer::FpExt
        } else if d.typed::<llvm::FPTruncOp>().is_some() {
            Producer::FpTrunc
        } else if d.typed::<llvm::BitcastOp>().is_some() {
            Producer::Bitcast
        } else if d.typed::<llvm::ShuffleVectorOp>().is_some() {
            Producer::Shuffle
        } else if d.typed::<llvm::LoadOp>().is_some() {
            Producer::Load
        } else {
            return false;
        };
        let input = d.operands().first().copied();
        rw.set_before(op);
        let new = match kind {
            Producer::FpExt | Producer::FpTrunc => {
                let Some(input) = input else { return false };
                let Some((elem, _)) = vector(&rw.body[input].ty) else { return false };
                let s = Self::shuffle(rw, input, &mask, vector_of(mask.len() as i64, elem));
                let arg_ty = rw.body[s].ty.clone();
                match kind {
                    Producer::FpExt => rw.put(llvm::FPExtOp { arg: s, arg_ty, res: ty, ..Default::default() }),
                    _ => rw.put(llvm::FPTruncOp { arg: s, arg_ty, res: ty, ..Default::default() }),
                }
            }
            Producer::Bitcast => {
                let Some(input) = input else { return false };
                let (Some((ie, isz)), Some((_, rsz))) = (vector(&rw.body[input].ty), vector(&rw.body[src].ty)) else { return false };
                if isz > rsz || rsz % isz != 0 {
                    return false;
                }
                let scale = rsz / isz;
                if scale != 1 {
                    if mask[0] % scale != 0 {
                        return false;
                    }
                    let start = mask[0] / scale;
                    mask = (0..mask.len() as i64 / scale).map(|i| start + i).collect();
                }
                let s = Self::shuffle(rw, input, &mask, vector_of(isz, ie));
                rw.put(llvm::BitcastOp { arg: s, arg_ty: rw.body[s].ty.clone(), res: ty, ..Default::default() })
            }
            Producer::Shuffle => {
                if !Self::contiguous(rw.body, def) {
                    return false;
                }
                let Some(inner) = rw.body[def].typed::<llvm::ShuffleVectorOp>().and_then(|s| s.mask.dense_values()) else { return false };
                let combined: Vec<i64> = mask.iter().map(|i| inner[*i as usize]).collect();
                let v = rw.body[def].operands()[0];
                Self::shuffle(rw, v, &combined, ty)
            }
            Producer::Load => {
                let Some(ptr) = input else { return false };
                let Ok(LlvmType::Ptr(0)) = LlvmType::try_from(&rw.body[ptr].ty) else { return false };
                let Some((elem, _)) = vector(&rw.body[src].ty) else { return false };
                let nt = vector_of(mask.len() as i64, elem.clone());
                let addr = if mask[0] != 0 {
                    rw.put(llvm::GEPOp { base: ptr, raw_constant_indices: Attribute::dense_i32(&[mask[0] as i32]), elem_type: Attribute::Type(elem), no_wrap_flags: Some(Attribute::i32(0)), base_ty: rw.body[ptr].ty.clone(), res: LlvmType::ptr(), ..Default::default() })
                } else {
                    ptr
                };
                rw.put(llvm::LoadOp { addr, ordering: Some(llvm::AtomicOrdering::NotAtomic), addr_ty: rw.body[addr].ty.clone(), res: nt, ..Default::default() })
            }
        };
        rw.replace_op(op, &[new]);
        true
    }
}
