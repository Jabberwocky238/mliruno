//! A module's data (LLVM's `AsmPrinter::emitGlobalVariable`, in no object file's terms): each
//! global with an initializer as its bytes on the target and the symbols whose addresses go in
//! them, the constructors and destructors (`@llvm.global_ctors` / `@llvm.global_dtors`), and
//! every defined symbol's linkage. `object` writes them as sections and symbols.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::{Layout, Shape};
use crate::ir::{CastOp, BinOp, ConstExpr, ConstKind, Constant, Error, Global, Module, Type};

/// Where a global's bytes go.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DataKind {
    Data,
    /// Constant and with no address the linker writes: `.rodata` / `__TEXT,__const`.
    ReadOnly,
    /// All zeros: no bytes in the file.
    Bss,
    /// `thread_local`: the initial image of each thread's copy.
    ThreadData,
    ThreadBss,
}

/// Whether a symbol is seen outside its object file, and whether another may win over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Linkage {
    Global,
    Local,
    Weak,
}

impl Linkage {
    /// What LLVM IR's linkage keyword (`None`: `external`) is.
    pub fn of(l: Option<&str>) -> Self {
        match l.unwrap_or("") {
            "private" | "internal" => Linkage::Local,
            "weak" | "weak_odr" | "linkonce" | "linkonce_odr" | "common" | "extern_weak" => Linkage::Weak,
            _ => Linkage::Global,
        }
    }
}

/// A symbol's address (plus `addend`) as a pointer at `offset` of a global's bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataReloc {
    pub offset: u64,
    pub symbol: String,
    pub addend: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineData {
    pub name: String,
    /// Its bytes (empty for `Bss` / `ThreadBss`, whose size is `size`).
    pub bytes: Vec<u8>,
    pub size: u64,
    pub align: u64,
    pub kind: DataKind,
    pub linkage: Linkage,
    pub relocs: Vec<DataReloc>,
}

/// What a module defines besides its functions' code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModuleData {
    pub data: Vec<MachineData>,
    /// The constructors, in the order they run.
    pub ctors: Vec<String>,
    pub dtors: Vec<String>,
    /// Each defined function's linkage.
    pub functions: BTreeMap<String, Linkage>,
    /// The names of `thread_local` globals, defined here or not.
    pub thread_locals: Vec<String>,
}

/// A value's bytes, and the symbols' addresses in them.
#[derive(Clone, Debug, Default)]
struct Img {
    bytes: Vec<u8>,
    relocs: Vec<DataReloc>,
}

impl ModuleData {
    /// The data of `m`, laid out as `layout` says.
    pub fn of(m: &Module, layout: &Layout) -> Result<ModuleData, Error> {
        if let Some((a, ifunc)) = m.aliases.first() {
            return Err(Error(format!("@{}: {} is not compiled", a.name, if *ifunc { "an ifunc" } else { "an alias" })));
        }
        let mut out = ModuleData::default();
        let mut ctors: Vec<(u128, String)> = Vec::new();
        let mut dtors: Vec<(u128, String)> = Vec::new();
        for g in &m.globals {
            match g.name.as_str() {
                "llvm.global_ctors" => structors(g, &mut ctors),
                "llvm.global_dtors" => structors(g, &mut dtors),
                "llvm.used" | "llvm.compiler.used" => {}
                _ => {
                    if g.thread_local.is_some() {
                        out.thread_locals.push(g.name.clone());
                    }
                    if let Some(d) = global(g, layout).map_err(|e| Error(format!("@{}: {}", g.name, e.0)))? {
                        out.data.push(d);
                    }
                }
            }
        }
        for f in m.functions.iter().filter(|f| !f.is_declaration()) {
            out.functions.insert(f.name.clone(), Linkage::of(f.linkage.as_deref()));
        }
        ctors.sort_by_key(|(p, _)| *p);
        dtors.sort_by_key(|(p, _)| *p);
        out.ctors = ctors.into_iter().map(|(_, f)| f).collect();
        out.dtors = dtors.into_iter().map(|(_, f)| f).collect();
        Ok(out)
    }
}

