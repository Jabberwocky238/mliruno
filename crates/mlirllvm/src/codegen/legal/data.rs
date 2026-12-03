//! A module's data (LLVM's `AsmPrinter::emitGlobalVariable`, in no object file's terms): each
//! `llvm.mlir.global` with an initializer as its bytes on the target and the symbols whose
//! addresses go in them, the constructors (`llvm.mlir.global_ctors`), and every defined symbol's
//! linkage. `mlirtarget::object` writes them as sections and symbols.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{Attribute, Error, Type};

use super::lower::{numbers, parse_float, parse_int, unescape};
use super::{Layout, Shape, float_bits};
use crate::{Body, OpId, ValueId};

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
    /// The data of the module `root`, laid out as `layout` says.
    pub fn of(body: &Body<'_>, root: OpId, layout: &Layout) -> Result<ModuleData, Error> {
        let mut out = ModuleData::default();
        let top = body[root].regions().first().map(|&r| body[r].blocks.iter().copied().collect::<Vec<_>>()).unwrap_or_default();
        let mut ctors: Vec<(i64, String)> = Vec::new();
        let mut dtors: Vec<(i64, String)> = Vec::new();
        for b in top {
            for op in body.block_ops(b) {
                match &*body[op].name() {
                    "llvm.mlir.global" => {
                        let name = body[op].get_str("sym_name").unwrap_or_default();
                        if body[op].has_flag("thread_local_") {
                            out.thread_locals.push(name.clone());
                        }
                        if let Some(d) = global(body, op, layout).map_err(|e| Error(format!("@{name}: {}", e.0)))? {
                            out.data.push(d);
                        }
                    }
                    "llvm.func" if body[op].regions().first().is_some_and(|&r| !body[r].blocks.is_empty()) => {
                        let name = body[op].get_str("sym_name").unwrap_or_default();
                        out.functions.insert(name, linkage(body[op].get("linkage").as_ref()));
                    }
                    n @ ("llvm.mlir.global_ctors" | "llvm.mlir.global_dtors") => {
                        let fs: Vec<String> = match body[op].get(if n == "llvm.mlir.global_ctors" { "ctors" } else { "dtors" }) {
                            Some(Attribute::Array(xs)) => xs.iter().filter_map(|x| match x {
                                Attribute::SymbolRef(p) => p.first().map(|s| s.trim_matches('"').to_string()),
                                _ => None,
                            }).collect(),
                            _ => Vec::new(),
                        };
                        let ps: Vec<i64> = body[op].get("priorities").as_ref().map(|a| numbers(a).iter().filter_map(|s| parse_int(s)).map(|v| v as i64).collect()).unwrap_or_default();
                        let list = if n == "llvm.mlir.global_ctors" { &mut ctors } else { &mut dtors };
                        for (i, f) in fs.into_iter().enumerate() {
                            list.push((ps.get(i).copied().unwrap_or(65535), f));
                        }
                    }
                    _ => {}
                }
            }
        }
        ctors.sort_by_key(|(p, _)| *p);
        dtors.sort_by_key(|(p, _)| *p);
        out.ctors = ctors.into_iter().map(|(_, f)| f).collect();
        out.dtors = dtors.into_iter().map(|(_, f)| f).collect();
        Ok(out)
    }
}

fn linkage(a: Option<&Attribute<'_>>) -> Linkage {
    let l = a.and_then(|a| a.inner().map(String::from).or_else(|| numbers(a).first().cloned())).unwrap_or_default();
    match l.as_str() {
        "private" | "internal" => Linkage::Local,
        "weak" | "weak_odr" | "linkonce" | "linkonce_odr" | "common" | "extern_weak" => Linkage::Weak,
        _ => Linkage::Global,
    }
}

