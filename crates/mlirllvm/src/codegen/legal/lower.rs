//! The walk `legalize` makes over one function: each block rebuilt, in reverse post-order, from
//! the ops its old ops become; a value of the old function is the list of scalars it became.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, Error, FloatKind, Str, Type};

use super::{ArgAbi, Layout, Legal, Shape, VaList};

#[path = "abi.rs"]
mod abi;
use crate::{BlockId, Body, OpData, OpId, RegionId, ValueId};

type V = ValueId;
type T = Type<'static>;

/// Index of a dynamic `getelementptr` index in `rawConstantIndices`.
const DYNAMIC: i64 = i32::MIN as i64;

/// `llvm.icmp` predicates.
const EQ: i64 = 0;
const NE: i64 = 1;
const SLT: i64 = 2;
const SGT: i64 = 4;
const ULT: i64 = 6;

/// The most scalars one value may become.
const MAX_LEAVES: usize = 4096;

pub struct Tr<'x, 'a> {
    body: &'x mut Body<'a>,
    legal: &'x Legal,
    layout: &'x Layout,
    map: BTreeMap<V, Vec<V>>,
    blocks: BTreeMap<BlockId, BlockId>,
    region: RegionId,
    cur: BlockId,
    loc: Option<Str<'a>>,
    /// The module's `thread_local` globals.
    tls: &'x alloc::collections::BTreeSet<String>,
    /// How the function returns (`abi::Ret`).
    ret: abi::Ret,
}

fn int(w: u32) -> T {
    Type::int(w)
}

fn ptr() -> T {
    LlvmType::ptr()
}

fn i8t() -> T {
    int(8)
}

fn int_attr<'a>(v: i64, w: u32) -> Attribute<'a> {
    Attribute::Int { lit: Str::Owned(format!("{v}")), ty: Some(Type::int(w)) }
}

fn dense<'a>(v: &[i64]) -> Attribute<'a> {
    Attribute::dense_i32(v)
}

/// The numbers of an attribute that lists them (`array<i32: ..>`, `dense<[..]>`, `dense<5>`).
pub(super) fn numbers(a: &Attribute<'_>) -> Vec<String> {
    let text: String = match a {
        Attribute::DenseArray { values, .. } => return values.iter().map(|v| v.to_string()).collect(),
        Attribute::Int { lit, .. } => return vec![String::from(&**lit)],
        Attribute::Bool(b) => return vec![String::from(if *b { "1" } else { "0" })],
        Attribute::Builtin { body, .. } => String::from(&**body),
        Attribute::Extended { ext, .. } => String::from(ext.body.as_deref().unwrap_or("")),
        Attribute::Array(xs) => return xs.iter().map(|x| format!("{x}")).map(|s| s.split(':').next().unwrap_or("").trim().to_string()).collect(),
        a => format!("{a}"),
    };
    let t = text.trim().trim_start_matches('<').trim_end_matches('>');
    t.split(|c| c == ',' || c == '[' || c == ']' || c == '(' || c == ')').map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect()
}

pub(super) fn parse_int(s: &str) -> Option<i128> {
    let s = s.trim();
    match s {
        "true" => return Some(1),
        "false" => return Some(0),
        _ => {}
    }
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return u128::from_str_radix(h, 16).ok().map(|v| v as i128);
    }
    s.parse::<i128>().ok().or_else(|| s.parse::<u128>().ok().map(|v| v as i128))
}

/// A float literal's bits as a float of `bits`.
pub(super) fn parse_float(s: &str, bits: u64) -> Option<u64> {
    let s = s.trim();
    if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        return u64::from_str_radix(h, 16).ok();
    }
    let v: f64 = match s {
        "inf" | "+inf" => f64::INFINITY,
        "-inf" => f64::NEG_INFINITY,
        "nan" => f64::NAN,
        _ => s.parse().ok()?,
    };
    Some(if bits == 32 { u64::from((v as f32).to_bits()) } else { v.to_bits() })
}

/// The C `memory_order` of an llvm `AtomicOrdering`.
fn c_order(o: i64) -> i64 {
    match o {
        4 => 2,
        5 => 3,
        6 => 4,
        7 => 5,
        _ => 0,
    }
}

impl<'x, 'a> Tr<'x, 'a> {
    pub fn run(body: &'x mut Body<'a>, f: OpId, legal: &'x Legal, layout: &'x Layout, tls: &'x alloc::collections::BTreeSet<String>) -> Result<(), Error> {
        let region = body[f].regions()[0];
        let old: Vec<BlockId> = body[region].blocks.iter().copied().collect();
        let order = rpo(body, old[0]);
        let mut tr = Tr { body, legal, layout, map: BTreeMap::new(), blocks: BTreeMap::new(), region, cur: old[0], loc: None, tls, ret: abi::Ret::default() };
        let arg_attrs = abi::Attrs::list(&tr, f, "arg_attrs");
        let res_attrs = abi::Attrs::list(&tr, f, "res_attrs");
        let mut params = Vec::new();
        let mut abis = Vec::new();
        for &b in &order {
            let nb = tr.body.add_block(region, &[]);
            tr.blocks.insert(b, nb);
            let mut words = 0;
            for (i, a) in tr.body[b].args.iter().copied().collect::<Vec<_>>().into_iter().enumerate() {
                let t = tr.body[a].ty.owned();
                if b != old[0] {
                    let mut leaves = Vec::new();
                    for (lt, _) in tr.leaves(&t)? {
                        leaves.push(tr.body.add_arg(nb, lt));
                    }
                    tr.map.insert(a, leaves);
                    continue;
                }
                // the parameters as the arguments are passed (`call_op`): a pair on an even word
                if legal.pairs == super::Pairs::All && tr.pair(&t)? && words % 2 == 1 {
                    tr.body.add_arg(nb, int(legal.reg_bits));
                    abis.push(ArgAbi { group: abis.len() as u32 + 1000, size: legal.reg_bits / 8, align: legal.reg_bits / 8, flags: 0 });
                    words += 1;
                }
                let before = tr.body[nb].args.len();
                let attrs = arg_attrs.get(i).cloned().unwrap_or_default();
                let p = tr.param(nb, &t, &attrs, i as u32, &mut abis)?;
                for k in before..tr.body[nb].args.len() {
                    let lt = tr.body[tr.body[nb].args[k]].ty.owned();
                    words += tr.words(&lt);
                }
                if attrs.sret {
                    tr.ret.sret = tr.body[nb].args.get(before).copied();
                }
                params.push((a, p));
            }
        }
        // the parameters made from what the entry receives
        tr.cur = tr.blocks[&old[0]];
        for (a, p) in params {
            let leaves = tr.entry(p)?;
            tr.map.insert(a, leaves);
        }
        if let Some(Attribute::Type(ft)) = tr.body[f].get("function_type")
            && let Ok(LlvmType::Func { ret, .. }) = LlvmType::try_from(&ft)
        {
            let ret: T = (*ret).clone();
            let r = res_attrs.first().cloned().unwrap_or_default();
            if matches!(tr.layout.shape(&ret)?, Shape::Void) {
                tr.ret.ty = None;
            } else {
                tr.ret.sret = None;
                if let Shape::Int(w) = tr.layout.shape(&ret)?
                    && w < 32
                    && (r.sext || r.zext)
                {
                    tr.ret.ext = Some(r.sext);
                }
                tr.ret.ty = Some(ret);
            }
        }
        for &b in &order {
            tr.cur = tr.blocks[&b];
            for op in tr.body.block_ops(b) {
                tr.loc = tr.body[op].loc().clone();
                let name = tr.body[op].name().to_string();
                tr.op(op).map_err(|e| Error(format!("{name}: {}", e.0)))?;
            }
        }
        let entry = tr.blocks[&old[0]];
        let params: Vec<T> = tr.body[entry].args.iter().map(|&a| tr.body[a].ty.owned()).collect();
        let rets: Vec<T> = match (&tr.ret.ty, tr.ret.sret, tr.ret.ext) {
            (None, Some(_), _) => vec![ptr()],
            (None, None, _) => Vec::new(),
            (Some(_), _, Some(_)) => vec![int(32)],
            (Some(t), _, None) => tr.packed_types(&t.clone())?,
        };
        let body = tr.body;
        let ops: Vec<OpId> = old.iter().flat_map(|&b| body.block_ops(b)).collect();
        for op in ops.into_iter().rev() {
            body.erase(op);
        }
        let keep: Vec<BlockId> = body[region].blocks.iter().copied().filter(|b| !old.contains(b)).collect();
        body[region].blocks = keep.into();
        if let Some(Attribute::Type(ft)) = body[f].get("function_type")
            && let Ok(LlvmType::Func { vararg, .. }) = LlvmType::try_from(&ft)
        {
            let ret = match rets.len() {
                0 => LlvmType::void(),
                1 => rets[0].clone(),
                _ => LlvmType::literal(rets),
            };
            let ft: T = LlvmType::Func { ret: ret.into(), params, vararg }.into();
            body[f].set("function_type", Attribute::Type(ft));
        }
        body[f].remove("arg_attrs");
        body[f].remove("res_attrs");
        body[f].set("legal.params", Attribute::dense_i64(&abis.iter().map(|a| a.encode()).collect::<Vec<_>>()));
        Ok(())
    }

    // ---- types ----

    fn leaves(&self, t: &Type<'_>) -> Result<Vec<(T, u64)>, Error> {
        Self::leaves_of(self.layout, self.legal, t)
    }

    fn leaves_of(layout: &Layout, legal: &Legal, t: &Type<'_>) -> Result<Vec<(T, u64)>, Error> {
        let mut out = Vec::new();
        Self::leaves_at(layout, legal, t, 0, &mut out)?;
        Ok(out)
    }

