//! What a call and a function's entry take from the source's parameter attributes (`byval`,
//! `sret`, `signext` / `zeroext`) and from the shape of each argument: the scalars an argument is
//! passed as, and an `ArgAbi` for each (`legal.args` / `legal.params`) for the backend to place
//! them by its ABI.
//!
//! - `byval`: the caller copies the struct and passes the copy's words (`ArgAbi::MEMORY`: in the
//!   stack argument area); the callee's parameter is the address of a copy of those words.
//! - `sret`: the pointer is marked (`ArgAbi::SRET`); a function of one returns it, as x86, x86-64
//!   and MIPS callers expect.
//! - `signext` / `zeroext` of an `i8` / `i16`: extended to 32 bits as passed (`Legal::promote`)
//!   or as returned, and marked for a backend that extends it in a register itself.
//! - `<2 x float>` crossing a call as the `double` of its bits (`Legal::pack_v2f32`).

use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{Attribute, Error, FloatKind, Type};

use super::super::{ArgAbi, Shape};
use super::{T, Tr, V, int, int_attr, ptr};

/// The parameter attributes the ABI depends on.
#[derive(Clone, Debug, Default)]
pub(super) struct Attrs {
    pub byval: Option<T>,
    pub sret: bool,
    pub sext: bool,
    pub zext: bool,
    pub align: Option<u64>,
}

impl Attrs {
    /// The attributes in one entry of an `arg_attrs` / `res_attrs` array.
    pub fn of(a: Option<&Attribute<'_>>) -> Self {
        let mut out = Attrs::default();
        let Some(Attribute::Dict(d)) = a else { return out };
        for na in d {
            match (&*na.name, &na.value) {
                ("llvm.byval", Some(Attribute::Type(t))) => out.byval = Some(t.owned()),
                ("llvm.sret", _) => out.sret = true,
                ("llvm.signext", _) => out.sext = true,
                ("llvm.zeroext", _) => out.zext = true,
                ("llvm.align", Some(Attribute::Int { lit, .. })) => out.align = lit.parse().ok(),
                _ => {}
            }
        }
        out
    }

    /// Every entry of `attr` (`arg_attrs`, `res_attrs`) of `op`.
    pub fn list(tr: &Tr<'_, '_>, op: crate::OpId, attr: &str) -> Vec<Self> {
        match tr.body[op].get(attr) {
            Some(Attribute::Array(v)) => v.iter().map(|a| Self::of(Some(a))).collect(),
            _ => Vec::new(),
        }
    }
}

/// How the scalars of a value of some type cross a call: runs of plain scalars, and `<2 x float>`s
/// each packed into a `double` (`Legal::pack_v2f32`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece {
    Plain(usize),
    V2F32,
}

impl Tr<'_, '_> {
    fn pieces(&self, t: &Type<'_>, out: &mut Vec<Piece>) -> Result<(), Error> {
        match self.layout.shape(t)? {
            Shape::Vector(2, e) if self.legal.pack_v2f32 && matches!(e, Type::Float(FloatKind::F32)) => out.push(Piece::V2F32),
            Shape::Struct(fields, _) => {
                for f in &fields {
                    self.pieces(f, out)?;
                }
            }
            Shape::Array(n, e) if self.legal.pack_v2f32 => {
                for _ in 0..n {
                    self.pieces(&e, out)?;
                }
            }
            _ => out.push(Piece::Plain(self.count(t)?)),
        }
        Ok(())
    }

    fn has_v2f32(&self, t: &Type<'_>) -> Result<bool, Error> {
        if !self.legal.pack_v2f32 {
            return Ok(false);
        }
        let mut ps = Vec::new();
        self.pieces(t, &mut ps)?;
        Ok(ps.contains(&Piece::V2F32))
    }

    fn v2f32() -> T {
        Type::vector(&[2], &[], Type::Float(FloatKind::F32))
    }