/// A global's data; `None` for a declaration.
fn global(body: &Body<'_>, op: OpId, layout: &Layout) -> Result<Option<MachineData>, Error> {
    let name = body[op].get_str("sym_name").unwrap_or_default();
    let ty = match body[op].get("global_type") {
        Some(Attribute::Type(t)) => t.owned(),
        _ => return Err(Error("no global_type".into())),
    };
    let size = layout.size(&ty)?;
    let region = body[op].regions().first().copied().filter(|&r| !body[r].blocks.is_empty());
    let img = match (body[op].get("value"), region) {
        (Some(v), _) => attr_img(&v, &ty, layout)?,
        (None, Some(r)) => {
            let block = body[r].blocks[0];
            let mut vals: BTreeMap<ValueId, (Img, Type<'static>)> = BTreeMap::new();
            let mut result = None;
            for o in body.block_ops(block) {
                if body[o].name() == "llvm.return" {
                    result = body[o].operands().first().and_then(|v| vals.get(v)).map(|(i, _)| i.clone());
                    break;
                }
                let r = *body[o].results.first().ok_or_else(|| Error(format!("{} defines nothing", body[o].name())))?;
                let t = body[r].ty.owned();
                let img = eval(body, o, &t, &vals, layout).map_err(|e| Error(format!("{}: {}", body[o].name(), e.0)))?;
                vals.insert(r, (img, t));
            }
            result.ok_or_else(|| Error("an initializer that returns nothing".into()))?
        }
        (None, None) => {
            if linkage(body[op].get("linkage").as_ref()) == Linkage::Weak && body[op].get("linkage").is_some_and(|a| a.inner() == Some("common")) {
                Img { bytes: vec![0; size as usize], relocs: Vec::new() }
            } else {
                return Ok(None);
            }
        }
    };
    let mut bytes = img.bytes;
    bytes.resize(size as usize, 0);
    let given = body[op].get("alignment").as_ref().and_then(|a| numbers(a).first().and_then(|s| parse_int(s))).unwrap_or(0) as u64;
    let align = given.max(layout.align(&ty)?).max(1);
    let zero = img.relocs.is_empty() && bytes.iter().all(|&b| b == 0);
    let tls = body[op].has_flag("thread_local_");
    let constant = body[op].has_flag("constant");
    let kind = match (tls, zero, constant, img.relocs.is_empty()) {
        (true, true, _, _) => DataKind::ThreadBss,
        (true, false, _, _) => DataKind::ThreadData,
        (false, true, false, _) => DataKind::Bss,
        (false, _, true, true) => DataKind::ReadOnly,
        _ => DataKind::Data,
    };
    if matches!(kind, DataKind::Bss | DataKind::ThreadBss) {
        bytes.clear();
    }
    Ok(Some(MachineData { name, bytes, size, align, kind, linkage: linkage(body[op].get("linkage").as_ref()), relocs: img.relocs }))
}

/// The bytes of a scalar of `t` with `bits`.
fn scalar_bytes(bits: u128, t: &Type<'_>, layout: &Layout) -> Result<Vec<u8>, Error> {
    let n = layout.size(t)? as usize;
    let mut b = bits.to_le_bytes().to_vec();
    b.resize(n.max(16), 0);
    b.truncate(n);
    Ok(b)
}

/// An element's bits from its literal.
fn elem_bits(s: &str, t: &Type<'_>, layout: &Layout) -> Result<u128, Error> {
    Ok(match layout.shape(t)? {
        Shape::Float(k) => {
            let w = float_bits(k);
            match w {
                32 | 64 => u128::from(parse_float(s, w).ok_or_else(|| Error(format!("bad float {s}")))?),
                16 => u128::from(half(parse_f64(s)?)),
                80 => {
                    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
                        u128::from_str_radix(h, 16).map_err(|_| Error(format!("bad float {s}")))?
                    } else {
                        x87(parse_f64(s)?)
                    }
                }
                _ => {
                    let h = s.strip_prefix("0x").ok_or_else(|| Error(format!("a {w}-bit float {s}")))?;
                    u128::from_str_radix(h, 16).map_err(|_| Error(format!("bad float {s}")))?
                }
            }
        }
        _ => parse_int(s).ok_or_else(|| Error(format!("bad integer {s}")))? as u128,
    })
}

fn parse_f64(s: &str) -> Result<f64, Error> {
    Ok(f64::from_bits(parse_float(s, 64).ok_or_else(|| Error(format!("bad float {s}")))?))
}

fn half(v: f64) -> u16 {
    let b = (v as f32).to_bits();
    let sign = ((b >> 16) & 0x8000) as u16;
    let exp = ((b >> 23) & 0xff) as i32 - 127 + 15;
    let man = b & 0x7f_ffff;
    if exp <= 0 {
        sign
    } else if exp >= 31 {
        sign | 0x7c00
    } else {
        sign | ((exp as u16) << 10) | (man >> 13) as u16
    }
}