    fn leaves_at(layout: &Layout, legal: &Legal, t: &Type<'_>, at: u64, out: &mut Vec<(T, u64)>) -> Result<(), Error> {
        if out.len() > MAX_LEAVES {
            return Err(Error(format!("a value of type {t} is too large")));
        }
        let r = legal.reg_bits;
        match layout.shape(t)? {
            Shape::Int(w) if w <= r => out.push((int(w), at)),
            Shape::Int(w) if w <= 2 * r => {
                out.push((int(r), at));
                out.push((int(w - r), at + u64::from(r / 8)));
            }
            Shape::Int(w) => return Err(Error(format!("i{w} is wider than two registers"))),
            Shape::Float(FloatKind::F32) if legal.soft_float => out.push((int(32), at)),
            Shape::Float(FloatKind::F64) if legal.soft_float => Self::leaves_at(layout, legal, &int(64), at, out)?,
            Shape::Float(k @ (FloatKind::F32 | FloatKind::F64)) => out.push((Type::Float(k), at)),
            Shape::Float(k) => return Err(Error(format!("{} is not supported", Type::Float(k)))),
            Shape::Ptr => out.push((ptr(), at)),
            Shape::Void => {}
            Shape::Struct(fields, packed) => {
                let offs = layout.offsets(&fields, packed)?;
                for (f, o) in fields.iter().zip(offs) {
                    Self::leaves_at(layout, legal, f, at + o, out)?;
                }
            }
            Shape::Array(n, e) => {
                let s = layout.size(&e)?;
                for i in 0..n {
                    Self::leaves_at(layout, legal, &e, at + i * s, out)?;
                }
            }
            Shape::Vector(n, e) => {
                let s = u64::from(layout.bits(&e)?).div_ceil(8);
                for i in 0..n {
                    Self::leaves_at(layout, legal, &e, at + i * s, out)?;
                }
            }
        }
        Ok(())
    }

    fn count(&self, t: &Type<'_>) -> Result<usize, Error> {
        Ok(self.leaves(t)?.len())
    }

    /// A vector's lanes and element type.
    fn vector(&self, t: &Type<'_>) -> Result<Option<(usize, T)>, Error> {
        Ok(match self.layout.shape(t)? {
            Shape::Vector(n, e) => Some((n as usize, e)),
            _ => None,
        })
    }

    fn shape(&self, t: &Type<'_>) -> Result<Shape, Error> {
        self.layout.shape(t)
    }

    fn width(&self, t: &Type<'_>) -> Result<u32, Error> {
        self.layout.bits(t)
    }

    fn reg(&self) -> u32 {
        self.legal.reg_bits
    }

    /// Whether `t` is one scalar a register holds as it is.
    fn is_wide(&self, t: &Type<'_>) -> Result<bool, Error> {
        Ok(matches!(self.shape(t)?, Shape::Int(w) if w > self.reg()))
    }

    fn is_soft(&self, t: &Type<'_>) -> Result<bool, Error> {
        Ok(self.legal.soft_float && matches!(self.shape(t)?, Shape::Float(_)))
    }

    fn ty(&self, v: V) -> T {
        self.body[v].ty.owned()
    }

    fn get(&self, v: V) -> Result<Vec<V>, Error> {
        self.map.get(&v).cloned().ok_or_else(|| Error("a value used before it is defined".into()))
    }

    fn set(&mut self, v: V, leaves: Vec<V>) {
        self.map.insert(v, leaves);
    }

    // ---- building ----