    /// The scalars of a value of `t` as passed: each `<2 x float>` the `double` of its bits.
    pub(super) fn pack(&mut self, t: &Type<'_>, leaves: &[V]) -> Result<Vec<V>, Error> {
        if !self.has_v2f32(t)? {
            return Ok(leaves.to_vec());
        }
        let mut ps = Vec::new();
        self.pieces(t, &mut ps)?;
        let (mut out, mut at) = (Vec::new(), 0);
        for p in ps {
            match p {
                Piece::Plain(n) => {
                    out.extend_from_slice(&leaves[at..at + n]);
                    at += n;
                }
                Piece::V2F32 => {
                    let d = self.bitcast(&Self::v2f32(), &Type::Float(FloatKind::F64), &leaves[at..at + 2])?;
                    out.extend(d);
                    at += 2;
                }
            }
        }
        Ok(out)
    }

    /// The types of the scalars a value of `t` is passed as (`pack`).
    pub(super) fn packed_types(&self, t: &Type<'_>) -> Result<Vec<T>, Error> {
        let leaves: Vec<T> = self.leaves(t)?.into_iter().map(|(t, _)| t).collect();
        if !self.has_v2f32(t)? {
            return Ok(leaves);
        }
        let mut ps = Vec::new();
        self.pieces(t, &mut ps)?;
        let (mut out, mut at) = (Vec::new(), 0);
        for p in ps {
            match p {
                Piece::Plain(n) => {
                    out.extend_from_slice(&leaves[at..at + n]);
                    at += n;
                }
                Piece::V2F32 => {
                    out.push(Type::Float(FloatKind::F64));
                    at += 2;
                }
            }
        }
        Ok(out)
    }

    /// The inverse of `pack`: the scalars of a value of `t` from those it was passed as.
    pub(super) fn unpack(&mut self, t: &Type<'_>, passed: &[V]) -> Result<Vec<V>, Error> {
        if !self.has_v2f32(t)? {
            return Ok(passed.to_vec());
        }
        let mut ps = Vec::new();
        self.pieces(t, &mut ps)?;
        let (mut out, mut at) = (Vec::new(), 0);
        for p in ps {
            match p {
                Piece::Plain(n) => {
                    out.extend_from_slice(&passed[at..at + n]);
                    at += n;
                }
                Piece::V2F32 => {
                    let v = self.bitcast(&Type::Float(FloatKind::F64), &Self::v2f32(), &passed[at..at + 1])?;
                    out.extend(v);
                    at += 1;
                }
            }
        }
        Ok(out)
    }

    /// The group an argument of `t` (attributes `a`) makes, its scalars to be marked by `flags`.
    fn group(&self, t: &Type<'_>, a: &Attrs, group: u32) -> Result<ArgAbi, Error> {
        let mut flags = 0;
        if a.sret {
            flags |= ArgAbi::SRET;
        }
        if a.sext {
            flags |= ArgAbi::SEXT;
        }
        if a.zext {
            flags |= ArgAbi::ZEXT;
        }
        let shape = self.layout.shape(t)?;
        if matches!(shape, Shape::Struct(..) | Shape::Array(..)) {
            flags |= ArgAbi::COMPOSITE;
            let leaves = self.leaves(t)?;
            let first = leaves.first().map(|l| l.0.clone());
            if (1..=4).contains(&leaves.len()) && matches!(first, Some(Type::Float(_))) && leaves.iter().all(|l| Some(&l.0) == first.as_ref()) {
                flags |= ArgAbi::HFA;
            }
        }
        let size = u32::try_from(self.layout.size(t)?).unwrap_or(u32::MAX);
        let align = u32::try_from(self.layout.align(t)?).unwrap_or(16);
        Ok(ArgAbi { group, size, align, flags })
    }