/// The functions of `@llvm.global_ctors` / `@llvm.global_dtors` (`{ i32 priority, ptr f, ptr
/// data }` each), with their priorities.
fn structors(g: &Global, list: &mut Vec<(u128, String)>) {
    let Some(Constant { kind: ConstKind::Aggregate(entries), .. }) = &g.init else { return };
    for e in entries {
        if let ConstKind::Aggregate(fields) = &e.kind
            && let [Constant { kind: ConstKind::Int(p), .. }, Constant { kind: ConstKind::Global(f), .. }, ..] = fields.as_slice()
        {
            list.push((*p, f.clone()));
        }
    }
}

/// A global's data; `None` for a declaration.
fn global(g: &Global, layout: &Layout) -> Result<Option<MachineData>, Error> {
    let Some(init) = &g.init else { return Ok(None) };
    let size = layout.size(&g.ty)?;
    let img = img(init, layout)?;
    let mut bytes = img.bytes;
    bytes.resize(size as usize, 0);
    let align = g.align.unwrap_or(0).max(layout.align(&g.ty)?).max(1);
    let zero = img.relocs.is_empty() && bytes.iter().all(|&b| b == 0);
    let kind = match (g.thread_local.is_some(), zero, g.constant, img.relocs.is_empty()) {
        (true, true, _, _) => DataKind::ThreadBss,
        (true, false, _, _) => DataKind::ThreadData,
        (false, true, false, _) => DataKind::Bss,
        (false, _, true, true) => DataKind::ReadOnly,
        _ => DataKind::Data,
    };
    if matches!(kind, DataKind::Bss | DataKind::ThreadBss) {
        bytes.clear();
    }
    Ok(Some(MachineData { name: g.name.clone(), bytes, size, align, kind, linkage: Linkage::of(g.linkage.as_deref()), relocs: img.relocs }))
}

/// The `n` bytes at `off` of a constant, if no address is among them (what a load from a
/// constant global reads).
pub(crate) fn constant_bytes(c: &Constant, layout: &Layout, off: u64, n: u64) -> Option<Vec<u8>> {
    let img = img(c, layout).ok()?;
    let ptr = layout.ptr_bytes;
    if img.relocs.iter().any(|r| r.offset < off + n && off < r.offset + ptr) {
        return None;
    }
    let (a, b) = (usize::try_from(off).ok()?, usize::try_from(off + n).ok()?);
    img.bytes.get(a..b).map(<[u8]>::to_vec)
}

/// The bytes of a scalar of `t` with `bits`.
fn scalar_bytes(bits: u128, t: &Type, layout: &Layout) -> Result<Vec<u8>, Error> {
    let n = layout.size(t)? as usize;
    let mut b = bits.to_le_bytes().to_vec();
    b.resize(n.max(16), 0);
    b.truncate(n);
    Ok(b)
}

/// The integer `img` holds (sign-extended from its bytes).
fn int_of(img: &Img) -> Result<i128, Error> {
    if !img.relocs.is_empty() {
        return Err(Error("an address used as a number".into()));
    }
    let mut b = [0u8; 16];
    let n = img.bytes.len().min(16);
    b[..n].copy_from_slice(&img.bytes[..n]);
    let v = i128::from_le_bytes(b);
    let w = 8 * n as u32;
    Ok(if w == 0 || w >= 128 { v } else { (v << (128 - w)) >> (128 - w) })
}

