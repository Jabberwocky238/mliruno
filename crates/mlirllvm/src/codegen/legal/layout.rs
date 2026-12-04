//! The sizes, alignments and field offsets of llvm types on a target (LLVM's `DataLayout`): the
//! module's `llvm.data_layout` string over the defaults for the pointer width.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Error, FloatKind, ShapedKind, Type};

/// What a type is, as the layout and the legalization look at it.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Int(u32),
    Float(FloatKind),
    Ptr,
    Void,
    /// Fields and whether packed.
    Struct(Vec<Type<'static>>, bool),
    Array(u64, Type<'static>),
    Vector(u64, Type<'static>),
}

pub struct Layout {
    pub ptr_bytes: u64,
    /// ABI alignment of integers by width (`i64:32` on i386), of floats.
    ints: BTreeMap<u32, u64>,
    floats: BTreeMap<u32, u64>,
    /// Identified structs' bodies, as a type naming one with its body last gave it.
    named: RefCell<BTreeMap<String, (Vec<Type<'static>>, bool)>>,
}

impl Layout {
    /// The layout `spec` (`e-m:o-i64:64-i128:128-n32:64-S128`) gives a target of `ptr_bits`.
    pub fn new(spec: &str, ptr_bits: u32) -> Layout {
        let mut ints: BTreeMap<u32, u64> = [(1, 1), (8, 1), (16, 2), (32, 4), (64, 8), (128, 16)].into_iter().collect();
        let mut floats: BTreeMap<u32, u64> = [(16, 2), (32, 4), (64, 8), (80, 16), (128, 16)].into_iter().collect();
        let mut ptr_bytes = u64::from(ptr_bits / 8);
        // LLVM's own default under a layout string is `i64:32:64` (what i386's leaves as it is)
        if !spec.is_empty() {
            ints.insert(64, 4);
        }
        for part in spec.split('-') {
            let bits = |s: &str| s.split(':').nth(1).and_then(|a| a.parse::<u64>().ok()).map(|b| b / 8);
            if let Some(rest) = part.strip_prefix('i')
                && let Some(w) = rest.split(':').next().and_then(|w| w.parse::<u32>().ok())
                && let Some(a) = bits(rest)
            {
                ints.insert(w, a);
            } else if let Some(rest) = part.strip_prefix('f')
                && let Some(w) = rest.split(':').next().and_then(|w| w.parse::<u32>().ok())
                && let Some(a) = bits(rest)
            {
                floats.insert(w, a);
            } else if let Some(rest) = part.strip_prefix("p:")
                && let Some(s) = rest.split(':').next().and_then(|s| s.parse::<u64>().ok())
            {
                ptr_bytes = s / 8;
            }
        }
        Layout { ptr_bytes, ints, floats, named: RefCell::new(BTreeMap::new()) }
    }

    pub fn shape(&self, t: &Type<'_>) -> Result<Shape, Error> {
        Ok(match t {
            Type::Integer { width, .. } => Shape::Int(*width),
            Type::Index => Shape::Int(64),
            Type::Float(k) => Shape::Float(*k),
            Type::Shaped(s) if s.kind == ShapedKind::Vector => {
                let dims = s.dims().unwrap_or_default();
                Shape::Vector(dims.iter().product::<i64>() as u64, s.elem.owned())
            }
            // `!llvm.vec<n x ptr>`: what the importer writes for vectors of pointers (upstream
            // now writes `vector<n x !llvm.ptr>`, the arm above)
            Type::Extended(e) if e.name == "llvm.vec" => {
                let body = e.body.as_deref().unwrap_or("").trim();
                let body = body.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(body);
                let parsed = body.split_once('x').and_then(|(n, elem)| {
                    let n = n.trim().parse::<u64>().ok()?;
                    let elem = elem.trim();
                    let elem = elem.strip_prefix("!llvm.").unwrap_or(elem);
                    let space = if elem == "ptr" { Some(0) } else { elem.strip_prefix("ptr<").and_then(|a| a.strip_suffix('>')).and_then(|a| a.trim().parse::<u32>().ok()) }?;
                    Some((n, Type::from(LlvmType::Ptr(space))))
                });
                let Some((n, elem)) = parsed else { return Err(Error(format!("values of type {t} are not supported"))) };
                Shape::Vector(n, elem)
            }
            t => match LlvmType::try_from(t) {
                Ok(LlvmType::Ptr(_)) => Shape::Ptr,
                Ok(LlvmType::Void) => Shape::Void,
                Ok(LlvmType::Array(n, e)) => Shape::Array(n, *e),
                Ok(LlvmType::Struct { name, packed, body, .. }) => match (name, body) {
                    (Some(n), Some(b)) => {
                        self.named.borrow_mut().insert(n, (b.clone(), packed));
                        Shape::Struct(b, packed)
                    }
                    (Some(n), None) => {
                        let (b, p) = self.named.borrow().get(&n).cloned().ok_or_else(|| Error(format!("the struct {n:?} has no body")))?;
                        Shape::Struct(b, p)
                    }
                    (None, b) => Shape::Struct(b.unwrap_or_default(), packed),
                },
                _ => return Err(Error(format!("values of type {t} are not supported"))),
            },
        })
    }

    /// The bytes a value of `t` takes in memory, padding to its alignment included (`getTypeAllocSize`).
    pub fn size(&self, t: &Type<'_>) -> Result<u64, Error> {
        let raw = self.store_size(t)?;
        let a = self.align(t)?;
        Ok(raw.div_ceil(a) * a)
    }

    fn store_size(&self, t: &Type<'_>) -> Result<u64, Error> {
        Ok(match self.shape(t)? {
            Shape::Int(w) => u64::from(w).div_ceil(8),
            Shape::Float(k) => float_bits(k) / 8,
            Shape::Ptr => self.ptr_bytes,
            Shape::Void => 0,
            Shape::Struct(fields, packed) => {
                let mut at: u64 = 0;
                for f in &fields {
                    if !packed {
                        let a = self.align(f)?;
                        at = at.div_ceil(a) * a;
                    }
                    at += self.size(f)?;
                }
                at
            }
            Shape::Array(n, e) => n * self.size(&e)?,
            Shape::Vector(n, e) => (n * u64::from(self.bits(&e)?)).div_ceil(8),
        })
    }

    pub fn align(&self, t: &Type<'_>) -> Result<u64, Error> {
        Ok(match self.shape(t)? {
            Shape::Int(w) => self.ints.range(w..).next().map(|(_, a)| *a).unwrap_or_else(|| self.ints.values().copied().max().unwrap_or(8)),
            Shape::Float(k) => self.floats.get(&(float_bits(k) as u32)).copied().unwrap_or(float_bits(k) / 8),
            Shape::Ptr => self.ptr_bytes,
            Shape::Void => 1,
            Shape::Struct(fields, packed) => {
                if packed {
                    1
                } else {
                    let mut a = 1;
                    for f in &fields {
                        a = a.max(self.align(f)?);
                    }
                    a
                }
            }
            Shape::Array(_, e) => self.align(&e)?,
            Shape::Vector(..) => self.store_size(t)?.next_power_of_two().max(1),
        })
    }

    /// The bits of a scalar.
    pub fn bits(&self, t: &Type<'_>) -> Result<u32, Error> {
        Ok(match self.shape(t)? {
            Shape::Int(w) => w,
            Shape::Float(k) => float_bits(k) as u32,
            Shape::Ptr => (self.ptr_bytes * 8) as u32,
            _ => (self.size(t)? * 8) as u32,
        })
    }

    /// Each field's offset in a struct.
    pub fn offsets(&self, fields: &[Type<'_>], packed: bool) -> Result<Vec<u64>, Error> {
        let mut out = Vec::with_capacity(fields.len());
        let mut at: u64 = 0;
        for f in fields {
            if !packed {
                let a = self.align(f)?;
                at = at.div_ceil(a) * a;
            }
            out.push(at);
            at += self.size(f)?;
        }
        Ok(out)
    }
}

pub fn float_bits(k: FloatKind) -> u64 {
    match k {
        FloatKind::F16 | FloatKind::BF16 => 16,
        FloatKind::F32 | FloatKind::TF32 => 32,
        FloatKind::F64 => 64,
        FloatKind::F80 => 80,
        FloatKind::F128 => 128,
        _ => 8,
    }
}