    /// The scalars a call passes for `v` (of type `t`, attributes `a`), each with its `ArgAbi`.
    pub(super) fn pass(&mut self, v: V, t: &T, a: &Attrs, group: u32, out: &mut Vec<V>, abi: &mut Vec<ArgAbi>) -> Result<(), Error> {
        if let Some(bt) = &a.byval {
            let (words, align, bytes) = self.byval_words(bt, a)?;
            let src = self.get(v)?[0];
            let tmp = self.slot(bytes, align);
            let n = self.cint(int(self.legal.ptr_bits), i128::from(self.layout.size(bt)?));
            self.call("memcpy", &[tmp, src, n], &[ptr()]);
            let w = int(self.legal.reg_bits);
            for k in 0..words {
                let q = self.at(tmp, k * u64::from(self.legal.reg_bits / 8));
                out.push(self.v("llvm.load", &[q], w.clone(), vec![("ordering", int_attr(0, 64))]));
                abi.push(ArgAbi { group, size: bytes as u32, align: align as u32, flags: ArgAbi::MEMORY | ArgAbi::COMPOSITE });
            }
            return Ok(());
        }
        let g = self.group(t, a, group)?;
        let mut leaves = self.get(v)?;
        if let Shape::Int(w) = self.layout.shape(t)?
            && w < 32
            && (a.sext || a.zext)
            && self.legal.promote
        {
            leaves = self.resize(w, 32, a.sext, &leaves);
        }
        let leaves = self.pack(t, &leaves)?;
        for l in leaves {
            out.push(l);
            abi.push(g);
        }
        Ok(())
    }

    /// The words of a `byval` copy of `bt`: how many, the copy's alignment and size.
    fn byval_words(&self, bt: &T, a: &Attrs) -> Result<(u64, u64, u64), Error> {
        let w = u64::from(self.legal.reg_bits / 8);
        let words = self.layout.size(bt)?.div_ceil(w);
        let align = a.align.unwrap_or(self.layout.align(bt)?).max(w);
        Ok((words, align, words * w))
    }

    /// The parameters of an entry block for one of the function's (type `t`, attributes `a`):
    /// adds them to `nb`, and returns what makes the old parameter from them (`entry`).
    pub(super) fn param(&mut self, nb: crate::BlockId, t: &T, a: &Attrs, group: u32, abi: &mut Vec<ArgAbi>) -> Result<Param, Error> {
        if let Some(bt) = &a.byval {
            let (words, align, bytes) = self.byval_words(bt, a)?;
            let args: Vec<V> = (0..words).map(|_| self.body.add_arg(nb, int(self.legal.reg_bits))).collect();
            for _ in 0..words {
                abi.push(ArgAbi { group, size: bytes as u32, align: align as u32, flags: ArgAbi::MEMORY | ArgAbi::COMPOSITE });
            }
            return Ok(Param::Byval { words: args, align, bytes });
        }
        let g = self.group(t, a, group)?;
        let tys = self.packed_types(t)?;
        let args: Vec<V> = tys.into_iter().map(|lt| self.body.add_arg(nb, lt)).collect();
        for _ in &args {
            abi.push(g);
        }
        if self.has_v2f32(t)? {
            return Ok(Param::Packed { ty: t.clone(), args });
        }
        Ok(Param::Plain(args))
    }

    /// The old parameter's scalars from what `param` made, emitted at the entry.
    pub(super) fn entry(&mut self, p: Param) -> Result<Vec<V>, Error> {
        match p {
            Param::Plain(args) => Ok(args),
            Param::Packed { ty, args } => self.unpack(&ty, &args),
            Param::Byval { words, align, bytes } => {
                let tmp = self.slot(bytes, align);
                for (k, w) in words.into_iter().enumerate() {
                    let q = self.at(tmp, k as u64 * u64::from(self.legal.reg_bits / 8));
                    self.emit("llvm.store", &[w, q], &[], vec![("ordering", int_attr(0, 64))], &[]);
                }
                Ok(vec![tmp])
            }
        }
    }
}

/// A parameter as the entry block receives it (`Tr::param`).
pub(super) enum Param {
    Plain(Vec<V>),
    Packed { ty: T, args: Vec<V> },
    Byval { words: Vec<V>, align: u64, bytes: u64 },
}

/// How a function returns: the old result type, extended (`signext` / `zeroext` of an `i8` /
/// `i16`), packed, or the `sret` pointer when it returns nothing.
#[derive(Clone, Debug, Default)]
pub(super) struct Ret {
    pub ty: Option<T>,
    pub ext: Option<bool>,
    pub sret: Option<V>,
}