/// An f64 as x87's 80 bits.
fn x87(v: f64) -> u128 {
    let b = v.to_bits();
    let sign = (b >> 63) as u128;
    let exp = ((b >> 52) & 0x7ff) as i64;
    let man = b & ((1 << 52) - 1);
    if exp == 0 && man == 0 {
        return sign << 79;
    }
    if exp == 0x7ff {
        return sign << 79 | 0x7fff << 64 | 1 << 63 | u128::from(man) << 11;
    }
    let e = (exp - 1023 + 16383) as u128;
    sign << 79 | e << 64 | 1 << 63 | u128::from(man) << 11
}

/// The bytes of an initializer attribute (`value`) of `t`.
fn attr_img(a: &Attribute<'_>, t: &Type<'_>, layout: &Layout) -> Result<Img, Error> {
    let size = layout.size(t)? as usize;
    let mut bytes = Vec::new();
    match a {
        Attribute::Str { lit, .. } => bytes = unescape(lit),
        Attribute::Bool(b) => bytes = scalar_bytes(u128::from(*b), t, layout)?,
        Attribute::Int { lit, .. } | Attribute::Float { lit, .. } => match layout.shape(t)? {
            Shape::Array(n, e) | Shape::Vector(n, e) => {
                let one = scalar_bytes(elem_bits(lit, &e, layout)?, &e, layout)?;
                for _ in 0..n {
                    bytes.extend_from_slice(&one);
                }
            }
            _ => bytes = scalar_bytes(elem_bits(lit, t, layout)?, t, layout)?,
        },
        a => {
            let elems = numbers(a);
            let (n, e) = match layout.shape(t)? {
                Shape::Array(n, e) | Shape::Vector(n, e) => (n as usize, e),
                _ => (1, t.owned()),
            };
            // arrays of arrays: the innermost scalars
            let mut leaf = e.clone();
            let mut per = 1usize;
            while let Shape::Array(m, inner) | Shape::Vector(m, inner) = layout.shape(&leaf)? {
                per *= m as usize;
                leaf = inner;
            }
            let total = n * per;
            if !(elems.len() == total || elems.len() == 1) {
                return Err(Error(format!("{a} for {t}")));
            }
            for i in 0..total {
                let s = &elems[if elems.len() == 1 { 0 } else { i }];
                bytes.extend(scalar_bytes(elem_bits(s, &leaf, layout)?, &leaf, layout)?);
            }
        }
    }
    bytes.resize(size, 0);
    Ok(Img { bytes, relocs: Vec::new() })
}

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