    fn emit(&mut self, name: &'static str, ops: &[V], tys: &[T], attrs: Vec<(&str, Attribute<'a>)>, succ: &[BlockId]) -> OpId {
        let mut d = OpData::named(name);
        d.operands = ops.to_vec().into();
        for (k, v) in attrs {
            d.set(k, v);
        }
        d.loc = self.loc.clone();
        let d = d.successors(succ);
        let tys: Vec<Type<'a>> = tys.to_vec();
        let op = self.body.create(d, &tys);
        self.body.insert(op, self.cur, None);
        op
    }

    fn v(&mut self, name: &'static str, ops: &[V], t: T, attrs: Vec<(&str, Attribute<'a>)>) -> V {
        let op = self.emit(name, ops, &[t], attrs, &[]);
        self.body[op].results[0]
    }

    fn cint(&mut self, t: T, v: i128) -> V {
        if matches!(self.shape(&t), Ok(Shape::Ptr)) {
            return self.v("llvm.mlir.zero", &[], t, vec![]);
        }
        let w = self.width(&t).unwrap_or(64);
        let v = if w >= 128 { v } else { (v << (128 - w)) >> (128 - w) };
        let a = Attribute::integer(v, t.clone());
        self.v("llvm.mlir.constant", &[], t, vec![("value", a)])
    }

    fn cfloat(&mut self, t: T, bits: u64) -> V {
        let lit = if self.width(&t).unwrap_or(64) == 32 { format!("0x{bits:08X}") } else { format!("0x{bits:016X}") };
        let a = Attribute::Float { lit: Str::Owned(lit), ty: Some(t.clone()) };
        self.v("llvm.mlir.constant", &[], t, vec![("value", a)])
    }

    /// The scalars of `t` holding `bits` (an integer's, a float's).
    fn consts(&mut self, t: &T, bits: u128) -> Result<Vec<V>, Error> {
        let mut out = Vec::new();
        for (lt, off) in self.leaves(t)? {
            let w = self.width(&lt)?;
            let part = bits >> (8 * off).min(127);
            let part = if w >= 128 { part } else { part & ((1u128 << w) - 1) };
            out.push(match self.shape(&lt)? {
                Shape::Float(_) => self.cfloat(lt, part as u64),
                _ => self.cint(lt, part as i128),
            });
        }
        Ok(out)
    }

    fn zeros(&mut self, t: &T) -> Result<Vec<V>, Error> {
        let mut out = Vec::new();
        for (lt, _) in self.leaves(t)? {
            out.push(match self.shape(&lt)? {
                Shape::Float(_) => self.cfloat(lt, 0),
                _ => self.cint(lt, 0),
            });
        }
        Ok(out)
    }

    fn call(&mut self, callee: &str, args: &[V], rets: &[T]) -> Vec<V> {
        let attrs = vec![
            ("callee", Attribute::SymbolRef(vec![Str::Owned(String::from(callee))])),
            ("operandSegmentSizes", dense(&[args.len() as i64, 0])),
            ("op_bundle_sizes", dense(&[])),
        ];
        let op = self.emit("llvm.call", args, rets, attrs, &[]);
        self.body[op].results.iter().copied().collect()
    }

    fn icmp1(&mut self, pred: i64, a: V, b: V) -> V {
        self.v("llvm.icmp", &[a, b], int(1), vec![("predicate", int_attr(pred, 64))])
    }

    fn op2(&mut self, name: &'static str, a: V, b: V) -> V {
        let t = self.ty(a);
        self.v(name, &[a, b], t, vec![])
    }

    fn sel1(&mut self, c: V, a: V, b: V) -> V {
        let t = self.ty(a);
        self.v("llvm.select", &[c, a, b], t, vec![])
    }

    fn sel(&mut self, c: V, a: &[V], b: &[V]) -> Vec<V> {
        a.iter().zip(b).map(|(&x, &y)| self.sel1(c, x, y)).collect()
    }

    /// `p` plus `off` bytes.
    fn at(&mut self, p: V, off: u64) -> V {
        if off == 0 {
            return p;
        }
        self.v("llvm.getelementptr", &[p], ptr(), vec![("elem_type", Attribute::Type(i8t())), ("rawConstantIndices", dense(&[off as i64]))])
    }

    fn at_dyn(&mut self, p: V, off: V) -> V {
        self.v("llvm.getelementptr", &[p, off], ptr(), vec![("elem_type", Attribute::Type(i8t())), ("rawConstantIndices", dense(&[DYNAMIC]))])
    }

    fn load_leaves(&mut self, t: &T, p: V) -> Result<Vec<V>, Error> {
        let mut out = Vec::new();
        for (lt, off) in self.leaves(t)? {
            let q = self.at(p, off);
            out.push(self.v("llvm.load", &[q], lt, vec![("ordering", int_attr(0, 64))]));
        }
        Ok(out)
    }

    fn store_leaves(&mut self, t: &T, vals: &[V], p: V) -> Result<(), Error> {
        for ((_, off), &v) in self.leaves(t)?.into_iter().zip(vals) {
            let q = self.at(p, off);
            self.emit("llvm.store", &[v, q], &[], vec![("ordering", int_attr(0, 64))], &[]);
        }
        Ok(())
    }

    /// A frame area of `bytes`.
    fn slot(&mut self, bytes: u64, align: u64) -> V {
        let one = self.cint(int(32), 1);
        let ty: T = LlvmType::array(bytes.max(1), i8t());
        self.v("llvm.alloca", &[one], ptr(), vec![("elem_type", Attribute::Type(ty)), ("alignment", int_attr(align.max(1) as i64, 64))])
    }

    /// The integer `v` of `w` bits at the width of a pointer.
    fn to_ptr_int(&mut self, leaves: &[V], w: u32) -> V {
        let p = self.legal.ptr_bits;
        let x = leaves[0];
        let xw = self.width(&self.ty(x)).unwrap_or(w);
        match xw.cmp(&p) {
            core::cmp::Ordering::Equal => x,
            core::cmp::Ordering::Less => self.v("llvm.sext", &[x], int(p), vec![]),
            core::cmp::Ordering::Greater => self.v("llvm.trunc", &[x], int(p), vec![]),
        }
    }

    // ---- the ops ----

    fn op(&mut self, op: OpId) -> Result<(), Error> {
        let name = self.body[op].name().to_string();
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let outs: Vec<V> = self.body[op].results.iter().copied().collect();
        match name.as_str() {
            "llvm.mlir.constant" => self.constant(op),
            // `ub.poison` is what `remove-dead-values` leaves for a value no one reads
            "llvm.mlir.zero" | "llvm.mlir.undef" | "llvm.mlir.poison" | "ub.poison" => {
                let t = self.ty(outs[0]);
                let z = self.zeros(&t)?;
                self.set(outs[0], z);
                Ok(())
            }
            "llvm.add" | "llvm.sub" | "llvm.mul" | "llvm.and" | "llvm.or" | "llvm.xor" | "llvm.shl" | "llvm.lshr" | "llvm.ashr" | "llvm.sdiv" | "llvm.udiv" | "llvm.srem" | "llvm.urem" | "llvm.fadd" | "llvm.fsub" | "llvm.fmul" | "llvm.fdiv" | "llvm.frem" => {
                let t = self.ty(outs[0]);
                let (a, b) = (self.get(ins[0])?, self.get(ins[1])?);
                let r = self.bin(&name, &t, &a, &b)?;
                self.set(outs[0], r);
                Ok(())
            }
            "llvm.fneg" => {
                let t = self.ty(outs[0]);
                let a = self.get(ins[0])?;
                let r = self.fneg(&t, &a)?;
                self.set(outs[0], r);
                Ok(())
            }
            "llvm.icmp" | "llvm.fcmp" => {
                let p = self.pred(op)?;
                let t = self.ty(ins[0]);
                let (a, b) = (self.get(ins[0])?, self.get(ins[1])?);
                let r = if name == "llvm.icmp" { self.icmp(p, &t, &a, &b)? } else { self.fcmp(p, &t, &a, &b)? };
                self.set(outs[0], r);
                Ok(())
            }
            "llvm.select" => {
                let (c, a, b) = (self.get(ins[0])?, self.get(ins[1])?, self.get(ins[2])?);
                let r = if c.len() == 1 {
                    self.sel(c[0], &a, &b)
                } else {
                    let k = a.len() / c.len();
                    let mut r = Vec::new();
                    for (i, &ci) in c.iter().enumerate() {
                        r.extend(self.sel(ci, &a[i * k..(i + 1) * k], &b[i * k..(i + 1) * k]));
                    }
                    r
                };
                self.set(outs[0], r);
                Ok(())
            }
            "llvm.zext" | "llvm.sext" | "llvm.trunc" | "llvm.ptrtoint" | "llvm.inttoptr" | "llvm.sitofp" | "llvm.uitofp" | "llvm.fptosi" | "llvm.fptoui" | "llvm.fpext" | "llvm.fptrunc" => {
                let (from, to) = (self.ty(ins[0]), self.ty(outs[0]));
                let a = self.get(ins[0])?;
                let r = self.cast(&name, &from, &to, &a)?;
                self.set(outs[0], r);
                Ok(())
            }
            "llvm.bitcast" => {
                let (from, to) = (self.ty(ins[0]), self.ty(outs[0]));
                let a = self.get(ins[0])?;
                let r = self.bitcast(&from, &to, &a)?;
                self.set(outs[0], r);
                Ok(())
            }
            "llvm.freeze" => {
                let a = self.get(ins[0])?;
                self.set(outs[0], a);
                Ok(())
            }
            "llvm.load" => self.load(op),
            "llvm.store" => self.store(op),
            "llvm.getelementptr" => self.gep(op),
            "llvm.alloca" => self.alloca(op),
            "llvm.call" => self.call_op(op),
            "llvm.call_intrinsic" => self.intrinsic(op),
            "llvm.return" => {
                let mut vals = Vec::new();
                for &v in &ins {
                    vals.extend(self.get(v)?);
                }
                match (self.ret.ty.clone(), self.ret.sret, self.ret.ext) {
                    (None, Some(p), _) => vals = vec![p],
                    (Some(t), _, Some(signed)) => {
                        if let Shape::Int(w) = self.layout.shape(&t)? {
                            vals = self.resize(w, 32, signed, &vals);
                        }
                    }
                    (Some(t), _, None) => vals = self.pack(&t, &vals)?,
                    _ => {}
                }
                self.emit("llvm.return", &vals, &[], vec![], &[]);
                Ok(())
            }
            "llvm.br" => {
                let to = self.target(self.body[op].successors()[0])?;
                let mut vals = Vec::new();
                for &v in &ins {
                    vals.extend(self.get(v)?);
                }
                self.emit("llvm.br", &vals, &[], vec![], &[to]);
                Ok(())
            }
            "llvm.cond_br" => self.cond_br(op),
            "llvm.switch" => self.switch(op),
            "llvm.extractvalue" => {
                let t = self.ty(ins[0]);
                let path = self.positions(op, "position")?;
                let (s, n) = self.range(&t, &path)?;
                let a = self.get(ins[0])?;
                self.set(outs[0], a[s..s + n].to_vec());
                Ok(())
            }
            "llvm.insertvalue" => {
                let t = self.ty(ins[0]);
                let path = self.positions(op, "position")?;
                let (s, n) = self.range(&t, &path)?;
                let mut a = self.get(ins[0])?;
                let x = self.get(ins[1])?;
                if x.len() != n {
                    return Err(Error("an inserted value of the wrong size".into()));
                }
                a.splice(s..s + n, x);
                self.set(outs[0], a);
                Ok(())
            }
            "llvm.extractelement" => {
                let t = self.ty(ins[0]);
                let (n, e) = self.vector(&t)?.ok_or_else(|| Error("extractelement of a scalar".into()))?;
                let k = self.count(&e)?;
                let a = self.get(ins[0])?;
                let r = match self.const_of(ins[1]) {
                    Some(i) => a[i as usize * k..(i as usize + 1) * k].to_vec(),
                    None => {
                        let idx = self.get(ins[1])?[0];
                        let it = self.ty(idx);
                        let mut r = a[..k].to_vec();
                        for i in 1..n {
                            let ci = self.cint(it.clone(), i as i128);
                            let c = self.icmp1(EQ, idx, ci);
                            r = self.sel(c, &a[i * k..(i + 1) * k], &r);
                        }
                        r
                    }
                };
                self.set(outs[0], r);
                Ok(())
            }
            "llvm.insertelement" => {
                let t = self.ty(ins[0]);
                let (n, e) = self.vector(&t)?.ok_or_else(|| Error("insertelement into a scalar".into()))?;
                let k = self.count(&e)?;
                let mut a = self.get(ins[0])?;
                let x = self.get(ins[1])?;
                match self.const_of(ins[2]) {
                    Some(i) => {
                        let i = i as usize;
                        a.splice(i * k..(i + 1) * k, x);
                    }
                    None => {
                        let idx = self.get(ins[2])?[0];
                        let it = self.ty(idx);
                        for i in 0..n {
                            let ci = self.cint(it.clone(), i as i128);
                            let c = self.icmp1(EQ, idx, ci);
                            let lane = self.sel(c, &x, &a[i * k..(i + 1) * k]);
                            a.splice(i * k..(i + 1) * k, lane);
                        }
                    }
                }
                self.set(outs[0], a);
                Ok(())
            }
            "llvm.shufflevector" => {
                let t = self.ty(ins[0]);
                let (_, e) = self.vector(&t)?.ok_or_else(|| Error("shufflevector of scalars".into()))?;
                let k = self.count(&e)?;
                let mut all = self.get(ins[0])?;
                all.extend(self.get(ins[1])?);
                let mask = self.positions(op, "mask")?;
                let mut r = Vec::new();
                for m in mask {
                    if m < 0 {
                        r.extend(self.zeros(&e)?);
                    } else {
                        let m = m as usize;
                        r.extend_from_slice(&all[m * k..(m + 1) * k]);
                    }
                }
                self.set(outs[0], r);
                Ok(())
            }
            "llvm.mlir.addressof" if self.body[op].get("global_name").as_ref().and_then(|a| crate::Attrs::as_symbol(a).ok()).is_some_and(|g| self.tls.contains(g)) => {
                let g = self.body[op].get("global_name").expect("a global");
                let p = self.v("llvm.intr.threadlocal.address", &[], ptr(), vec![("global_name", g)]);
                self.set(outs[0], vec![p]);
                Ok(())
            }
            "llvm.atomicrmw" => self.atomicrmw(op),
            "llvm.cmpxchg" => self.cmpxchg(op),
            "llvm.va_arg" => self.va_arg(op),
            "llvm.invoke" | "llvm.landingpad" | "llvm.resume" => Err(Error("exceptions are not supported yet".into())),
            _ => self.keep(op),
        }
    }

    /// The op as it is, on its operands' scalars: each operand and result one scalar.
    fn keep(&mut self, op: OpId) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let outs: Vec<V> = self.body[op].results.iter().copied().collect();
        let mut vals = Vec::new();
        for &v in &ins {
            let l = self.get(v)?;
            if l.len() != 1 || self.ty(l[0]) != self.ty(v) {
                return Err(Error(format!("an operand of type {} is not supported", self.ty(v))));
            }
            vals.push(l[0]);
        }
        let mut tys = Vec::new();
        for &r in &outs {
            let t = self.ty(r);
            let l = self.leaves(&t)?;
            if l.len() != 1 || l[0].0 != t {
                return Err(Error(format!("a result of type {t} is not supported")));
            }
            tys.push(t);
        }
        if !self.body[op].successors().is_empty() || !self.body[op].regions().is_empty() {
            return Err(Error("successors or regions are not supported".into()));
        }
        let mut d = op_data(self.body, op);
        d.operands = vals.into();
        let tys: Vec<Type<'a>> = tys;
        let n = self.body.create(d, &tys);
        self.body.insert(n, self.cur, None);
        for (i, &r) in outs.iter().enumerate() {
            let nr = self.body[n].results[i];
            self.set(r, vec![nr]);
        }
        Ok(())
    }

    fn target(&self, b: BlockId) -> Result<BlockId, Error> {
        self.blocks.get(&b).copied().ok_or_else(|| Error("a branch to a block left out".into()))
    }

    fn pred(&self, op: OpId) -> Result<i64, Error> {
        let a = self.body[op].get("predicate").ok_or_else(|| Error("no predicate".into()))?;
        numbers(&a).first().and_then(|s| parse_int(s)).map(|v| v as i64).ok_or_else(|| Error(format!("bad predicate {a}")))
    }

    fn positions(&self, op: OpId, attr: &str) -> Result<Vec<i64>, Error> {
        let a = self.body[op].get(attr).ok_or_else(|| Error(format!("no {attr}")))?;
        numbers(&a).iter().map(|s| parse_int(s).map(|v| v as i64).ok_or_else(|| Error(format!("bad {attr} {s}")))).collect()
    }

    /// The value of the constant integer an op of the old function defines.
    fn const_of(&self, v: V) -> Option<i128> {
        let d = self.body.def_op(v)?;
        if self.body[d].name() != "llvm.mlir.constant" {
            return None;
        }
        match self.body[d].get("value")? {
            Attribute::Bool(b) => Some(i128::from(b)),
            Attribute::Int { lit, .. } => parse_int(&lit),
            _ => None,
        }
    }

    /// Where the scalars of the part of `t` at `path` start, and how many there are.
    fn range(&self, t: &T, path: &[i64]) -> Result<(usize, usize), Error> {
        let mut start = 0;
        let mut cur = t.clone();
        for &i in path {
            let i = i as usize;
            cur = match self.shape(&cur)? {
                Shape::Struct(fields, _) => {
                    for f in &fields[..i] {
                        start += self.count(f)?;
                    }
                    fields[i].clone()
                }
                Shape::Array(_, e) | Shape::Vector(_, e) => {
                    start += i * self.count(&e)?;
                    e
                }
                _ => return Err(Error(format!("no position {i} in {cur}"))),
            };
        }
        Ok((start, self.count(&cur)?))
    }

    fn constant(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.body[op].results[0];
        let t = self.ty(r);
        let value = self.body[op].get("value").ok_or_else(|| Error("no value".into()))?;
        let leaves = self.leaves(&t)?;
        if leaves.len() == 1 && leaves[0].0 == t {
            return self.keep(op);
        }
        // a scalar's bits, or each element of a vector or array
        let elems: Vec<String> = match &value {
            Attribute::Bool(b) => vec![String::from(if *b { "1" } else { "0" })],
            Attribute::Int { lit, .. } | Attribute::Float { lit, .. } => vec![String::from(&**lit)],
            Attribute::Str { lit, .. } => {
                let bytes = unescape(&lit);
                bytes.iter().map(|b| format!("{b}")).collect()
            }
            a => numbers(a),
        };
        let (n, e) = match self.shape(&t)? {
            Shape::Vector(n, e) | Shape::Array(n, e) => (n as usize, e),
            _ => (1, t.clone()),
        };
        if !(elems.len() == n || elems.len() == 1) {
            return Err(Error(format!("constant {value} of {t}")));
        }
        let mut out = Vec::new();
        for i in 0..n {
            let s = &elems[if elems.len() == 1 { 0 } else { i }];
            let bits: u128 = match self.shape(&e)? {
                Shape::Float(k) => u128::from(parse_float(s, super::float_bits(k)).ok_or_else(|| Error(format!("bad float {s}")))?),
                _ => parse_int(s).ok_or_else(|| Error(format!("bad integer {s}")))? as u128,
            };
            out.extend(self.consts(&e, bits)?);
        }
        self.set(r, out);
        Ok(())
    }

    // ---- arithmetic ----

    fn bin(&mut self, name: &str, t: &T, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.bin(name, &e, &a[i * k..(i + 1) * k], &b[i * k..(i + 1) * k])?);
            }
            return Ok(out);
        }
        if self.is_wide(t)? {
            return self.wide_bin(name, self.width(t)?, a, b);
        }
        if let Shape::Float(k) = self.shape(t)? {
            if name == "llvm.frem" {
                let f = if k == FloatKind::F32 { "fmodf" } else { "fmod" };
                let rets: Vec<T> = self.leaves(t)?.into_iter().map(|(t, _)| t).collect();
                let mut args = a.to_vec();
                args.extend_from_slice(b);
                return Ok(self.call(f, &args, &rets));
            }
            if self.legal.soft_float {
                let base = match name {
                    "llvm.fadd" => "add",
                    "llvm.fsub" => "sub",
                    "llvm.fmul" => "mul",
                    "llvm.fdiv" => "div",
                    _ => return Err(Error(format!("{name} without an FPU"))),
                };
                let f = format!("__{base}{}f3", if k == FloatKind::F32 { "s" } else { "d" });
                let rets: Vec<T> = self.leaves(t)?.into_iter().map(|(t, _)| t).collect();
                let mut args = a.to_vec();
                args.extend_from_slice(b);
                return Ok(self.call(&f, &args, &rets));
            }
        }
        let n = op_name(name)?;
        Ok(vec![self.v(n, &[a[0], b[0]], t.clone(), vec![])])
    }

    fn wide_bin(&mut self, name: &str, w: u32, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        let r = self.reg();
        let (lt, ht) = (int(r), int(w - r));
        Ok(match name {
            "llvm.and" | "llvm.or" | "llvm.xor" => {
                let n = op_name(name)?;
                vec![self.v(n, &[a[0], b[0]], lt, vec![]), self.v(n, &[a[1], b[1]], ht, vec![])]
            }
            "llvm.add" => {
                let lo = self.op2("llvm.add", a[0], b[0]);
                let c = self.icmp1(ULT, lo, a[0]);
                let c = self.v("llvm.zext", &[c], ht.clone(), vec![]);
                let hi = self.op2("llvm.add", a[1], b[1]);
                let hi = self.op2("llvm.add", hi, c);
                vec![lo, hi]
            }
            "llvm.sub" => {
                let lo = self.op2("llvm.sub", a[0], b[0]);
                let c = self.icmp1(ULT, a[0], b[0]);
                let c = self.v("llvm.zext", &[c], ht.clone(), vec![]);
                let hi = self.op2("llvm.sub", a[1], b[1]);
                let hi = self.op2("llvm.sub", hi, c);
                vec![lo, hi]
            }
            _ => {
                if w != 2 * r {
                    return Err(Error(format!("{name} of i{w}")));
                }
                let base = match name {
                    "llvm.mul" => "mul",
                    "llvm.sdiv" => "div",
                    "llvm.udiv" => "udiv",
                    "llvm.srem" => "mod",
                    "llvm.urem" => "umod",
                    "llvm.shl" => "ashl",
                    "llvm.lshr" => "lshr",
                    "llvm.ashr" => "ashr",
                    _ => return Err(Error(format!("{name} of i{w}"))),
                };
                let f = format!("__{base}{}i3", if w == 128 { "t" } else { "d" });
                if matches!(name, "llvm.shl" | "llvm.lshr" | "llvm.ashr") {
                    let amt = if r == 32 { b[0] } else { self.v("llvm.trunc", &[b[0]], int(32), vec![]) };
                    self.call(&f, &[a[0], a[1], amt], &[lt, ht])
                } else {
                    self.call(&f, &[a[0], a[1], b[0], b[1]], &[lt, ht])
                }
            }
        })
    }

    fn fneg(&mut self, t: &T, a: &[V]) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.fneg(&e, &a[i * k..(i + 1) * k])?);
            }
            return Ok(out);
        }
        if self.is_soft(t)? {
            let mut out = a.to_vec();
            let top = *out.last().ok_or_else(|| Error("fneg of nothing".into()))?;
            let tt = self.ty(top);
            let w = self.width(&tt)?;
            let m = self.cint(tt, 1i128 << (w - 1));
            let last = out.len() - 1;
            out[last] = self.op2("llvm.xor", top, m);
            return Ok(out);
        }
        Ok(vec![self.v("llvm.fneg", &[a[0]], t.clone(), vec![])])
    }

    fn icmp(&mut self, p: i64, t: &T, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.icmp(p, &e, &a[i * k..(i + 1) * k], &b[i * k..(i + 1) * k])?);
            }
            return Ok(out);
        }
        if a.len() == 2 {
            if p == EQ || p == NE {
                let x = self.op2("llvm.xor", a[0], b[0]);
                let y = self.op2("llvm.xor", a[1], b[1]);
                let y = if self.ty(y) == self.ty(x) { y } else { self.v("llvm.zext", &[y], self.ty(x), vec![]) };
                let o = self.op2("llvm.or", x, y);
                let z = self.cint(self.ty(o), 0);
                return Ok(vec![self.icmp1(p, o, z)]);
            }
            let unsigned = if (2..=5).contains(&p) { p + 4 } else { p };
            let same = self.icmp1(EQ, a[1], b[1]);
            let lo = self.icmp1(unsigned, a[0], b[0]);
            let hi = self.icmp1(p, a[1], b[1]);
            return Ok(vec![self.sel1(same, lo, hi)]);
        }
        Ok(vec![self.icmp1(p, a[0], b[0])])
    }

    fn fcmp(&mut self, p: i64, t: &T, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.fcmp(p, &e, &a[i * k..(i + 1) * k], &b[i * k..(i + 1) * k])?);
            }
            return Ok(out);
        }
        if !self.is_soft(t)? {
            return Ok(vec![self.v("llvm.fcmp", &[a[0], b[0]], int(1), vec![("predicate", int_attr(p, 64))])]);
        }
        let s = if matches!(self.shape(t)?, Shape::Float(FloatKind::F32)) { "sf2" } else { "df2" };
        let mut args = a.to_vec();
        args.extend_from_slice(b);
        // the libcall and how its result compares with 0
        let test = |tr: &mut Self, f: &str, pred: i64| {
            let r = tr.call(&format!("__{f}{s}"), &args, &[int(32)])[0];
            let z = tr.cint(int(32), 0);
            tr.icmp1(pred, r, z)
        };
        const SLE: i64 = 3;
        const SGE: i64 = 5;
        Ok(vec![match p {
            0 => self.cint(int(1), 0),
            15 => self.cint(int(1), 1),
            1 => test(self, "eq", EQ),
            2 => test(self, "gt", SGT),
            3 => test(self, "ge", SGE),
            4 => test(self, "lt", SLT),
            5 => test(self, "le", SLE),
            6 => {
                let o = test(self, "unord", EQ);
                let n = test(self, "ne", NE);
                self.op2("llvm.and", o, n)
            }
            7 => test(self, "unord", EQ),
            8 => {
                let u = test(self, "unord", NE);
                let e = test(self, "eq", EQ);
                self.op2("llvm.or", u, e)
            }
            9 => test(self, "le", SGT),
            10 => test(self, "lt", SGE),
            11 => test(self, "ge", SLT),
            12 => test(self, "gt", SLE),
            13 => test(self, "ne", NE),
            14 => test(self, "unord", NE),
            p => return Err(Error(format!("fcmp predicate {p}"))),
        }])
    }

    /// An integer of `fw` bits as one of `tw`.
    fn resize(&mut self, fw: u32, tw: u32, signed: bool, a: &[V]) -> Vec<V> {
        let r = self.reg();
        if fw == tw {
            return a.to_vec();
        }
        match (fw <= r, tw <= r) {
            (true, true) => {
                let n = if tw > fw {
                    if signed { "llvm.sext" } else { "llvm.zext" }
                } else {
                    "llvm.trunc"
                };
                vec![self.v(n, &[a[0]], int(tw), vec![])]
            }
            (true, false) => {
                let lo = if fw < r { self.v(if signed { "llvm.sext" } else { "llvm.zext" }, &[a[0]], int(r), vec![]) } else { a[0] };
                let hi = if signed {
                    let s = self.cint(int(r), i128::from(r - 1));
                    self.op2("llvm.ashr", lo, s)
                } else {
                    self.cint(int(r), 0)
                };
                let hi = if tw - r < r { self.v("llvm.trunc", &[hi], int(tw - r), vec![]) } else { hi };
                vec![lo, hi]
            }
            (false, true) => {
                if tw < r {
                    vec![self.v("llvm.trunc", &[a[0]], int(tw), vec![])]
                } else {
                    vec![a[0]]
                }
            }
            (false, false) => {
                let hi = self.resize(fw - r, tw - r, signed, &a[1..]);
                vec![a[0], hi[0]]
            }
        }
    }

    fn cast(&mut self, name: &str, from: &T, to: &T, a: &[V]) -> Result<Vec<V>, Error> {
        if let (Some((n, fe)), Some((_, te))) = (self.vector(from)?, self.vector(to)?) {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.cast(name, &fe, &te, &a[i * k..(i + 1) * k])?);
            }
            return Ok(out);
        }
        let (fs, ts) = (self.shape(from)?, self.shape(to)?);
        let r = self.reg();
        let rets = |tr: &Self, t: &T| -> Result<Vec<T>, Error> { Ok(tr.leaves(t)?.into_iter().map(|(t, _)| t).collect()) };
        Ok(match name {
            "llvm.zext" | "llvm.sext" | "llvm.trunc" => {
                let (Shape::Int(fw), Shape::Int(tw)) = (fs, ts) else { return Err(Error(format!("{name} from {from} to {to}"))) };
                self.resize(fw, tw, name == "llvm.sext", a)
            }
            "llvm.ptrtoint" => {
                let Shape::Int(w) = ts else { return Err(Error(format!("ptrtoint to {to}"))) };
                let p = self.legal.ptr_bits;
                if w <= r {
                    vec![self.v("llvm.ptrtoint", &[a[0]], int(w), vec![])]
                } else {
                    let lo = self.v("llvm.ptrtoint", &[a[0]], int(p), vec![]);
                    self.resize(p, w, false, &[lo])
                }
            }
            "llvm.inttoptr" => vec![self.v("llvm.inttoptr", &[a[0]], ptr(), vec![])],
            "llvm.sitofp" | "llvm.uitofp" => {
                let (Shape::Int(w), Shape::Float(k)) = (fs, ts) else { return Err(Error(format!("{name} from {from} to {to}"))) };
                if !self.legal.soft_float && w <= r {
                    return Ok(vec![self.v(if name == "llvm.sitofp" { "llvm.sitofp" } else { "llvm.uitofp" }, &[a[0]], to.clone(), vec![])]);
                }
                let signed = name == "llvm.sitofp";
                let (ew, src) = if w <= 32 { (32, "si") } else if w <= 64 { (64, "di") } else { (128, "ti") };
                let x = self.resize(w, ew, signed, a);
                let f = format!("__float{}{src}{}", if signed { "" } else { "un" }, fsuffix(k));
                let rt = rets(self, to)?;
                self.call(&f, &x, &rt)
            }
            "llvm.fptosi" | "llvm.fptoui" => {
                let (Shape::Float(k), Shape::Int(w)) = (fs, ts) else { return Err(Error(format!("{name} from {from} to {to}"))) };
                if !self.legal.soft_float && w <= r {
                    return Ok(vec![self.v(if name == "llvm.fptosi" { "llvm.fptosi" } else { "llvm.fptoui" }, &[a[0]], to.clone(), vec![])]);
                }
                let signed = name == "llvm.fptosi";
                let (ew, dst) = if w <= 32 { (32, "si") } else if w <= 64 { (64, "di") } else { (128, "ti") };
                let f = format!("__fix{}{}{dst}", if signed { "" } else { "uns" }, fsuffix(k));
                let rt = rets(self, &int(ew))?;
                let x = self.call(&f, a, &rt);
                self.resize(ew, w, signed, &x)
            }
            "llvm.fpext" | "llvm.fptrunc" => {
                if !self.legal.soft_float {
                    return Ok(vec![self.v(if name == "llvm.fpext" { "llvm.fpext" } else { "llvm.fptrunc" }, &[a[0]], to.clone(), vec![])]);
                }
                let f = if name == "llvm.fpext" { "__extendsfdf2" } else { "__truncdfsf2" };
                let rt = rets(self, to)?;
                self.call(f, a, &rt)
            }
            _ => return Err(Error(format!("{name} is not a cast"))),
        })
    }

    /// The same bits as another type: the scalars as they are, or through memory.
    fn bitcast(&mut self, from: &T, to: &T, a: &[V]) -> Result<Vec<V>, Error> {
        let (fl, tl) = (self.leaves(from)?, self.leaves(to)?);
        if fl.iter().map(|(t, _)| t).eq(tl.iter().map(|(t, _)| t)) {
            return Ok(a.to_vec());
        }
        if fl.len() == 1 && tl.len() == 1 && matches!((self.shape(&fl[0].0)?, self.shape(&tl[0].0)?), (Shape::Int(_), Shape::Int(_))) {
            return Ok(a.to_vec());
        }
        let size = self.layout.size(from)?.max(self.layout.size(to)?);
        let p = self.slot(size, 16);
        self.store_leaves(from, a, p)?;
        self.load_leaves(to, p)
    }

    // ---- memory ----

    fn load(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.body[op].results[0];
        let t = self.ty(r);
        let p = self.get(self.body[op].operands()[0])?[0];
        let ordering = self.body[op].get("ordering").as_ref().and_then(|a| numbers(a).first().and_then(|s| parse_int(s))).unwrap_or(0) as i64;
        if ordering > 1 {
            let n = self.layout.size(&t)?;
            let o = self.cint(int(32), i128::from(c_order(ordering)));
            let it = int((n * 8) as u32);
            let rt: Vec<T> = self.leaves(&it)?.into_iter().map(|(t, _)| t).collect();
            let x = self.call(&format!("__atomic_load_{n}"), &[p, o], &rt);
            let v = self.bitcast_int(&it, &t, &x)?;
            self.set(r, v);
            return Ok(());
        }
        let l = self.leaves(&t)?;
        if l.len() == 1 && l[0].0 == t {
            return self.keep(op);
        }
        let v = self.load_leaves(&t, p)?;
        self.set(r, v);
        Ok(())
    }

    fn store(&mut self, op: OpId) -> Result<(), Error> {
        let (x, q) = (self.body[op].operands()[0], self.body[op].operands()[1]);
        let t = self.ty(x);
        let vals = self.get(x)?;
        let p = self.get(q)?[0];
        let ordering = self.body[op].get("ordering").as_ref().and_then(|a| numbers(a).first().and_then(|s| parse_int(s))).unwrap_or(0) as i64;
        if ordering > 1 {
            let n = self.layout.size(&t)?;
            let it = int((n * 8) as u32);
            let mut args = vec![p];
            args.extend(self.bitcast_int(&t, &it, &vals)?);
            args.push(self.cint(int(32), i128::from(c_order(ordering))));
            self.call(&format!("__atomic_store_{n}"), &args, &[]);
            return Ok(());
        }
        let l = self.leaves(&t)?;
        if l.len() == 1 && l[0].0 == t {
            return self.keep(op);
        }
        self.store_leaves(&t, &vals, p)
    }

    /// Between an integer and a pointer or float of its size.
    fn bitcast_int(&mut self, from: &T, to: &T, a: &[V]) -> Result<Vec<V>, Error> {
        match (self.shape(from)?, self.shape(to)?) {
            (Shape::Int(_), Shape::Ptr) => Ok(vec![self.v("llvm.inttoptr", &[a[0]], ptr(), vec![])]),
            (Shape::Ptr, Shape::Int(w)) => Ok(vec![self.v("llvm.ptrtoint", &[a[0]], int(w), vec![])]),
            _ => self.bitcast(from, to, a),
        }
    }

    fn gep(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.body[op].results[0];
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let base = self.get(ins[0])?;
        if base.len() != 1 {
            return Err(Error("a getelementptr over a vector of pointers".into()));
        }
        let elem = match self.body[op].get("elem_type") {
            Some(Attribute::Type(t)) => t.owned(),
            _ => return Err(Error("no element type".into())),
        };
        let raw = self.positions(op, "rawConstantIndices")?;
        let mut dynamic = ins[1..].iter().copied();
        let pw = self.legal.ptr_bits;
        let mut konst: i64 = 0;
        let mut terms: Vec<V> = Vec::new();
        let mut cur = elem.clone();
        for (k, &idx) in raw.iter().enumerate() {
            let (stride, next) = if k == 0 {
                (self.layout.size(&elem)?, elem.clone())
            } else {
                match self.shape(&cur)? {
                    Shape::Struct(fields, packed) => {
                        if idx == DYNAMIC {
                            return Err(Error("a dynamic struct index".into()));
                        }
                        let offs = self.layout.offsets(&fields, packed)?;
                        konst += offs[idx as usize] as i64;
                        cur = fields[idx as usize].clone();
                        continue;
                    }
                    Shape::Array(_, e) | Shape::Vector(_, e) => (self.layout.size(&e)?, e),
                    _ => return Err(Error(format!("an index into {cur}"))),
                }
            };
            if idx == DYNAMIC {
                let v = dynamic.next().ok_or_else(|| Error("too few indices".into()))?;
                if let Some(c) = self.const_of(v) {
                    konst = konst.wrapping_add((c as i64).wrapping_mul(stride as i64));
                } else {
                    let w = self.width(&self.ty(v))?;
                    let l = self.get(v)?;
                    let x = self.to_ptr_int(&l, w);
                    let term = if stride == 1 {
                        x
                    } else {
                        let s = self.cint(int(pw), i128::from(stride));
                        self.op2("llvm.mul", x, s)
                    };
                    terms.push(term);
                }
            } else {
                konst = konst.wrapping_add(idx.wrapping_mul(stride as i64));
            }
            cur = next;
        }
        let mut off: Option<V> = None;
        for t in terms {
            off = Some(match off {
                None => t,
                Some(o) => self.op2("llvm.add", o, t),
            });
        }
        let p = match off {
            None if konst == 0 => base[0],
            None if i32::try_from(konst).is_ok() => self.v("llvm.getelementptr", &[base[0]], ptr(), vec![("elem_type", Attribute::Type(i8t())), ("rawConstantIndices", dense(&[konst]))]),
            o => {
                let o = match o {
                    Some(o) if konst == 0 => o,
                    Some(o) => {
                        let c = self.cint(int(pw), i128::from(konst));
                        self.op2("llvm.add", o, c)
                    }
                    None => self.cint(int(pw), i128::from(konst)),
                };
                self.at_dyn(base[0], o)
            }
        };
        self.set(r, vec![p]);
        Ok(())
    }

    fn alloca(&mut self, op: OpId) -> Result<(), Error> {
        let r = self.body[op].results[0];
        let n = self.body[op].operands()[0];
        let elem = match self.body[op].get("elem_type") {
            Some(Attribute::Type(t)) => t.owned(),
            _ => return Err(Error("no element type".into())),
        };
        let size = self.layout.size(&elem)?;
        let given = self.body[op].get("alignment").as_ref().and_then(|a| numbers(a).first().and_then(|s| parse_int(s))).unwrap_or(0) as u64;
        let align = given.max(self.layout.align(&elem)?);
        let p = match self.const_of(n) {
            Some(c) => self.slot(c as u64 * size, align),
            None => {
                let w = self.width(&self.ty(n))?;
                let l = self.get(n)?;
                let x = self.to_ptr_int(&l, w);
                let pw = self.legal.ptr_bits;
                let bytes = if size == 1 {
                    x
                } else {
                    let s = self.cint(int(pw), i128::from(size));
                    self.op2("llvm.mul", x, s)
                };
                self.v("llvm.alloca", &[bytes], ptr(), vec![("elem_type", Attribute::Type(i8t())), ("alignment", int_attr(align as i64, 64))])
            }
        };
        self.set(r, vec![p]);
        Ok(())
    }

    // ---- calls and branches ----

    /// Whether a value of `t` is a scalar of two registers (`Legal::pairs`).
    fn pair(&self, t: &Type<'_>) -> Result<bool, Error> {
        let r = self.legal.reg_bits;
        Ok(match self.layout.shape(t)? {
            Shape::Int(w) => w > r && w <= 2 * r,
            Shape::Float(FloatKind::F64) => self.legal.soft_float && r == 32,
            _ => false,
        })
    }

    /// The argument words a leaf takes (a `double` of a 32-bit target two).
    fn words(&self, t: &Type<'_>) -> u32 {
        match t {
            Type::Float(FloatKind::F64) => 64u32.div_ceil(self.legal.reg_bits),
            _ => 1,
        }
    }

    fn call_op(&mut self, op: OpId) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let outs: Vec<V> = self.body[op].results.iter().copied().collect();
        // the fixed operands (the callee's address first when indirect); the rest are variadic
        let nfixed = match self.body[op].get("var_callee_type") {
            Some(Attribute::Type(ft)) => match LlvmType::try_from(&ft) {
                Ok(LlvmType::Func { params, .. }) => params.len() + usize::from(self.body[op].get("callee").is_none()),
                _ => ins.len(),
            },
            _ => ins.len(),
        };
        let indirect = usize::from(self.body[op].get("callee").is_none());
        let attrs = abi::Attrs::list(self, op, "arg_attrs");
        let mut args = Vec::new();
        let mut abis = Vec::new();
        let (mut words, mut fixed_leaves) = (0, 0);
        for (i, &v) in ins.iter().enumerate() {
            let t = self.ty(v);
            if i < indirect {
                args.extend(self.get(v)?);
                if i + 1 == nfixed {
                    fixed_leaves = args.len();
                }
                continue;
            }
            let pad = match self.legal.pairs {
                super::Pairs::All => true,
                super::Pairs::Variadic => i >= nfixed,
                super::Pairs::None => false,
            };
            if pad && self.pair(&t)? && words % 2 == 1 {
                let z = self.cint(int(self.legal.reg_bits), 0);
                args.push(z);
                abis.push(ArgAbi { group: 1000 + i as u32, size: self.legal.reg_bits / 8, align: self.legal.reg_bits / 8, flags: 0 });
                words += 1;
            }
            let before = args.len();
            let a = attrs.get(i - indirect).cloned().unwrap_or_default();
            self.pass(v, &t, &a, i as u32, &mut args, &mut abis)?;
            for k in before..args.len() {
                words += self.words(&self.ty(args[k]));
            }
            if i + 1 == nfixed {
                fixed_leaves = args.len();
            }
        }
        let mut rets: Vec<T> = Vec::new();
        for &r in &outs {
            let t = self.ty(r);
            rets.extend(self.packed_types(&t)?);
        }
        let mut d = op_data(self.body, op);
        d.operands = args.clone().into();
        d.set("operandSegmentSizes", dense(&[args.len() as i64, 0]));
        d.set("op_bundle_sizes", dense(&[]));
        d.remove("arg_attrs");
        d.remove("res_attrs");
        d.set("legal.args", Attribute::dense_i64(&abis.iter().map(|a| a.encode()).collect::<Vec<_>>()));
        if let Some(Attribute::Type(ft)) = d.get("var_callee_type")
            && let Ok(LlvmType::Func { params, .. }) = LlvmType::try_from(ft)
        {
            let fixed = if params.is_empty() && indirect == 0 { 0 } else { fixed_leaves };
            d.set("legal.fixed", int_attr(fixed as i64, 32));
        }
        let rets: Vec<Type<'a>> = rets;
        let n = self.body.create(d, &rets);
        self.body.insert(n, self.cur, None);
        let results: Vec<V> = self.body[n].results.iter().copied().collect();
        let mut at = 0;
        for &r in &outs {
            let t = self.ty(r);
            let k = self.packed_types(&t)?.len();
            let leaves = self.unpack(&t, &results[at..at + k])?;
            self.set(r, leaves);
            at += k;
        }
        Ok(())
    }

    fn segments(&self, op: OpId) -> Vec<usize> {
        crate::targets::operand_segments(self.body, op).unwrap_or_default()
    }

    fn cond_br(&mut self, op: OpId) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let succ: Vec<BlockId> = self.body[op].successors().iter().copied().collect();
        let seg = self.segments(op);
        let (nt, nf) = (seg.get(1).copied().unwrap_or(0), seg.get(2).copied().unwrap_or(0));
        let c = self.get(ins[0])?[0];
        let mut t = Vec::new();
        for &v in &ins[1..1 + nt] {
            t.extend(self.get(v)?);
        }
        let mut f = Vec::new();
        for &v in &ins[1 + nt..1 + nt + nf] {
            f.extend(self.get(v)?);
        }
        let (bt, bf) = (self.target(succ[0])?, self.target(succ[1])?);
        let mut ops = vec![c];
        ops.extend(&t);
        ops.extend(&f);
        let seg = dense(&[1, t.len() as i64, f.len() as i64]);
        self.emit("llvm.cond_br", &ops, &[], vec![("operandSegmentSizes", seg)], &[bt, bf]);
        Ok(())
    }

    /// Compares and branches, one case after another.
    fn switch(&mut self, op: OpId) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let succ: Vec<BlockId> = self.body[op].successors().iter().copied().collect();
        let seg = self.segments(op);
        let nd = seg.get(1).copied().unwrap_or(0);
        let x = ins[0];
        let t = self.ty(x);
        let xv = self.get(x)?;
        let values: Vec<i128> = match self.body[op].get("case_values") {
            Some(a) => numbers(&a).iter().map(|s| parse_int(s).ok_or_else(|| Error(format!("bad case {s}")))).collect::<Result<_, _>>()?,
            None => Vec::new(),
        };
        let counts: Vec<usize> = match self.body[op].get("case_operand_segments") {
            Some(a) => numbers(&a).iter().filter_map(|s| s.parse().ok()).collect(),
            None => vec![0; values.len()],
        };
        let mut def_args = Vec::new();
        for &v in &ins[1..1 + nd] {
            def_args.extend(self.get(v)?);
        }
        let mut at = 1 + nd;
        for (k, &val) in values.iter().enumerate() {
            let n = counts.get(k).copied().unwrap_or(0);
            let mut args = Vec::new();
            for &v in &ins[at..at + n] {
                args.extend(self.get(v)?);
            }
            at += n;
            let cv = self.consts(&t, val as u128)?;
            let c = self.icmp(EQ, &t, &xv, &cv)?[0];
            let to = self.target(succ[k + 1])?;
            let next = self.body.add_block(self.region, &[]);
            let mut ops = vec![c];
            ops.extend(&args);
            let seg = dense(&[1, args.len() as i64, 0]);
            self.emit("llvm.cond_br", &ops, &[], vec![("operandSegmentSizes", seg)], &[to, next]);
            self.cur = next;
        }
        let d = self.target(succ[0])?;
        self.emit("llvm.br", &def_args, &[], vec![], &[d]);
        Ok(())
    }

    // ---- atomics and va_arg ----

    fn ordering(&self, op: OpId, attr: &str) -> i64 {
        self.body[op].get(attr).as_ref().and_then(|a| numbers(a).first().and_then(|s| parse_int(s))).unwrap_or(7) as i64
    }

    fn atomicrmw(&mut self, op: OpId) -> Result<(), Error> {
        let (p, x) = (self.body[op].operands()[0], self.body[op].operands()[1]);
        let r = self.body[op].results[0];
        let t = self.ty(x);
        let n = self.layout.size(&t)?;
        let bin = self.body[op].get("bin_op").as_ref().and_then(|a| numbers(a).first().and_then(|s| parse_int(s))).unwrap_or(-1);
        let f = match bin {
            0 => "exchange",
            1 => "fetch_add",
            2 => "fetch_sub",
            3 => "fetch_and",
            4 => "fetch_nand",
            5 => "fetch_or",
            6 => "fetch_xor",
            b => return Err(Error(format!("atomicrmw operation {b}"))),
        };
        let it = int((n * 8) as u32);
        let p = self.get(p)?[0];
        let mut args = vec![p];
        let xv = self.get(x)?;
        args.extend(self.bitcast_int(&t, &it, &xv)?);
        args.push(self.cint(int(32), i128::from(c_order(self.ordering(op, "ordering")))));
        let rt: Vec<T> = self.leaves(&it)?.into_iter().map(|(t, _)| t).collect();
        let res = self.call(&format!("__atomic_{f}_{n}"), &args, &rt);
        let v = self.bitcast_int(&it, &t, &res)?;
        self.set(r, v);
        Ok(())
    }

    fn cmpxchg(&mut self, op: OpId) -> Result<(), Error> {
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let r = self.body[op].results[0];
        let t = self.ty(ins[1]);
        let n = self.layout.size(&t)?;
        let it = int((n * 8) as u32);
        let p = self.get(ins[0])?[0];
        let tmp = self.slot(n, n);
        let cmp = self.get(ins[1])?;
        self.store_leaves(&t, &cmp, tmp)?;
        let nv = self.get(ins[2])?;
        let mut args = vec![p, tmp];
        args.extend(self.bitcast_int(&t, &it, &nv)?);
        args.push(self.cint(int(32), i128::from(c_order(self.ordering(op, "success_ordering")))));
        args.push(self.cint(int(32), i128::from(c_order(self.ordering(op, "failure_ordering")))));
        let ok = self.call(&format!("__atomic_compare_exchange_{n}"), &args, &[int(8)])[0];
        let z = self.cint(int(8), 0);
        let ok = self.icmp1(NE, ok, z);
        let mut old = self.load_leaves(&t, tmp)?;
        old.push(ok);
        self.set(r, old);
        Ok(())
    }

    fn va_arg(&mut self, op: OpId) -> Result<(), Error> {
        let VaList::Pointer { slot, max_align } = self.legal.va_list else {
            return Err(Error("va_arg on a target whose va_list is a struct".into()));
        };
        let r = self.body[op].results[0];
        let t = self.ty(r);
        let ap = self.get(self.body[op].operands()[0])?[0];
        let mut p = self.v("llvm.load", &[ap], ptr(), vec![("ordering", int_attr(0, 64))]);
        let align = self.layout.align(&t)?.min(max_align);
        if align > slot {
            let pw = self.legal.ptr_bits;
            let i = self.v("llvm.ptrtoint", &[p], int(pw), vec![]);
            let a = self.cint(int(pw), i128::from(align - 1));
            let i = self.op2("llvm.add", i, a);
            let m = self.cint(int(pw), -i128::from(align));
            let i = self.op2("llvm.and", i, m);
            p = self.v("llvm.inttoptr", &[i], ptr(), vec![]);
        }
        let v = self.load_leaves(&t, p)?;
        let size = self.layout.size(&t)?.div_ceil(slot) * slot;
        let np = self.at(p, size);
        self.emit("llvm.store", &[np, ap], &[], vec![("ordering", int_attr(0, 64))], &[]);
        self.set(r, v);
        Ok(())
    }

    // ---- intrinsics ----

    fn intrinsic(&mut self, op: OpId) -> Result<(), Error> {
        let name = self.body[op].get_str("intrin").map(String::from).ok_or_else(|| Error("no intrinsic name".into()))?;
        let ins: Vec<V> = self.body[op].operands().iter().copied().collect();
        let outs: Vec<V> = self.body[op].results.iter().copied().collect();
        let base = name.strip_prefix("llvm.").unwrap_or(&name);
        let head = base.split('.').next().unwrap_or("");
        let mut args: Vec<Vec<V>> = Vec::new();
        for &v in &ins {
            args.push(self.get(v)?);
        }
        let res_t = outs.first().map(|&r| self.ty(r));
        let result: Option<Vec<V>> = match head {
            "lifetime" | "assume" | "dbg" | "prefetch" | "va_end" | "sideeffect" | "invariant" | "donothing" => None,
            "experimental" if base.starts_with("experimental.noalias") => None,
            "expect" => Some(args[0].clone()),
            "is" if base.starts_with("is.constant") => Some(vec![self.cint(int(1), 0)]),
            "objectsize" => {
                let min = self.const_of(ins[1]).unwrap_or(0);
                let t = res_t.clone().unwrap_or(int(64));
                Some(self.consts(&t, if min != 0 { 0 } else { u128::MAX })?)
            }
            "memcpy" | "memmove" | "memset" => {
                let len = args[2][0];
                let len = {
                    let w = self.width(&self.ty(len))?;
                    let p = self.legal.ptr_bits;
                    if w > p { self.v("llvm.trunc", &[len], int(p), vec![]) } else if w < p { self.v("llvm.zext", &[len], int(p), vec![]) } else { len }
                };
                let x = if head == "memset" { self.v("llvm.zext", &[args[1][0]], int(32), vec![]) } else { args[1][0] };
                self.call(head, &[args[0][0], x, len], &[]);
                None
            }
            "va_start" => {
                self.emit("llvm.intr.vastart", &[args[0][0]], &[], vec![], &[]);
                None
            }
            "va_copy" => {
                match self.legal.va_list {
                    VaList::Pointer { .. } => {
                        let x = self.v("llvm.load", &[args[1][0]], ptr(), vec![("ordering", int_attr(0, 64))]);
                        self.emit("llvm.store", &[x, args[0][0]], &[], vec![("ordering", int_attr(0, 64))], &[]);
                    }
                    VaList::Struct { size } => {
                        let n = self.cint(int(self.legal.ptr_bits), i128::from(size));
                        self.call("memcpy", &[args[0][0], args[1][0], n], &[]);
                    }
                }
                None
            }
            "stacksave" => Some(vec![self.v("llvm.intr.stacksave", &[], ptr(), vec![])]),
            "stackrestore" => {
                self.emit("llvm.intr.stackrestore", &[args[0][0]], &[], vec![], &[]);
                None
            }
            "threadlocal" => Some(args[0].clone()),
            "trap" | "debugtrap" | "ubsantrap" => {
                self.call("abort", &[], &[]);
                None
            }
            "fmuladd" => {
                let t = res_t.clone().ok_or_else(|| Error("fmuladd without a result".into()))?;
                let m = self.bin("llvm.fmul", &t, &args[0], &args[1])?;
                Some(self.bin("llvm.fadd", &t, &m, &args[2])?)
            }
            "abs" | "smin" | "smax" | "umin" | "umax" => {
                let t = self.ty(ins[0]);
                Some(self.minmax(head, &t, &args[0], args.get(1).map(Vec::as_slice))?)
            }
            "ctpop" | "ctlz" | "cttz" | "bswap" => {
                let t = self.ty(ins[0]);
                let poison = ins.get(1).and_then(|&v| self.const_of(v)).unwrap_or(0) != 0;
                Some(self.bits_op(head, &t, &args[0], poison)?)
            }
            "fshl" | "fshr" => {
                let t = self.ty(ins[0]);
                Some(self.funnel(head == "fshl", &t, &args[0], &args[1], &args[2])?)
            }
            "sadd" | "uadd" | "ssub" | "usub" | "smul" | "umul" if base.contains("with.overflow") => {
                let t = self.ty(ins[0]);
                Some(self.overflow(head, &t, &args[0], &args[1])?)
            }
            "sadd" | "uadd" | "ssub" | "usub" if base.contains(".sat") => {
                let t = self.ty(ins[0]);
                Some(self.saturate(head, &t, &args[0], &args[1])?)
            }
            "vector" if base.starts_with("vector.reduce.add") => {
                let t = res_t.clone().ok_or_else(|| Error("a reduction without a result".into()))?;
                Some(self.sum(&t, &args[0], false)?)
            }
            "aarch64" if base.starts_with("aarch64.neon.saddv") || base.starts_with("aarch64.neon.uaddv") => {
                let t = res_t.clone().ok_or_else(|| Error("a reduction without a result".into()))?;
                Some(self.sum(&t, &args[0], base.starts_with("aarch64.neon.saddv"))?)
            }
            "eh" => return Err(Error(format!("{name}: exceptions are not supported yet"))),
            _ => match libm(head) {
                Some(f) => {
                    let t = res_t.clone().ok_or_else(|| Error(format!("{name} without a result")))?;
                    Some(self.libm(f, &t, &args)?)
                }
                None => return Err(Error(format!("the intrinsic {name} is not supported"))),
            },
        };
        if let (Some(v), Some(&r)) = (result, outs.first()) {
            self.set(r, v);
        }
        Ok(())
    }

    fn libm(&mut self, f: &str, t: &T, args: &[Vec<V>]) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = self.count(&e)?;
            let mut out = Vec::new();
            for i in 0..n {
                let lane: Vec<Vec<V>> = args.iter().map(|a| a[i * k..(i + 1) * k].to_vec()).collect();
                out.extend(self.libm(f, &e, &lane)?);
            }
            return Ok(out);
        }
        let Shape::Float(k) = self.shape(t)? else { return Err(Error(format!("{f} of {t}"))) };
        let name = if k == FloatKind::F32 { format!("{f}f") } else { String::from(f) };
        let flat: Vec<V> = args.iter().flatten().copied().collect();
        let rt: Vec<T> = self.leaves(t)?.into_iter().map(|(t, _)| t).collect();
        Ok(self.call(&name, &flat, &rt))
    }

    fn minmax(&mut self, f: &str, t: &T, a: &[V], b: Option<&[V]>) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.minmax(f, &e, &a[i * k..(i + 1) * k], b.map(|b| &b[i * k..(i + 1) * k]))?);
            }
            return Ok(out);
        }
        if f == "abs" {
            let z = self.zeros(t)?;
            let neg = self.bin("llvm.sub", t, &z, a)?;
            let c = self.icmp(SLT, t, a, &z)?[0];
            return Ok(self.sel(c, &neg, a));
        }
        let b = b.ok_or_else(|| Error(format!("{f} needs two operands")))?;
        let p = match f {
            "smin" => SLT,
            "smax" => SGT,
            "umin" => ULT,
            _ => 8,
        };
        let c = self.icmp(p, t, a, b)?[0];
        Ok(self.sel(c, a, b))
    }

    fn bits_op(&mut self, f: &str, t: &T, a: &[V], zero_poison: bool) -> Result<Vec<V>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for i in 0..n {
                out.extend(self.bits_op(f, &e, &a[i * k..(i + 1) * k], zero_poison)?);
            }
            return Ok(out);
        }
        let w = self.width(t)?;
        // libgcc of a 64-bit target has only the `di2` ones: a narrower operand widened to them
        let (ew, suffix) = match w {
            ..=32 if self.legal.reg_bits == 32 => (32, "si2"),
            ..=64 => (64, "di2"),
            _ => return Err(Error(format!("{f} of i{w}"))),
        };
        let mut x = self.resize(w, ew, false, a);
        if f == "cttz" && w < ew {
            let bit = self.consts(&int(ew), 1u128 << w)?;
            x = self.wide_or_bin("llvm.or", ew, &x, &bit)?;
        }
        let r = match f {
            "bswap" => {
                let rt: Vec<T> = self.leaves(&int(ew))?.into_iter().map(|(t, _)| t).collect();
                let r = self.call(&format!("__bswap{suffix}"), &x, &rt);
                let r = if w < ew {
                    let s = self.consts(&int(ew), u128::from(ew - w))?;
                    self.wide_or_bin("llvm.lshr", ew, &r, &s)?
                } else {
                    r
                };
                return Ok(self.resize(ew, w, false, &r));
            }
            "ctpop" => self.call(&format!("__popcount{suffix}"), &x, &[int(32)])[0],
            "ctlz" => {
                let r = self.call(&format!("__clz{suffix}"), &x, &[int(32)])[0];
                if w < ew {
                    let d = self.cint(int(32), i128::from(ew - w));
                    self.op2("llvm.sub", r, d)
                } else {
                    r
                }
            }
            _ => self.call(&format!("__ctz{suffix}"), &x, &[int(32)])[0],
        };
        let r = if (f == "ctlz" || (f == "cttz" && w == ew)) && !zero_poison {
            let z = self.zeros(t)?;
            let c = self.icmp(EQ, t, a, &z)?[0];
            let ww = self.cint(int(32), i128::from(w));
            self.sel1(c, ww, r)
        } else {
            r
        };
        Ok(self.resize(32, w, false, &[r]))
    }

    /// `bin` on an integer of `w` bits, wide or not.
    fn wide_or_bin(&mut self, name: &str, w: u32, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        self.bin(name, &int(w), a, b)
    }

    fn funnel(&mut self, left: bool, t: &T, a: &[V], b: &[V], c: &[V]) -> Result<Vec<V>, Error> {
        let w = self.width(t)?;
        let wv = self.consts(t, u128::from(w))?;
        let n = self.bin("llvm.urem", t, c, &wv)?;
        let rest = self.bin("llvm.sub", t, &wv, &n)?;
        let (sl, sr) = if left { (n.clone(), rest) } else { (rest, n.clone()) };
        let hi = self.bin("llvm.shl", t, a, &sl)?;
        let lo = self.bin("llvm.lshr", t, b, &sr)?;
        let r = self.bin("llvm.or", t, &hi, &lo)?;
        let z = self.zeros(t)?;
        let c0 = self.icmp(EQ, t, &n, &z)?[0];
        Ok(self.sel(c0, if left { a } else { b }, &r))
    }

    fn overflow(&mut self, f: &str, t: &T, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        let z = self.zeros(t)?;
        let (r, ov) = match f {
            "uadd" => {
                let r = self.bin("llvm.add", t, a, b)?;
                let ov = self.icmp(ULT, t, &r, a)?[0];
                (r, ov)
            }
            "usub" => {
                let r = self.bin("llvm.sub", t, a, b)?;
                let ov = self.icmp(ULT, t, a, b)?[0];
                (r, ov)
            }
            "sadd" | "ssub" => {
                let add = f == "sadd";
                let r = self.bin(if add { "llvm.add" } else { "llvm.sub" }, t, a, b)?;
                let ar = self.bin("llvm.xor", t, a, &r)?;
                let other = if add { self.bin("llvm.xor", t, b, &r)? } else { self.bin("llvm.xor", t, a, b)? };
                let both = self.bin("llvm.and", t, &ar, &other)?;
                let ov = self.icmp(SLT, t, &both, &z)?[0];
                (r, ov)
            }
            "umul" | "smul" => {
                let r = self.bin("llvm.mul", t, a, b)?;
                let nz = self.icmp(NE, t, a, &z)?[0];
                let one = self.consts(t, 1)?;
                let safe = self.sel(nz, a, &one);
                let q = self.bin(if f == "umul" { "llvm.udiv" } else { "llvm.sdiv" }, t, &r, &safe)?;
                let mut bad = self.icmp(NE, t, &q, b)?[0];
                if f == "smul" {
                    let w = self.width(t)?;
                    let m1 = self.consts(t, u128::MAX)?;
                    let min = self.consts(t, 1u128 << (w - 1))?;
                    let am = self.icmp(EQ, t, a, &m1)?[0];
                    let bm = self.icmp(EQ, t, b, &min)?[0];
                    let both = self.op2("llvm.and", am, bm);
                    bad = self.op2("llvm.or", bad, both);
                }
                let ov = self.op2("llvm.and", nz, bad);
                (r, ov)
            }
            _ => return Err(Error(format!("{f}.with.overflow"))),
        };
        let mut out = r;
        out.push(ov);
        Ok(out)
    }

    fn saturate(&mut self, f: &str, t: &T, a: &[V], b: &[V]) -> Result<Vec<V>, Error> {
        let mut o = self.overflow(f, t, a, b)?;
        let ov = o.pop().ok_or_else(|| Error("no overflow bit".into()))?;
        let w = self.width(t)?;
        let mask = if w >= 128 { u128::MAX } else { (1u128 << w) - 1 };
        let sat = match f {
            "uadd" => self.consts(t, mask)?,
            "usub" => self.zeros(t)?,
            _ => {
                let max = self.consts(t, mask >> 1)?;
                let min = self.consts(t, 1u128 << (w - 1))?;
                let z = self.zeros(t)?;
                let neg = self.icmp(SLT, t, a, &z)?[0];
                self.sel(neg, &min, &max)
            }
        };
        Ok(self.sel(ov, &sat, &o))
    }

    /// The lanes of the vector `a` added, each extended to `t` first.
    fn sum(&mut self, t: &T, a: &[V], signed: bool) -> Result<Vec<V>, Error> {
        let w = self.width(t)?;
        let mut acc: Option<Vec<V>> = None;
        for &lane in a {
            let lw = self.width(&self.ty(lane))?;
            let x = self.resize(lw, w, signed, &[lane]);
            acc = Some(match acc {
                None => x,
                Some(s) => self.bin("llvm.add", t, &s, &x)?,
            });
        }
        acc.ok_or_else(|| Error("a reduction of no lanes".into()))
    }
}