/// `c`'s bytes, its size's worth.
fn img(c: &Constant, layout: &Layout) -> Result<Img, Error> {
    let size = layout.size(&c.ty)? as usize;
    let zeros = || Img { bytes: vec![0; size], relocs: Vec::new() };
    let mut out = match &c.kind {
        ConstKind::Int(v) | ConstKind::Float(v) => Img { bytes: scalar_bytes(*v, &c.ty, layout)?, relocs: Vec::new() },
        ConstKind::Null | ConstKind::Undef | ConstKind::Poison | ConstKind::Zero => zeros(),
        ConstKind::Str(s) => Img { bytes: s.clone(), relocs: Vec::new() },
        ConstKind::Global(name) => Img { bytes: vec![0; size], relocs: vec![DataReloc { offset: 0, symbol: name.clone(), addend: 0 }] },
        ConstKind::Aggregate(elems) => {
            let offsets: Vec<u64> = match layout.shape(&c.ty)? {
                Shape::Struct(fields, packed) => layout.offsets(&fields, packed)?,
                Shape::Array(_, e) | Shape::Vector(_, e) => {
                    let n = layout.size(&e)?;
                    (0..elems.len() as u64).map(|i| i * n).collect()
                }
                _ => return Err(Error(format!("an aggregate of {}", c.ty))),
            };
            let mut out = zeros();
            for (e, &at) in elems.iter().zip(&offsets) {
                put(&mut out, at, &img(e, layout)?);
            }
            out
        }
        ConstKind::Splat(e) => {
            let Shape::Vector(n, et) = layout.shape(&c.ty)? else { return Err(Error(format!("a splat of {}", c.ty))) };
            let one = img(e, layout)?;
            let step = layout.size(&et)?;
            let mut out = zeros();
            for i in 0..n {
                put(&mut out, i * step, &one);
            }
            out
        }
        ConstKind::Expr(e) => expr(e, &c.ty, layout)?,
        ConstKind::Asm(_) | ConstKind::BlockAddress(..) | ConstKind::Metadata(_) => return Err(Error(format!("{} in an initializer is not supported", c.ty))),
    };
    out.bytes.resize(size, 0);
    Ok(out)
}

/// `x` written at `at` of `img`.
fn put(img: &mut Img, at: u64, x: &Img) {
    let o = at as usize;
    if img.bytes.len() < o + x.bytes.len() {
        img.bytes.resize(o + x.bytes.len(), 0);
    }
    img.bytes[o..o + x.bytes.len()].copy_from_slice(&x.bytes);
    img.relocs.extend(x.relocs.iter().map(|r| DataReloc { offset: r.offset + at, ..r.clone() }));
}