/// The value one op of an initializer defines.
fn eval(body: &Body<'_>, op: OpId, t: &Type<'static>, vals: &BTreeMap<ValueId, (Img, Type<'static>)>, layout: &Layout) -> Result<Img, Error> {
    let arg = |i: usize| -> Result<&(Img, Type<'static>), Error> { body[op].operands().get(i).and_then(|v| vals.get(v)).ok_or_else(|| Error(format!("operand {i}"))) };
    let size = layout.size(t)? as usize;
    Ok(match &*body[op].name() {
        "llvm.mlir.constant" => attr_img(&body[op].get("value").ok_or_else(|| Error("no value".into()))?, t, layout)?,
        "llvm.mlir.zero" | "llvm.mlir.undef" | "llvm.mlir.poison" => Img { bytes: vec![0; size], relocs: Vec::new() },
        "llvm.mlir.addressof" => {
            let sym = match body[op].get("global_name") {
                Some(Attribute::SymbolRef(p)) => p.first().map(|s| s.trim_matches('"').to_string()).unwrap_or_default(),
                _ => return Err(Error("no global_name".into())),
            };
            Img { bytes: vec![0; size], relocs: vec![DataReloc { offset: 0, symbol: sym, addend: 0 }] }
        }
        "llvm.bitcast" | "llvm.addrspacecast" | "llvm.inttoptr" | "llvm.ptrtoint" | "llvm.zext" | "llvm.sext" | "llvm.trunc" => {
            let (a, at) = arg(0)?;
            let mut img = a.clone();
            if img.relocs.is_empty() && body[op].name() == "llvm.sext" {
                let v = int_of(&img)?;
                img.bytes = scalar_bytes(v as u128, t, layout)?;
            }
            let _ = at;
            img.bytes.resize(size, 0);
            img
        }
        "llvm.getelementptr" => {
            let (a, _) = arg(0)?;
            let elem = match body[op].get("elem_type") {
                Some(Attribute::Type(t)) => t.owned(),
                _ => return Err(Error("no element type".into())),
            };
            let raw: Vec<i64> = body[op].get("rawConstantIndices").as_ref().map(|a| numbers(a).iter().filter_map(|s| parse_int(s)).map(|v| v as i64).collect()).unwrap_or_default();
            let mut dynamic = 1usize;
            let mut off: i64 = 0;
            let mut cur = elem.clone();
            for (k, &idx) in raw.iter().enumerate() {
                let idx = if idx == i64::from(i32::MIN) {
                    let v = int_of(&arg(dynamic)?.0)? as i64;
                    dynamic += 1;
                    v
                } else {
                    idx
                };
                if k == 0 {
                    off += idx * layout.size(&elem)? as i64;
                    continue;
                }
                cur = match layout.shape(&cur)? {
                    Shape::Struct(fields, packed) => {
                        off += layout.offsets(&fields, packed)?[idx as usize] as i64;
                        fields[idx as usize].clone()
                    }
                    Shape::Array(_, e) | Shape::Vector(_, e) => {
                        off += idx * layout.size(&e)? as i64;
                        e
                    }
                    _ => return Err(Error(format!("an index into {cur}"))),
                };
            }
            let mut img = a.clone();
            match img.relocs.first_mut() {
                Some(r) => r.addend += off,
                None => {
                    let v = int_of(&img)? + i128::from(off);
                    img.bytes = scalar_bytes(v as u128, t, layout)?;
                }
            }
            img
        }
        "llvm.insertvalue" => {
            let (agg, at) = arg(0)?;
            let (x, _) = arg(1)?;
            let path: Vec<i64> = body[op].get("position").as_ref().map(|a| numbers(a).iter().filter_map(|s| parse_int(s)).map(|v| v as i64).collect()).unwrap_or_default();
            let mut off = 0u64;
            let mut cur = at.clone();
            for &i in &path {
                cur = match layout.shape(&cur)? {
                    Shape::Struct(fields, packed) => {
                        off += layout.offsets(&fields, packed)?[i as usize];
                        fields[i as usize].clone()
                    }
                    Shape::Array(_, e) | Shape::Vector(_, e) => {
                        off += i as u64 * layout.size(&e)?;
                        e
                    }
                    _ => return Err(Error(format!("no position {i} in {cur}"))),
                };
            }
            let mut img = agg.clone();
            img.bytes.resize(size, 0);
            let n = layout.size(&cur)? as usize;
            let o = off as usize;
            let mut xb = x.bytes.clone();
            xb.resize(n, 0);
            img.bytes[o..o + n].copy_from_slice(&xb);
            img.relocs.retain(|r| r.offset < off || r.offset >= off + n as u64);
            img.relocs.extend(x.relocs.iter().map(|r| DataReloc { offset: r.offset + off, ..r.clone() }));
            img
        }
        n @ ("llvm.add" | "llvm.sub" | "llvm.mul" | "llvm.and" | "llvm.or" | "llvm.xor") => {
            let (a, _) = arg(0)?;
            let (b, _) = arg(1)?;
            // an address plus or minus a number keeps its relocation
            if !a.relocs.is_empty() && b.relocs.is_empty() && matches!(n, "llvm.add" | "llvm.sub") {
                let d = int_of(b)? as i64;
                let mut img = a.clone();
                img.relocs[0].addend += if n == "llvm.add" { d } else { -d };
                return Ok(img);
            }
            let (x, y) = (int_of(a)?, int_of(b)?);
            let v = match n {
                "llvm.add" => x.wrapping_add(y),
                "llvm.sub" => x.wrapping_sub(y),
                "llvm.mul" => x.wrapping_mul(y),
                "llvm.and" => x & y,
                "llvm.or" => x | y,
                _ => x ^ y,
            };
            Img { bytes: scalar_bytes(v as u128, t, layout)?, relocs: Vec::new() }
        }
        other => return Err(Error(format!("{other} in an initializer is not supported"))),
    })
}