fn op_name(name: &str) -> Result<&'static str, Error> {
    Ok(match name {
        "llvm.add" => "llvm.add",
        "llvm.sub" => "llvm.sub",
        "llvm.mul" => "llvm.mul",
        "llvm.and" => "llvm.and",
        "llvm.or" => "llvm.or",
        "llvm.xor" => "llvm.xor",
        "llvm.shl" => "llvm.shl",
        "llvm.lshr" => "llvm.lshr",
        "llvm.ashr" => "llvm.ashr",
        "llvm.sdiv" => "llvm.sdiv",
        "llvm.udiv" => "llvm.udiv",
        "llvm.srem" => "llvm.srem",
        "llvm.urem" => "llvm.urem",
        "llvm.fadd" => "llvm.fadd",
        "llvm.fsub" => "llvm.fsub",
        "llvm.fmul" => "llvm.fmul",
        "llvm.fdiv" => "llvm.fdiv",
        other => return Err(Error(format!("{other} is not a binary op"))),
    })
}

/// `sf` / `df`: a libcall's name for a float type.
fn fsuffix(k: FloatKind) -> &'static str {
    if k == FloatKind::F32 { "sf" } else { "df" }
}

/// The libm function of an intrinsic (`llvm.sqrt` is `sqrt`, `llvm.minnum` is `fmin`).
fn libm(head: &str) -> Option<&'static str> {
    Some(match head {
        "sqrt" => "sqrt",
        "sin" => "sin",
        "cos" => "cos",
        "tan" => "tan",
        "asin" => "asin",
        "acos" => "acos",
        "atan" => "atan",
        "atan2" => "atan2",
        "sinh" => "sinh",
        "cosh" => "cosh",
        "tanh" => "tanh",
        "exp" => "exp",
        "exp2" => "exp2",
        "exp10" => "exp10",
        "log" => "log",
        "log2" => "log2",
        "log10" => "log10",
        "pow" => "pow",
        "floor" => "floor",
        "ceil" => "ceil",
        "trunc" => "trunc",
        "round" => "round",
        "roundeven" => "roundeven",
        "rint" => "rint",
        "nearbyint" => "nearbyint",
        "fabs" => "fabs",
        "copysign" => "copysign",
        "minnum" | "minimum" | "minimumnum" => "fmin",
        "maxnum" | "maximum" | "maximumnum" => "fmax",
        "fma" => "fma",
        _ => return None,
    })
}

