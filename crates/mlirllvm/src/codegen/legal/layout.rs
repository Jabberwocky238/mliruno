//! The sizes, alignments and field offsets of types on a target (LLVM's `DataLayout`): the
//! module's `target datalayout` string over the defaults for the pointer width.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::ir::{Error, FloatKind, Type};

/// What a type is, as the layout and the legalization look at it: a named struct is its body.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Int(u32),
    Float(FloatKind),
    Ptr,
    Void,
    /// Fields and whether packed.
    Struct(Vec<Type>, bool),
    Array(u64, Type),
    Vector(u64, Type),
}

pub struct Layout {
    pub ptr_bytes: u64,
    /// The ABI and preferred alignments of a pointer (`p:40:64:64`; its size when not given).
    ptr_align: Option<(u64, u64)>,
    /// ABI and preferred alignments of integers by width (`i64:32:64` on i386), of floats.
    ints: BTreeMap<u32, (u64, u64)>,
    floats: BTreeMap<u32, (u64, u64)>,
    /// The preferred alignment of structs (`a:0:64`).
    struct_pref: u64,
    /// `E`: the most significant byte first.
    big_endian: bool,
    /// The native integer widths (`n32:64`).
    legal: Vec<u32>,
    /// The module's named structs' bodies.
    named: BTreeMap<String, Type>,
}