/// A constant expression's bytes, of `t`.
fn expr(e: &ConstExpr, t: &Type, layout: &Layout) -> Result<Img, Error> {
    Ok(match e {
        ConstExpr::Gep { elem, base, indices, .. } => {
            let idx: Vec<i64> = indices.iter().map(|i| i.as_signed().map(|v| v as i64).ok_or_else(|| Error(format!("an index {} that is not a number", i.ty)))).collect::<Result<_, _>>()?;
            let (off, _) = layout.offset(elem, &idx)?;
            let mut img = img(base, layout)?;
            match img.relocs.first_mut() {
                Some(r) => r.addend += off,
                None => {
                    let v = int_of(&img)? + i128::from(off);
                    img.bytes = scalar_bytes(v as u128, t, layout)?;
                }
            }
            img
        }
        ConstExpr::Cast { op, v } => {
            let mut img = img(v, layout)?;
            if img.relocs.is_empty() && *op == CastOp::SExt {
                let v = int_of(&img)?;
                img.bytes = scalar_bytes(v as u128, t, layout)?;
            } else if !matches!(op, CastOp::BitCast | CastOp::AddrSpaceCast | CastOp::IntToPtr | CastOp::PtrToInt | CastOp::ZExt | CastOp::Trunc) {
                return Err(Error(format!("{} in an initializer is not supported", op.keyword())));
            }
            img.bytes.resize(layout.size(t)? as usize, 0);
            img
        }
        ConstExpr::Bin { op, a, b, .. } => {
            let (a, b) = (img(a, layout)?, img(b, layout)?);
            // an address plus or minus a number keeps its relocation
            if !a.relocs.is_empty() && b.relocs.is_empty() && matches!(op, BinOp::Add | BinOp::Sub) {
                let d = int_of(&b)? as i64;
                let mut img = a;
                img.relocs[0].addend += if *op == BinOp::Add { d } else { -d };
                return Ok(img);
            }
            let (x, y) = (int_of(&a)?, int_of(&b)?);
            let v = match op {
                BinOp::Add => x.wrapping_add(y),
                BinOp::Sub => x.wrapping_sub(y),
                BinOp::Mul => x.wrapping_mul(y),
                BinOp::And => x & y,
                BinOp::Or => x | y,
                BinOp::Xor => x ^ y,
                op => return Err(Error(format!("{} in an initializer is not supported", op.keyword()))),
            };
            Img { bytes: scalar_bytes(v as u128, t, layout)?, relocs: Vec::new() }
        }
        ConstExpr::ICmp { .. } | ConstExpr::FCmp { .. } => return Err(Error("a compare in an initializer is not supported".into())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir;

    fn data(src: &str) -> ModuleData {
        let m = ir::parse(src).unwrap();
        let layout = Layout::new(m.datalayout.as_deref().unwrap_or(""), 64, &m.types);
        ModuleData::of(&m, &layout).unwrap()
    }

    #[test]
    fn kinds_by_contents() {
        let d = data("@a = global i32 0\n@b = constant [3 x i8] c\"ab\\00\"\n@c = thread_local global i64 7\n@d = internal global ptr @a\n@e = external global i32\n@f = private constant ptr @b\n");
        let kinds: Vec<(&str, DataKind, Linkage)> = d.data.iter().map(|m| (m.name.as_str(), m.kind, m.linkage)).collect();
        assert_eq!(kinds, vec![("a", DataKind::Bss, Linkage::Global), ("b", DataKind::ReadOnly, Linkage::Global), ("c", DataKind::ThreadData, Linkage::Global), ("d", DataKind::Data, Linkage::Local), ("f", DataKind::Data, Linkage::Local)]);
        assert_eq!(d.data[1].bytes, b"ab\0");
        assert!(d.data[0].bytes.is_empty() && d.data[0].size == 4);
        assert_eq!(d.thread_locals, vec![String::from("c")]);
    }

    #[test]
    fn struct_fields_and_addresses_are_placed_at_their_offsets() {
        let d = data("%struct.S = type { i8, ptr, [2 x i16] }\n@t = global i32 1\n@s = global %struct.S { i8 9, ptr getelementptr (i8, ptr @t, i64 4), [2 x i16] [i16 1, i16 -1] }\n");
        let s = &d.data[1];
        assert_eq!(s.size, 24);
        assert_eq!(s.bytes, vec![9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0xff, 0xff, 0, 0, 0, 0]);
        assert_eq!(s.relocs, vec![DataReloc { offset: 8, symbol: String::from("t"), addend: 4 }]);
    }

    #[test]
    fn constructors_by_priority() {
        let d = data("@llvm.global_ctors = appending global [2 x { i32, ptr, ptr }] [{ i32, ptr, ptr } { i32 200, ptr @late, ptr null }, { i32, ptr, ptr } { i32 101, ptr @early, ptr null }]\ndefine void @early() {\n  ret void\n}\ndefine internal void @late() {\n  ret void\n}\n");
        assert_eq!(d.ctors, vec![String::from("early"), String::from("late")]);
        assert!(d.data.is_empty());
        assert_eq!(d.functions.get("late"), Some(&Linkage::Local));
    }

    #[test]
    fn floats_and_splats() {
        let d = data("@x = global x86_fp80 0xK3FFF8000000000000000\n@v = global <4 x float> splat (float 1.000000e+00)\n");
        assert_eq!(d.data[0].size, 16);
        assert_eq!(&d.data[0].bytes[..10], &[0, 0, 0, 0, 0, 0, 0, 0x80, 0xff, 0x3f]);
        assert_eq!(d.data[1].bytes, [0x00, 0x00, 0x80, 0x3f].repeat(4));
    }
}