/// An MLIR string literal's bytes (`\0A` and the like decoded).
pub(super) fn unescape(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() {
            match b[i + 1] {
                b'\\' => {
                    out.push(b'\\');
                    i += 2;
                }
                b'"' => {
                    out.push(b'"');
                    i += 2;
                }
                b'n' => {
                    out.push(b'\n');
                    i += 2;
                }
                b't' => {
                    out.push(b'\t');
                    i += 2;
                }
                _ if i + 2 < b.len() => {
                    let h = core::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
                    match h {
                        Some(v) => {
                            out.push(v);
                            i += 3;
                        }
                        None => {
                            out.push(b[i]);
                            i += 1;
                        }
                    }
                }
                _ => {
                    out.push(b[i]);
                    i += 1;
                }
            }
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

/// The blocks reachable from `entry`, in reverse post-order.
fn rpo(body: &Body<'_>, entry: BlockId) -> Vec<BlockId> {
    let mut seen = alloc::collections::BTreeSet::new();
    let mut post = Vec::new();
    let mut stack: Vec<(BlockId, usize)> = vec![(entry, 0)];
    seen.insert(entry);
    while let Some(&mut (b, ref mut i)) = stack.last_mut() {
        let succ: Vec<BlockId> = body.last_op(b).map(|t| body[t].successors().iter().copied().collect()).unwrap_or_default();
        if *i < succ.len() {
            let s = succ[*i];
            *i += 1;
            if seen.insert(s) {
                stack.push((s, 0));
            }
        } else {
            post.push(b);
            stack.pop();
        }
    }
    post.reverse();
    post
}

/// `op` as data to build a new op from: its name, operands, successors, regions, attributes and
/// location
fn op_data<'a>(body: &crate::Body<'a>, op: OpId) -> crate::OpData<'a> {
    let n = &body[op];
    let mut d = crate::OpData::named(alloc::string::String::from(n.name()));
    d.operands = n.operands();
    d.successors = n.successors();
    d.regions = n.regions();
    d.properties = n.properties();
    d.attributes = n.attributes();
    d.loc = n.loc();
    d
}