impl Layout {
    /// The layout `spec` (`e-m:o-i64:64-i128:128-n32:64-S128`) gives a target of `ptr_bits`, for
    /// a module of the named types `types`.
    pub fn new(spec: &str, ptr_bits: u32, types: &[(String, Option<Type>)]) -> Layout {
        let mut ints: BTreeMap<u32, (u64, u64)> = [(1, 1), (8, 1), (16, 2), (32, 4), (64, 8), (128, 16)].into_iter().map(|(w, a)| (w, (a, a))).collect();
        let mut floats: BTreeMap<u32, (u64, u64)> = [(16, 2), (32, 4), (64, 8), (80, 16), (128, 16)].into_iter().map(|(w, a)| (w, (a, a))).collect();
        let mut struct_pref = 8;
        let mut big_endian = false;
        let mut ptr_bytes = u64::from(ptr_bits / 8);
        let mut ptr_align = None;
        let mut legal = Vec::new();
        // LLVM's own default under a layout string is `i64:32:64` (what i386's leaves as it is)
        if !spec.is_empty() {
            ints.insert(64, (4, 8));
        }
        for part in spec.split('-') {
            match part {
                "E" => big_endian = true,
                "e" => big_endian = false,
                _ => {}
            }
            // the ABI alignment, and the preferred one (the ABI one when not given)
            let bits = |s: &str| {
                let at = |k: usize| s.split(':').nth(k).and_then(|a| a.parse::<u64>().ok()).map(|b| b / 8);
                let abi = at(1)?;
                Some((abi, at(2).unwrap_or(abi)))
            };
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
            } else if let Some(rest) = part.strip_prefix('n')
                && !rest.starts_with('i')
            {
                legal = rest.split(':').filter_map(|w| w.parse::<u32>().ok()).collect();
            } else if let Some(rest) = part.strip_prefix('a')
                && let Some((_, pref)) = bits(rest)
            {
                struct_pref = pref;
            } else if let Some(rest) = part.strip_prefix("p:")
                && let Some(s) = rest.split(':').next().and_then(|s| s.parse::<u64>().ok())
            {
                ptr_bytes = s / 8;
                ptr_align = bits(rest);
            }
        }
        let named = types.iter().filter_map(|(n, t)| Some((n.clone(), t.clone()?))).collect();
        Layout { ptr_bytes, ptr_align, ints, floats, struct_pref, big_endian, legal, named }
    }

    /// Whether the most significant byte comes first (`isBigEndian`).
    pub(crate) fn big_endian(&self) -> bool {
        self.big_endian
    }

    /// Whether integers of `bits` are native (LLVM's `isLegalInteger`).
    pub(crate) fn legal_int(&self, bits: u64) -> bool {
        self.legal.iter().any(|&w| u64::from(w) == bits)
    }

    pub fn shape(&self, t: &Type) -> Result<Shape, Error> {
        Ok(match t {
            Type::Int(w) => Shape::Int(*w),
            Type::Float(k) => Shape::Float(*k),
            Type::Ptr(_) => Shape::Ptr,
            Type::Void => Shape::Void,
            Type::Array(n, e) => Shape::Array(*n, (**e).clone()),
            Type::Vector { len, scalable: false, elem } => Shape::Vector(u64::from(*len), (**elem).clone()),
            Type::Struct { packed, fields } => Shape::Struct(fields.clone(), *packed),
            Type::Named(n) => match self.named.get(n) {
                Some(body) => self.shape(body)?,
                None => return Err(Error(format!("the struct %{n} has no body"))),
            },
            t => return Err(Error(format!("values of type {t} are not supported"))),
        })
    }

    /// The bytes a value of `t` takes in memory, padding to its alignment included (`getTypeAllocSize`).
    pub fn size(&self, t: &Type) -> Result<u64, Error> {
        let raw = self.store_size(t)?;
        let a = self.align(t)?;
        Ok(raw.div_ceil(a) * a)
    }

    pub(crate) fn store_size(&self, t: &Type) -> Result<u64, Error> {
        Ok(match self.shape(t)? {
            Shape::Int(w) => u64::from(w).div_ceil(8),
            Shape::Float(k) => u64::from(k.bits()) / 8,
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

    /// The ABI alignment of `t` (`getABITypeAlign`).
    pub fn align(&self, t: &Type) -> Result<u64, Error> {
        self.alignment(t, true)
    }

    /// The preferred alignment of `t` (`getPrefTypeAlign`).
    pub(crate) fn pref_align(&self, t: &Type) -> Result<u64, Error> {
        self.alignment(t, false)
    }

    /// LLVM's `getAlignment`: the ABI alignment, or the preferred one.
    fn alignment(&self, t: &Type, abi: bool) -> Result<u64, Error> {
        let pick = |&(a, p): &(u64, u64)| if abi { a } else { p };
        Ok(match self.shape(t)? {
            Shape::Int(w) => self.ints.range(w..).next().or_else(|| self.ints.iter().next_back()).map(|(_, a)| pick(a)).unwrap_or(8),
            Shape::Float(k) => self.floats.get(&k.bits()).map(pick).unwrap_or(u64::from(k.bits()) / 8),
            Shape::Ptr => self.ptr_align.map_or(self.ptr_bytes, |a| pick(&a)),
            Shape::Void => 1,
            Shape::Struct(fields, packed) => {
                if packed && abi {
                    1
                } else {
                    // the struct's own alignment is its fields' ABI ones
                    let mut a = if abi { 1 } else { self.struct_pref };
                    if !packed {
                        for f in &fields {
                            a = a.max(self.align(f)?);
                        }
                    }
                    a
                }
            }
            Shape::Array(_, e) => self.alignment(&e, abi)?,
            Shape::Vector(..) => self.store_size(t)?.next_power_of_two().max(1),
        })
    }

    /// The bits of a scalar.
    pub fn bits(&self, t: &Type) -> Result<u32, Error> {
        Ok(match self.shape(t)? {
            Shape::Int(w) => w,
            Shape::Float(k) => k.bits(),
            Shape::Ptr => (self.ptr_bytes * 8) as u32,
            _ => (self.size(t)? * 8) as u32,
        })
    }

    /// The byte offset of `getelementptr elem, base, indices` (constant indices): the first steps
    /// over whole `elem`s, the others into structs' fields and arrays' and vectors' elements;
    /// with the type it ends on.
    pub fn offset(&self, elem: &Type, indices: &[i64]) -> Result<(i64, Type), Error> {
        let Some((&first, rest)) = indices.split_first() else { return Ok((0, elem.clone())) };
        let mut off = first.wrapping_mul(self.size(elem)? as i64);
        let mut cur = elem.clone();
        for &i in rest {
            cur = match self.shape(&cur)? {
                Shape::Struct(fields, packed) => {
                    let f = usize::try_from(i).ok().filter(|&f| f < fields.len()).ok_or_else(|| Error(format!("no field {i} in {cur}")))?;
                    off += self.offsets(&fields, packed)?[f] as i64;
                    fields[f].clone()
                }
                Shape::Array(_, e) | Shape::Vector(_, e) => {
                    off = off.wrapping_add(i.wrapping_mul(self.size(&e)? as i64));
                    e
                }
                _ => return Err(Error(format!("an index into {cur}"))),
            };
        }
        Ok((off, cur))
    }

    /// Each field's offset in a struct.
    pub fn offsets(&self, fields: &[Type], packed: bool) -> Result<Vec<u64>, Error> {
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

#[cfg(test)]
mod tests {
    use alloc::string::ToString;
    use alloc::vec;

    use super::*;

    const I386: &str = "e-m:e-p:32:32-p270:32:32-p271:32:32-p272:64:64-i128:128-f64:32:64-f80:32-n8:16:32-S128";
    const X86_64: &str = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128";

    fn st(fields: Vec<Type>) -> Type {
        Type::Struct { packed: false, fields }
    }

    #[test]
    fn i64_and_double_are_4_aligned_on_i386() {
        let l = Layout::new(I386, 32, &[]);
        assert_eq!(l.ptr_bytes, 4);
        assert_eq!(l.align(&Type::I64).unwrap(), 4);
        assert_eq!(l.align(&Type::Float(FloatKind::Double)).unwrap(), 4);
        assert_eq!(l.size(&st(vec![Type::I8, Type::I64])).unwrap(), 12);
        assert_eq!(l.size(&Type::Float(FloatKind::X86Fp80)).unwrap(), 12);
    }

    #[test]
    fn struct_offsets_pad_to_each_field() {
        let l = Layout::new(X86_64, 64, &[]);
        assert_eq!(l.offsets(&[Type::I8, Type::I32, Type::I8, Type::PTR], false).unwrap(), vec![0, 4, 8, 16]);
        assert_eq!(l.size(&st(vec![Type::I8, Type::I32, Type::I8, Type::PTR])).unwrap(), 24);
        assert_eq!(l.offsets(&[Type::I8, Type::I32], true).unwrap(), vec![0, 1]);
        assert_eq!(l.size(&Type::Float(FloatKind::X86Fp80)).unwrap(), 16);
    }

    #[test]
    fn a_named_struct_is_its_body() {
        let l = Layout::new(X86_64, 64, &[("struct.P".to_string(), Some(st(vec![Type::I32, Type::Float(FloatKind::Double)]))), ("struct.O".to_string(), None)]);
        let p = Type::Named("struct.P".to_string());
        assert_eq!(l.size(&Type::Array(3, alloc::boxed::Box::new(p))).unwrap(), 48);
        assert_eq!(l.size(&Type::Named("struct.O".to_string())).unwrap_err().0, "the struct %struct.O has no body");
    }

    #[test]
    fn gep_offsets_step_into_fields_and_elements() {
        let l = Layout::new(X86_64, 64, &[]);
        let s = st(vec![Type::I8, Type::Array(4, alloc::boxed::Box::new(Type::I32)), Type::I64]);
        assert_eq!(l.size(&s).unwrap(), 32);
        assert_eq!(l.offset(&s, &[1, 1, 2]).unwrap(), (32 + 4 + 8, Type::I32));
        assert_eq!(l.offset(&s, &[-1]).unwrap().0, -32);
        assert_eq!(l.offset(&s, &[0, 3]).unwrap_err().0, "no field 3 in { i8, [4 x i32], i64 }");
    }

    #[test]
    fn vectors_are_aligned_to_their_size() {
        let l = Layout::new(X86_64, 64, &[]);
        let v = Type::vector(3, Type::I32);
        assert_eq!(l.align(&v).unwrap(), 16);
        assert_eq!(l.size(&v).unwrap(), 16);
        assert_eq!(l.bits(&Type::PTR).unwrap(), 64);
    }
}
