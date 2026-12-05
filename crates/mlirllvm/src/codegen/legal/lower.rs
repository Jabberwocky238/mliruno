//! The walk `legalize` makes over one function: each reachable block rebuilt, in reverse
//! post-order, from what its instructions become; a value of the source is the list of scalars
//! it became. A block's phis become its parameters, and each branch passes them.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::super::lir::{self, ArgAbi, Callee, Val};
use super::abi;
use super::{Layout, Legal, Linkage, Pairs, Shape, VaList};
use crate::intrinsics::Intrinsics;
use crate::ir::{self, BinOp, CastOp, ConstExpr, ConstKind, Constant, Error, FPred, Flags, FloatKind, IPred, InstId, Op, Ordering, RmwOp, Type, Value};

pub(super) type T = Type;

/// The most scalars one value may become.
const MAX_LEAVES: usize = 4096;

pub(super) fn int(w: u32) -> T {
    Type::Int(w)
}

pub(super) fn ptr() -> T {
    Type::PTR
}

/// The C `memory_order` of an ordering.
fn c_order(o: Ordering) -> i128 {
    match o {
        Ordering::Acquire => 2,
        Ordering::Release => 3,
        Ordering::AcqRel => 4,
        Ordering::SeqCst => 5,
        Ordering::Unordered | Ordering::Monotonic => 0,
    }
}

/// The libgcc soft-float routine's stem (`__addsf3`).
fn soft(op: BinOp) -> Option<&'static str> {
    Some(match op {
        BinOp::FAdd => "add",
        BinOp::FSub => "sub",
        BinOp::FMul => "mul",
        BinOp::FDiv => "div",
        _ => return None,
    })
}

/// The libgcc routine's stem for an integer of two registers (`__muldi3`).
fn wide(op: BinOp) -> Option<&'static str> {
    Some(match op {
        BinOp::Mul => "mul",
        BinOp::SDiv => "div",
        BinOp::UDiv => "udiv",
        BinOp::SRem => "mod",
        BinOp::URem => "umod",
        BinOp::Shl => "ashl",
        BinOp::LShr => "lshr",
        BinOp::AShr => "ashr",
        _ => return None,
    })
}

/// The unsigned predicate of a signed one.
fn unsigned(p: IPred) -> IPred {
    match p {
        IPred::Slt => IPred::Ult,
        IPred::Sle => IPred::Ule,
        IPred::Sgt => IPred::Ugt,
        IPred::Sge => IPred::Uge,
        p => p,
    }
}

/// `sf` / `df`: a libcall's name for a float type.
fn fsuffix(k: FloatKind) -> &'static str {
    if k == FloatKind::Float { "sf" } else { "df" }
}

/// What an instruction is called, for errors.
fn what(op: &Op) -> &'static str {
    match op {
        Op::Ret => "ret",
        Op::Br(_) | Op::CondBr(..) => "br",
        Op::Switch { .. } => "switch",
        Op::IndirectBr(_) => "indirectbr",
        Op::Unreachable => "unreachable",
        Op::Resume => "resume",
        Op::Bin(b, _) => b.keyword(),
        Op::FNeg(_) => "fneg",
        Op::ICmp(..) => "icmp",
        Op::FCmp(..) => "fcmp",
        Op::Cast(c, _) => c.keyword(),
        Op::Select(_) => "select",
        Op::Alloca { .. } => "alloca",
        Op::Load { .. } => "load",
        Op::Store { .. } => "store",
        Op::Gep { .. } => "getelementptr",
        Op::Call(_) => "call",
        Op::Invoke { .. } => "invoke",
        Op::LandingPad { .. } => "landingpad",
        Op::CatchSwitch { .. } => "catchswitch",
        Op::CatchPad => "catchpad",
        Op::CleanupPad => "cleanuppad",
        Op::CatchRet(_) => "catchret",
        Op::CleanupRet(_) => "cleanupret",
        Op::Phi { .. } => "phi",
        Op::ExtractValue(_) => "extractvalue",
        Op::InsertValue(_) => "insertvalue",
        Op::ExtractElement => "extractelement",
        Op::InsertElement => "insertelement",
        Op::ShuffleVector(_) => "shufflevector",
        Op::Freeze => "freeze",
        Op::VaArg => "va_arg",
        Op::AtomicRmw { .. } => "atomicrmw",
        Op::CmpXchg { .. } => "cmpxchg",
        Op::Fence(_) => "fence",
    }
}

pub struct Tr<'x, 'i> {
    f: &'x ir::Function,
    pub(super) out: lir::Function,
    pub(super) legal: &'x Legal,
    pub(super) layout: &'x Layout,
    intrinsics: &'x Intrinsics<'i>,
    /// The module's `thread_local` globals.
    tls: &'x BTreeSet<String>,
    /// Each instruction's scalars.
    map: BTreeMap<InstId, Vec<Val>>,
    /// Each parameter's scalars.
    args: Vec<Vec<Val>>,
    /// The lanes an operand is while an instruction works on them (`on_lanes`).
    subst: Vec<(Value, Vec<Val>)>,
    blocks: BTreeMap<ir::BlockId, lir::BlockId>,
    /// The block of the source being rebuilt: which incoming values of a phi a branch passes.
    src: ir::BlockId,
    cur: lir::BlockId,
    /// How the function returns (`abi::Ret`).
    ret: abi::Ret,
    /// Vectors are kept ([`Legal::vectors`]); off while an instruction works on the lanes.
    packing: bool,
}

impl<'x, 'i> Tr<'x, 'i> {
    pub fn run(f: &'x ir::Function, legal: &'x Legal, layout: &'x Layout, intrinsics: &'x Intrinsics<'i>, tls: &'x BTreeSet<String>) -> Result<lir::Function, Error> {
        let order = rpo(f);
        let mut out = lir::Function::new(f.name.clone());
        out.global = Linkage::of(f.linkage.as_deref()) != Linkage::Local;
        out.variadic = f.vararg;
        out.stencil = f.suffix.iter().any(|a| a == "\"stencil\"");
        let entry = order[0];
        let mut tr = Tr { f, out, legal, layout, intrinsics, tls, map: BTreeMap::new(), args: Vec::new(), subst: Vec::new(), blocks: BTreeMap::new(), src: entry, cur: lir::BlockId(0), ret: abi::Ret::default(), packing: legal.vectors };
        for &b in &order {
            let nb = tr.out.block(&[]);
            tr.blocks.insert(b, nb);
        }
        // the phis: the blocks' parameters
        for &b in &order[1..] {
            let nb = tr.blocks[&b];
            for &i in &f.block(b).insts {
                if !matches!(f.inst(i).op, Op::Phi { .. }) {
                    break;
                }
                let t = f.inst(i).ty.clone();
                let mut leaves = Vec::new();
                for (lt, _) in tr.leaves(&t)? {
                    leaves.push(tr.add_param(nb, lt));
                }
                tr.map.insert(i, leaves);
            }
        }
        // the parameters as the arguments are passed (`call`): a pair on an even word
        let nb = tr.blocks[&entry];
        tr.cur = nb;
        let mut params = Vec::new();
        let mut abis = Vec::new();
        let mut words = 0;
        for (i, p) in f.params.iter().enumerate() {
            let t = p.ty.clone();
            if legal.pairs == Pairs::All && tr.pair(&t)? && words % 2 == 1 {
                tr.add_param(nb, int(legal.reg_bits));
                abis.push(ArgAbi { group: abis.len() as u32 + 1000, size: legal.reg_bits / 8, align: legal.reg_bits / 8, flags: 0 });
                words += 1;
            }
            let before = tr.out.blk(nb).params.len();
            let attrs = abi::Attrs::of(Some(&p.attrs));
            // the ABI's parameters are the lanes
            let packing = core::mem::replace(&mut tr.packing, false);
            let made = tr.param(nb, &t, &attrs, i as u32, &mut abis);
            tr.packing = packing;
            let made = made?;
            for k in before..tr.out.blk(nb).params.len() {
                let lt = tr.out.ty(tr.out.blk(nb).params[k]).clone();
                words += tr.words(&lt);
            }
            if attrs.sret {
                tr.ret.sret = tr.out.blk(nb).params.get(before).copied();
            }
            params.push((t, made));
        }
        // the parameters made from what the entry receives
        for (t, p) in params {
            let packing = core::mem::replace(&mut tr.packing, false);
            let leaves = tr.entry(p);
            tr.packing = packing;
            let leaves = tr.pack_lanes(&t, &leaves?)?;
            tr.args.push(leaves);
        }
        if !matches!(tr.layout.shape(&f.ret)?, Shape::Void) {
            tr.ret.sret = None;
            if let Shape::Int(w) = tr.layout.shape(&f.ret)?
                && w < 32
                && (f.ret_attrs.signext() || f.ret_attrs.zeroext())
            {
                tr.ret.ext = Some(f.ret_attrs.signext());
            }
            tr.ret.ty = Some(f.ret.clone());
        }
        for &b in &order {
            tr.src = b;
            tr.cur = tr.blocks[&b];
            for &i in &f.block(b).insts {
                let inst = f.inst(i);
                if matches!(inst.op, Op::Phi { .. }) {
                    continue;
                }
                tr.inst(i).map_err(|e| Error(format!("{}: {}", what(&inst.op), e.0)))?;
            }
        }
        tr.out.params = abis;
        Ok(tr.out)
    }

    // ---- types ----

    pub(super) fn leaves(&self, t: &T) -> Result<Vec<(T, u64)>, Error> {
        let mut out = Vec::new();
        Self::leaves_at(self.layout, self.legal, self.packing, t, 0, &mut out)?;
        Ok(out)
    }

    /// Whether `t` has a vector that is kept ([`Legal::kept_lanes`]) in it.
    fn has_packed(&self, t: &T) -> bool {
        match self.layout.shape(t) {
            Ok(Shape::Vector(n, e)) => Legal::kept_lanes(n, &e).is_some(),
            Ok(Shape::Struct(fields, _)) => fields.iter().any(|f| self.has_packed(f)),
            Ok(Shape::Array(_, e)) => self.has_packed(&e),
            _ => false,
        }
    }

    fn leaves_at(layout: &Layout, legal: &Legal, pack: bool, t: &T, at: u64, out: &mut Vec<(T, u64)>) -> Result<(), Error> {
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
            Shape::Float(FloatKind::Float) if legal.soft_float => out.push((int(32), at)),
            Shape::Float(FloatKind::Double) if legal.soft_float => Self::leaves_at(layout, legal, pack, &int(64), at, out)?,
            Shape::Float(k @ (FloatKind::Float | FloatKind::Double)) => out.push((Type::Float(k), at)),
            Shape::Float(k) => return Err(Error(format!("{} is not supported", Type::Float(k)))),
            Shape::Ptr => out.push((ptr(), at)),
            Shape::Void => {}
            Shape::Struct(fields, packed) => {
                let offs = layout.offsets(&fields, packed)?;
                for (f, o) in fields.iter().zip(offs) {
                    Self::leaves_at(layout, legal, pack, f, at + o, out)?;
                }
            }
            Shape::Array(n, e) => {
                let s = layout.size(&e)?;
                for i in 0..n {
                    Self::leaves_at(layout, legal, pack, &e, at + i * s, out)?;
                }
            }
            Shape::Vector(n, e) if pack && let Some(c) = Legal::kept_lanes(n, &e) => {
                let piece = Type::vector(c as u32, e.clone());
                let s = c * u64::from(layout.bits(&e)?) / 8;
                for i in 0..n / c {
                    out.push((piece.clone(), at + i * s));
                }
            }
            Shape::Vector(n, e) => {
                let s = u64::from(layout.bits(&e)?).div_ceil(8);
                for i in 0..n {
                    Self::leaves_at(layout, legal, pack, &e, at + i * s, out)?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn count(&self, t: &T) -> Result<usize, Error> {
        Ok(self.leaves(t)?.len())
    }

    /// A vector's lanes and element type.
    fn vector(&self, t: &T) -> Result<Option<(usize, T)>, Error> {
        Ok(match self.layout.shape(t)? {
            Shape::Vector(n, e) => Some((n as usize, e)),
            _ => None,
        })
    }

    fn shape(&self, t: &T) -> Result<Shape, Error> {
        self.layout.shape(t)
    }

    fn width(&self, t: &T) -> Result<u32, Error> {
        self.layout.bits(t)
    }

    fn reg(&self) -> u32 {
        self.legal.reg_bits
    }

    /// Whether `t` is an integer wider than a register.
    fn is_wide(&self, t: &T) -> Result<bool, Error> {
        Ok(matches!(self.shape(t)?, Shape::Int(w) if w > self.reg()))
    }

    fn is_soft(&self, t: &T) -> Result<bool, Error> {
        Ok(self.legal.soft_float && matches!(self.shape(t)?, Shape::Float(_)))
    }

    /// A value of the source's type.
    fn vty(&self, v: &Value) -> T {
        self.f.value_type(v)
    }

    /// A value of the result's type.
    fn ty(&self, v: Val) -> T {
        self.out.ty(v).clone()
    }

    /// The scalars `v` is: an instruction's or a parameter's, or a constant's, made here.
    fn get(&mut self, v: &Value) -> Result<Vec<Val>, Error> {
        if let Some((_, l)) = self.subst.iter().find(|(s, _)| s == v) {
            return Ok(l.clone());
        }
        match v {
            Value::Inst(i) => self.map.get(i).cloned().ok_or_else(|| Error("a value used before it is defined".into())),
            Value::Arg(n) => self.args.get(*n as usize).cloned().ok_or_else(|| Error(format!("no parameter {n}"))),
            Value::Const(c) => self.constant(c),
        }
    }

    /// The one scalar `v` is.
    fn get1(&mut self, v: &Value) -> Result<Val, Error> {
        let l = self.get(v)?;
        match l[..] {
            [x] => Ok(x),
            _ => Err(Error(format!("a value of type {} where one scalar is expected", self.vty(v)))),
        }
    }

    fn set(&mut self, i: InstId, leaves: Vec<Val>) {
        self.map.insert(i, leaves);
    }

    /// The constant integer `v` is.
    fn const_of(v: &Value) -> Option<i128> {
        v.as_const()?.as_signed()
    }

    // ---- building ----

    pub(super) fn add_param(&mut self, b: lir::BlockId, t: T) -> Val {
        let v = self.out.value(t);
        self.out.blk_mut(b).params.push(v);
        v
    }

    fn emit(&mut self, op: lir::Op, args: Vec<Val>, tys: &[T]) -> Vec<Val> {
        let i = self.out.push(self.cur, op, args, tys);
        self.out.inst(i).results.clone()
    }

    fn val(&mut self, op: lir::Op, args: Vec<Val>, t: T) -> Val {
        self.emit(op, args, &[t])[0]
    }

    fn op2(&mut self, op: BinOp, a: Val, b: Val) -> Val {
        let t = self.ty(a);
        self.val(lir::Op::Bin(op, Flags::default()), vec![a, b], t)
    }

    fn cast1(&mut self, op: CastOp, a: Val, to: T) -> Val {
        self.val(lir::Op::Cast(op), vec![a], to)
    }

    fn icmp1(&mut self, p: IPred, a: Val, b: Val) -> Val {
        self.val(lir::Op::ICmp(p), vec![a, b], Type::I1)
    }

    fn sel1(&mut self, c: Val, a: Val, b: Val) -> Val {
        let t = self.ty(a);
        self.val(lir::Op::Select, vec![c, a, b], t)
    }

    fn sel(&mut self, c: Val, a: &[Val], b: &[Val]) -> Vec<Val> {
        a.iter().zip(b).map(|(&x, &y)| self.sel1(c, x, y)).collect()
    }

    pub(super) fn load1(&mut self, addr: Val, t: T) -> Val {
        let align = self.layout.align(&t).unwrap_or(1);
        self.val(lir::Op::Load { align, volatile: false }, vec![addr], t)
    }

    pub(super) fn store1(&mut self, v: Val, addr: Val) {
        let align = self.layout.align(&self.ty(v)).unwrap_or(1);
        self.emit(lir::Op::Store { align, volatile: false }, vec![v, addr], &[]);
    }

    pub(super) fn cint(&mut self, t: T, v: i128) -> Val {
        if matches!(self.shape(&t), Ok(Shape::Ptr)) {
            return self.val(lir::Op::Zero, Vec::new(), t);
        }
        let w = self.width(&t).unwrap_or(64);
        self.val(lir::Op::Int(ir::truncate(v as u128, w)), Vec::new(), t)
    }

    fn cfloat(&mut self, t: T, bits: u128) -> Val {
        self.val(lir::Op::Float(bits), Vec::new(), t)
    }

    /// The scalars of `t` holding `bits` (an integer's, a float's).
    fn consts(&mut self, t: &T, bits: u128) -> Result<Vec<Val>, Error> {
        let mut out = Vec::new();
        for (lt, off) in self.leaves(t)? {
            let w = self.width(&lt)?;
            let part = bits >> (8 * off).min(127);
            let part = if w >= 128 { part } else { part & ((1u128 << w) - 1) };
            out.push(match self.shape(&lt)? {
                Shape::Float(_) => self.cfloat(lt, part),
                _ => self.cint(lt, part as i128),
            });
        }
        Ok(out)
    }

    fn zeros(&mut self, t: &T) -> Result<Vec<Val>, Error> {
        let mut out = Vec::new();
        for (lt, _) in self.leaves(t)? {
            out.push(match self.shape(&lt)? {
                Shape::Vector(..) => self.val(lir::Op::Zero, Vec::new(), lt),
                Shape::Float(_) => self.cfloat(lt, 0),
                _ => self.cint(lt, 0),
            });
        }
        Ok(out)
    }

    pub(super) fn call(&mut self, callee: &str, args: &[Val], rets: &[T]) -> Vec<Val> {
        self.emit(lir::Op::Call { callee: Callee::Direct(String::from(callee)), abi: Vec::new(), fixed: None }, args.to_vec(), rets)
    }

    /// `p` plus `off` bytes.
    pub(super) fn at(&mut self, p: Val, off: u64) -> Val {
        if off == 0 {
            return p;
        }
        self.val(lir::Op::Gep(Some(off as i64)), vec![p], ptr())
    }

    fn at_dyn(&mut self, p: Val, off: Val) -> Val {
        self.val(lir::Op::Gep(None), vec![p, off], ptr())
    }

    /// What a scalar of `lt` at `off` of a value aligned to `align` is aligned to.
    fn leaf_align(&self, lt: &T, off: u64, align: u64) -> u64 {
        let natural = self.layout.align(lt).unwrap_or(1);
        let at = if off == 0 { align } else { 1 << off.trailing_zeros().min(align.trailing_zeros()) };
        natural.min(at).max(1)
    }

    fn load_leaves(&mut self, t: &T, p: Val) -> Result<Vec<Val>, Error> {
        let align = self.layout.align(t)?;
        self.load_leaves_at(t, p, align, false)
    }

    /// The scalars of a `t` at `p` (aligned to `align`), each loaded.
    fn load_leaves_at(&mut self, t: &T, p: Val, align: u64, volatile: bool) -> Result<Vec<Val>, Error> {
        let mut out = Vec::new();
        for (lt, off) in self.leaves(t)? {
            let q = self.at(p, off);
            let align = self.leaf_align(&lt, off, align);
            out.push(self.load_scalar(lt, q, align, volatile)?);
        }
        Ok(out)
    }

    /// A scalar of `lt` loaded from `q`, aligned to `align`: on a target that traps on a misaligned
    /// access, one wider than `align` loaded in pieces of `align` bytes put together (LLVM's
    /// `expandUnalignedLoad`); one wider than a register, of its register-wide integers.
    fn load_scalar(&mut self, lt: T, q: Val, align: u64, volatile: bool) -> Result<Val, Error> {
        let n = self.layout.size(&lt)?;
        if !self.legal.strict_align || align >= n || !n.is_power_of_two() {
            return Ok(self.val(lir::Op::Load { align, volatile }, vec![q], lt));
        }
        let reg = u64::from(self.legal.reg_bits / 8);
        if n > reg {
            let mut parts = Vec::new();
            for off in (0..n).step_by(reg as usize) {
                let a = self.at(q, off);
                let pa = if off == 0 { align } else { align.min(1 << off.trailing_zeros()) };
                parts.push(self.load_scalar(int((reg * 8) as u32), a, pa, volatile)?);
            }
            return Ok(self.bitcast(&int((n * 8) as u32), &lt, &parts)?[0]);
        }
        let piece = align.max(1);
        let it = int((n * 8) as u32);
        let mut acc: Option<Val> = None;
        for off in (0..n).step_by(piece as usize) {
            let a = self.at(q, off);
            let pv = self.val(lir::Op::Load { align: piece, volatile }, vec![a], int((piece * 8) as u32));
            let z = self.cast1(CastOp::ZExt, pv, it.clone());
            let sh = if self.layout.big_endian() { (n - off - piece) * 8 } else { off * 8 };
            let z = if sh > 0 {
                let c = self.cint(it.clone(), i128::from(sh as u32));
                self.op2(BinOp::Shl, z, c)
            } else {
                z
            };
            acc = Some(match acc {
                None => z,
                Some(x) => self.op2(BinOp::Or, x, z),
            });
        }
        let v = acc.expect("a piece");
        Ok(self.bitcast_int(&it, &lt, &[v])?[0])
    }

    /// A scalar `v` stored at `q`, aligned to `align`: in pieces as [`Self::load_scalar`] loads
    /// them (LLVM's `expandUnalignedStore`).
    fn store_scalar(&mut self, v: Val, q: Val, align: u64, volatile: bool) -> Result<(), Error> {
        let lt = self.ty(v);
        let n = self.layout.size(&lt)?;
        if !self.legal.strict_align || align >= n || !n.is_power_of_two() {
            self.emit(lir::Op::Store { align, volatile }, vec![v, q], &[]);
            return Ok(());
        }
        let reg = u64::from(self.legal.reg_bits / 8);
        if n > reg {
            let parts = self.bitcast(&lt, &int((n * 8) as u32), &[v])?;
            for (k, part) in parts.into_iter().enumerate() {
                let off = k as u64 * reg;
                let a = self.at(q, off);
                let pa = if off == 0 { align } else { align.min(1 << off.trailing_zeros()) };
                self.store_scalar(part, a, pa, volatile)?;
            }
            return Ok(());
        }
        let piece = align.max(1);
        let it = int((n * 8) as u32);
        let iv = self.bitcast_int(&lt, &it, &[v])?[0];
        for off in (0..n).step_by(piece as usize) {
            let sh = if self.layout.big_endian() { (n - off - piece) * 8 } else { off * 8 };
            let x = if sh > 0 {
                let c = self.cint(it.clone(), i128::from(sh as u32));
                self.op2(BinOp::LShr, iv, c)
            } else {
                iv
            };
            let x = self.cast1(CastOp::Trunc, x, int((piece * 8) as u32));
            let a = self.at(q, off);
            self.emit(lir::Op::Store { align: piece, volatile }, vec![x, a], &[]);
        }
        Ok(())
    }

    fn store_leaves(&mut self, t: &T, vals: &[Val], p: Val) -> Result<(), Error> {
        let align = self.layout.align(t)?;
        self.store_leaves_at(t, vals, p, align, false)
    }

    /// The scalars `vals` of a `t` stored at `p` (aligned to `align`).
    fn store_leaves_at(&mut self, t: &T, vals: &[Val], p: Val, align: u64, volatile: bool) -> Result<(), Error> {
        for ((lt, off), &v) in self.leaves(t)?.into_iter().zip(vals) {
            let q = self.at(p, off);
            let align = self.leaf_align(&lt, off, align);
            self.store_scalar(v, q, align, volatile)?;
        }
        Ok(())
    }

    /// A frame area of `bytes`.
    pub(super) fn slot(&mut self, bytes: u64, align: u64) -> Val {
        let n = self.cint(int(self.legal.ptr_bits), i128::from(bytes.max(1)));
        self.val(lir::Op::Alloca { align: align.max(1) }, vec![n], ptr())
    }

    /// The integer `leaves` (of `w` bits) at the width of a pointer.
    fn ptr_int(&mut self, leaves: &[Val], w: u32) -> Val {
        let p = self.legal.ptr_bits;
        let x = leaves[0];
        let xw = self.width(&self.ty(x)).unwrap_or(w);
        match xw.cmp(&p) {
            core::cmp::Ordering::Equal => x,
            core::cmp::Ordering::Less => self.cast1(CastOp::SExt, x, int(p)),
            core::cmp::Ordering::Greater => self.cast1(CastOp::Trunc, x, int(p)),
        }
    }

    // ---- constants ----

    /// The scalars of a constant, made in the current block.
    fn constant(&mut self, c: &Constant) -> Result<Vec<Val>, Error> {
        if self.packing && self.has_packed(&c.ty) && matches!(self.shape(&c.ty)?, Shape::Vector(..)) {
            return self.vector_constant(c);
        }
        Ok(match &c.kind {
            ConstKind::Int(v) | ConstKind::Float(v) => match self.shape(&c.ty)? {
                Shape::Vector(n, e) => {
                    let mut out = Vec::new();
                    for _ in 0..n {
                        out.extend(self.consts(&e, *v)?);
                    }
                    out
                }
                _ => self.consts(&c.ty, *v)?,
            },
            ConstKind::Null | ConstKind::Undef | ConstKind::Poison | ConstKind::Zero => self.zeros(&c.ty)?,
            ConstKind::Str(bytes) => {
                let mut out = Vec::new();
                for &b in bytes {
                    out.push(self.cint(Type::I8, i128::from(b)));
                }
                out
            }
            ConstKind::Aggregate(elems) => {
                let mut out = Vec::new();
                for e in elems {
                    out.extend(self.constant(e)?);
                }
                out
            }
            ConstKind::Splat(e) => {
                let Shape::Vector(n, _) = self.shape(&c.ty)? else { return Err(Error(format!("a splat of {}", c.ty))) };
                let one = self.constant(e)?;
                let mut out = Vec::new();
                for _ in 0..n {
                    out.extend_from_slice(&one);
                }
                out
            }
            ConstKind::Global(name) if self.tls.contains(name) => vec![self.val(lir::Op::TlsAddr(name.clone()), Vec::new(), ptr())],
            ConstKind::Global(name) => vec![self.val(lir::Op::Addr(name.clone()), Vec::new(), ptr())],
            ConstKind::Expr(e) => self.const_expr(e, &c.ty)?,
            ConstKind::Asm(_) => return Err(Error("inline assembly as a value".into())),
            ConstKind::BlockAddress(..) => return Err(Error("blockaddress is not supported".into())),
            ConstKind::Metadata(_) => Vec::new(),
        })
    }

    fn const_expr(&mut self, e: &ConstExpr, t: &T) -> Result<Vec<Val>, Error> {
        Ok(match e {
            ConstExpr::Gep { elem, base, indices, .. } => {
                let idx: Vec<i64> = indices.iter().map(|i| i.as_signed().map(|v| v as i64).ok_or_else(|| Error(format!("an index of {}", i.ty)))).collect::<Result<_, _>>()?;
                let (off, _) = self.layout.offset(elem, &idx)?;
                let b = self.constant(base)?;
                let [b] = b[..] else { return Err(Error("a getelementptr over a vector of pointers".into())) };
                if i32::try_from(off).is_ok() {
                    vec![self.at(b, off as u64)]
                } else {
                    let o = self.cint(int(self.legal.ptr_bits), i128::from(off));
                    vec![self.at_dyn(b, o)]
                }
            }
            ConstExpr::Cast { op, v } => {
                let a = self.constant(v)?;
                self.cast_any(*op, &v.ty, t, &a)?
            }
            ConstExpr::Bin { op, a, b, .. } => {
                let (x, y) = (self.constant(a)?, self.constant(b)?);
                self.bin(*op, t, &x, &y)?
            }
            ConstExpr::ICmp { pred, a, b } => {
                let (x, y) = (self.constant(a)?, self.constant(b)?);
                self.icmp(*pred, &a.ty, &x, &y)?
            }
            ConstExpr::FCmp { pred, a, b } => {
                let (x, y) = (self.constant(a)?, self.constant(b)?);
                self.fcmp(*pred, &a.ty, &x, &y)?
            }
        })
    }

    /// A constant of kept vectors: each piece its 64-bit words (`i64` constants, a `<2 x i64>` of
    /// them for a 128-bit piece) as its own type; zero as [`lir::Op::Zero`].
    fn vector_constant(&mut self, c: &Constant) -> Result<Vec<Val>, Error> {
        let t = &c.ty;
        let (n, e) = self.vector(t)?.ok_or_else(|| Error(format!("a constant of {t}")))?;
        let number = |x: &Constant| -> Result<u128, Error> {
            match &x.kind {
                ConstKind::Int(v) | ConstKind::Float(v) => Ok(*v),
                ConstKind::Zero | ConstKind::Null | ConstKind::Undef | ConstKind::Poison => Ok(0),
                _ => Err(Error(format!("a lane of a constant of {t} that is not a number"))),
            }
        };
        let lane = |k: usize| -> Result<u128, Error> {
            match &c.kind {
                ConstKind::Splat(x) => number(x),
                ConstKind::Aggregate(xs) => number(xs.get(k).ok_or_else(|| Error(format!("too few lanes in a constant of {t}")))?),
                _ => number(c),
            }
        };
        let eb = self.width(&e)?;
        let mut bytes: Vec<u8> = Vec::new();
        for k in 0..n {
            bytes.extend_from_slice(&lane(k)?.to_le_bytes()[..(eb / 8) as usize]);
        }
        let mut out = Vec::new();
        for (lt, off) in self.leaves(t)? {
            let size = self.layout.size(&lt)? as usize;
            let piece = &bytes[off as usize..off as usize + size];
            if piece.iter().all(|&b| b == 0) {
                out.push(self.val(lir::Op::Zero, Vec::new(), lt));
                continue;
            }
            let words: Vec<i128> = piece.chunks(8).map(|w| i128::from(i64::from_le_bytes(w.try_into().unwrap_or([0; 8])))).collect();
            let v = if let [w] = words[..] {
                let c = self.cint(int(64), w);
                self.cast1(CastOp::BitCast, c, lt)
            } else {
                let vt = Type::vector(2, int(64));
                let mut v = self.val(lir::Op::Zero, Vec::new(), vt.clone());
                for (i, &w) in words.iter().enumerate() {
                    if w == 0 {
                        continue;
                    }
                    let c = self.cint(int(64), w);
                    let at = self.cint(int(64), i as i128);
                    v = self.val(lir::Op::InsertElement, vec![v, c, at], vt.clone());
                }
                if vt == lt { v } else { self.cast1(CastOp::BitCast, v, lt) }
            };
            out.push(v);
        }
        Ok(out)
    }

    // ---- the instructions ----

    fn inst(&mut self, i: InstId) -> Result<(), Error> {
        let inst = self.f.inst(i);
        if self.packing {
            let packed = inst.args.iter().any(|a| self.has_packed(&self.vty(a))) || self.has_packed(&inst.ty);
            if packed {
                return match self.vector_inst(i)? {
                    true => Ok(()),
                    false => self.on_lanes(i),
                };
            }
        }
        self.scalar_inst(i)
    }

    /// An instruction on kept vectors ([`Legal::vectors`]) as the vector instructions the backend
    /// selects: false (nothing built) when it is not one of them.
    fn vector_inst(&mut self, i: InstId) -> Result<bool, Error> {
        let inst = self.f.inst(i);
        let one = |tr: &Self, t: &T| -> Result<bool, Error> {
            let l = tr.leaves(t)?;
            Ok(l.len() == 1 && l[0].0 == *t)
        };
        match &inst.op {
            // as they are on each piece (a store / load of a value of several, by their offsets)
            Op::Freeze | Op::Br(_) | Op::CondBr(..) | Op::ExtractValue(_) | Op::InsertValue(_) => {
                self.scalar_inst(i)?;
                Ok(true)
            }
            Op::Load { atomic, .. } | Op::Store { atomic, .. } if atomic.as_ref().is_none_or(|a| a.ordering == Ordering::Unordered) => {
                self.scalar_inst(i)?;
                Ok(true)
            }
            // on one condition: each piece selected
            Op::Select(_) if self.vector(&self.vty(&inst.args[0]))?.is_none() => {
                self.scalar_inst(i)?;
                Ok(true)
            }
            // what NEON computes: no divisions, no shifts by a vector, no product of 64-bit lanes
            Op::Bin(bin, flags)
                if matches!(bin, BinOp::Add | BinOp::Sub | BinOp::And | BinOp::Or | BinOp::Xor | BinOp::FAdd | BinOp::FSub | BinOp::FMul | BinOp::FDiv)
                    || (*bin == BinOp::Mul && self.vector(&inst.ty)?.is_some_and(|(_, e)| self.width(&e).is_ok_and(|w| w < 64))) =>
            {
                let (a, b) = (self.get(&inst.args[0])?, self.get(&inst.args[1])?);
                let r = a.iter().zip(&b).map(|(&x, &y)| {
                    let t = self.ty(x);
                    self.val(lir::Op::Bin(*bin, *flags), vec![x, y], t)
                }).collect();
                self.set(i, r);
                Ok(true)
            }
            Op::FNeg(_) => {
                let a = self.get(&inst.args[0])?;
                let r = a.iter().map(|&x| {
                    let t = self.ty(x);
                    self.val(lir::Op::FNeg, vec![x], t)
                }).collect();
                self.set(i, r);
                Ok(true)
            }
            // the same bits in one register
            Op::Cast(CastOp::BitCast, _) if one(self, &self.vty(&inst.args[0]))? && one(self, &inst.ty)? && self.width(&self.vty(&inst.args[0]))? == self.width(&inst.ty)? => {
                let a = self.get1(&inst.args[0])?;
                let r = self.cast1(CastOp::BitCast, a, inst.ty.clone());
                self.set(i, vec![r]);
                Ok(true)
            }
            Op::ExtractElement if let Some(k) = Self::const_of(&inst.args[1]) => {
                let a = self.get(&inst.args[0])?;
                let lanes = (self.vector(&self.vty(&inst.args[0]))?.map_or(1, |(n, _)| n) / a.len()) as i128;
                let piece = a[(k / lanes) as usize];
                let at = self.cint(int(64), k % lanes);
                let r = self.val(lir::Op::ExtractElement, vec![piece, at], inst.ty.clone());
                self.set(i, vec![r]);
                Ok(true)
            }
            Op::InsertElement if let Some(k) = Self::const_of(&inst.args[2]) => {
                let mut a = self.get(&inst.args[0])?;
                let x = self.get1(&inst.args[1])?;
                let lanes = (self.vector(&self.vty(&inst.args[0]))?.map_or(1, |(n, _)| n) / a.len()) as i128;
                let p = (k / lanes) as usize;
                let at = self.cint(int(64), k % lanes);
                let pt = self.ty(a[p]);
                a[p] = self.val(lir::Op::InsertElement, vec![a[p], x, at], pt);
                self.set(i, a);
                Ok(true)
            }
            // an intrinsic kept for the target (NEON's `fsqrt`, `fmla`): on each piece
            Op::Call(_) if let Some(m) = self.kept(i) => {
                let args: Vec<Vec<Val>> = inst.call_args().iter().map(|v| self.get(v)).collect::<Result<_, _>>()?;
                let r = (0..args[0].len())
                    .map(|k| {
                        let t = self.ty(args[0][k]);
                        self.val(m.clone(), args.iter().map(|a| a[k]).collect(), t)
                    })
                    .collect();
                self.set(i, r);
                Ok(true)
            }
            // of one piece (or two) into one: as it is
            Op::ShuffleVector(mask) if one(self, &self.vty(&inst.args[0]))? && one(self, &self.vty(&inst.args[1]))? && one(self, &inst.ty)? => {
                let (a, b) = (self.get1(&inst.args[0])?, self.get1(&inst.args[1])?);
                let r = self.val(lir::Op::Shuffle(mask.clone()), vec![a, b], inst.ty.clone());
                self.set(i, vec![r]);
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// The instruction on the lanes of its kept vectors, as it is without [`Legal::vectors`]:
    /// its operands taken apart, its result put together.
    fn on_lanes(&mut self, i: InstId) -> Result<(), Error> {
        let inst = self.f.inst(i);
        let mut subst = Vec::new();
        for v in &inst.args {
            let t = self.vty(v);
            // a constant's lanes as constants (a divisor stays one), not read out of it
            if self.has_packed(&t) && !matches!(v, Value::Const(_)) && !subst.iter().any(|(s, _)| s == v) {
                let packed = self.get(v)?;
                let lanes = self.unpack_lanes(&t, &packed)?;
                subst.push((v.clone(), lanes));
            }
        }
        self.subst = subst;
        self.packing = false;
        let r = self.scalar_inst(i);
        self.packing = true;
        self.subst.clear();
        r?;
        if self.has_packed(&inst.ty)
            && let Some(lanes) = self.map.get(&i).cloned()
        {
            let packed = self.pack_lanes(&inst.ty, &lanes)?;
            self.set(i, packed);
        }
        Ok(())
    }

    /// The lanes of the kept vectors among `t`'s values `vals`, each scalar as it is.
    fn unpack_lanes(&mut self, t: &T, vals: &[Val]) -> Result<Vec<Val>, Error> {
        let mut out = Vec::new();
        for ((lt, _), &v) in self.leaves(t)?.into_iter().zip(vals) {
            match self.shape(&lt)? {
                Shape::Vector(n, e) => {
                    for k in 0..n {
                        let at = self.cint(int(64), k as i128);
                        out.push(self.val(lir::Op::ExtractElement, vec![v, at], e.clone()));
                    }
                }
                _ => out.push(v),
            }
        }
        Ok(out)
    }

    /// `t`'s values from its lanes ([`unpack_lanes`](Self::unpack_lanes) undone).
    fn pack_lanes(&mut self, t: &T, lanes: &[Val]) -> Result<Vec<Val>, Error> {
        let mut out = Vec::new();
        let mut it = lanes.iter().copied();
        for (lt, _) in self.leaves(t)? {
            match self.shape(&lt)? {
                Shape::Vector(n, _) => {
                    let mut v = self.val(lir::Op::Undef, Vec::new(), lt.clone());
                    for k in 0..n {
                        let x = it.next().ok_or_else(|| Error("too few lanes".into()))?;
                        let at = self.cint(int(64), k as i128);
                        v = self.val(lir::Op::InsertElement, vec![v, x, at], lt.clone());
                    }
                    out.push(v);
                }
                _ => out.push(it.next().ok_or_else(|| Error("too few lanes".into()))?),
            }
        }
        Ok(out)
    }

    /// The arguments a branch from the block being rebuilt to `to` passes: its phis' incoming
    /// values from here.
    fn edge(&mut self, to: ir::BlockId) -> Result<Vec<Val>, Error> {
        let mut out = Vec::new();
        for &p in &self.f.block(to).insts {
            let inst = self.f.inst(p);
            let Op::Phi { blocks, .. } = &inst.op else { break };
            let k = blocks.iter().position(|&b| b == self.src).ok_or_else(|| Error("a phi without a value from a predecessor".into()))?;
            out.extend(self.get(&inst.args[k])?);
        }
        Ok(out)
    }

    fn target(&self, b: ir::BlockId) -> Result<lir::BlockId, Error> {
        self.blocks.get(&b).copied().ok_or_else(|| Error("a branch to a block left out".into()))
    }

    fn scalar_inst(&mut self, i: InstId) -> Result<(), Error> {
        let inst = self.f.inst(i);
        let args = &inst.args;
        let t = inst.ty.clone();
        match &inst.op {
            Op::Bin(bin, flags) => {
                let (a, b) = (self.get(&args[0])?, self.get(&args[1])?);
                let r = self.bin_flags(*bin, *flags, &t, &a, &b)?;
                self.set(i, r);
            }
            Op::FNeg(_) => {
                let a = self.get(&args[0])?;
                let r = self.fneg(&t, &a)?;
                self.set(i, r);
            }
            Op::ICmp(p, _) => {
                let ot = self.vty(&args[0]);
                let (a, b) = (self.get(&args[0])?, self.get(&args[1])?);
                let r = self.icmp(*p, &ot, &a, &b)?;
                self.set(i, r);
            }
            Op::FCmp(p, _) => {
                let ot = self.vty(&args[0]);
                let (a, b) = (self.get(&args[0])?, self.get(&args[1])?);
                let r = self.fcmp(*p, &ot, &a, &b)?;
                self.set(i, r);
            }
            Op::Select(_) => {
                let (c, a, b) = (self.get(&args[0])?, self.get(&args[1])?, self.get(&args[2])?);
                let r = if c.len() == 1 {
                    self.sel(c[0], &a, &b)
                } else {
                    let k = a.len() / c.len();
                    let mut r = Vec::new();
                    for (n, &cn) in c.iter().enumerate() {
                        r.extend(self.sel(cn, &a[n * k..(n + 1) * k], &b[n * k..(n + 1) * k]));
                    }
                    r
                };
                self.set(i, r);
            }
            Op::Cast(op, _) => {
                let from = self.vty(&args[0]);
                let a = self.get(&args[0])?;
                let r = self.cast_any(*op, &from, &t, &a)?;
                self.set(i, r);
            }
            Op::Freeze => {
                let a = self.get(&args[0])?;
                self.set(i, a);
            }
            Op::Load { align, volatile, atomic } => self.load(i, *align, *volatile, atomic.as_ref().map(|a| a.ordering))?,
            Op::Store { align, volatile, atomic } => self.store(i, *align, *volatile, atomic.as_ref().map(|a| a.ordering))?,
            Op::Gep { elem, .. } => self.gep(i, elem)?,
            Op::Alloca { elem, align, .. } => self.alloca(i, elem, *align)?,
            Op::Call(_) => self.call_inst(i)?,
            Op::Ret => {
                let mut vals = Vec::new();
                for v in args {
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
                self.emit(lir::Op::Ret, vals, &[]);
            }
            Op::Br(d) => {
                let vals = self.edge(*d)?;
                let to = self.target(*d)?;
                self.emit(lir::Op::Br(to), vals, &[]);
            }
            Op::CondBr(a, b) => {
                let c = self.get1(&args[0])?;
                let ta = self.edge(*a)?;
                let fa = self.edge(*b)?;
                let (then, else_) = (self.target(*a)?, self.target(*b)?);
                let mut all = vec![c];
                let then_args = ta.len() as u32;
                all.extend(ta);
                all.extend(fa);
                self.emit(lir::Op::CondBr { then, then_args, else_ }, all, &[]);
            }
            Op::Switch { default, cases } => self.switch(&args[0], *default, cases)?,
            Op::Unreachable => {
                self.emit(lir::Op::Unreachable, Vec::new(), &[]);
            }
            Op::ExtractValue(path) => {
                let at = self.vty(&args[0]);
                let (s, n) = self.range(&at, path)?;
                let a = self.get(&args[0])?;
                self.set(i, a[s..s + n].to_vec());
            }
            Op::InsertValue(path) => {
                let at = self.vty(&args[0]);
                let (s, n) = self.range(&at, path)?;
                let mut a = self.get(&args[0])?;
                let x = self.get(&args[1])?;
                if x.len() != n {
                    return Err(Error("an inserted value of the wrong size".into()));
                }
                a.splice(s..s + n, x);
                self.set(i, a);
            }
            Op::ExtractElement => {
                let vt = self.vty(&args[0]);
                let (n, e) = self.vector(&vt)?.ok_or_else(|| Error("extractelement of a scalar".into()))?;
                let k = self.count(&e)?;
                let a = self.get(&args[0])?;
                let r = match Self::const_of(&args[1]) {
                    Some(c) => a[c as usize * k..(c as usize + 1) * k].to_vec(),
                    None => {
                        let idx = self.get1(&args[1])?;
                        let it = self.ty(idx);
                        let mut r = a[..k].to_vec();
                        for m in 1..n {
                            let cm = self.cint(it.clone(), m as i128);
                            let c = self.icmp1(IPred::Eq, idx, cm);
                            r = self.sel(c, &a[m * k..(m + 1) * k], &r);
                        }
                        r
                    }
                };
                self.set(i, r);
            }
            Op::InsertElement => {
                let vt = self.vty(&args[0]);
                let (n, e) = self.vector(&vt)?.ok_or_else(|| Error("insertelement into a scalar".into()))?;
                let k = self.count(&e)?;
                let mut a = self.get(&args[0])?;
                let x = self.get(&args[1])?;
                match Self::const_of(&args[2]) {
                    Some(c) => {
                        let c = c as usize;
                        a.splice(c * k..(c + 1) * k, x);
                    }
                    None => {
                        let idx = self.get1(&args[2])?;
                        let it = self.ty(idx);
                        for m in 0..n {
                            let cm = self.cint(it.clone(), m as i128);
                            let c = self.icmp1(IPred::Eq, idx, cm);
                            let lane = self.sel(c, &x, &a[m * k..(m + 1) * k]);
                            a.splice(m * k..(m + 1) * k, lane);
                        }
                    }
                }
                self.set(i, a);
            }
            Op::ShuffleVector(mask) => {
                let vt = self.vty(&args[0]);
                let (_, e) = self.vector(&vt)?.ok_or_else(|| Error("shufflevector of scalars".into()))?;
                let k = self.count(&e)?;
                let mut all = self.get(&args[0])?;
                all.extend(self.get(&args[1])?);
                let mut r = Vec::new();
                for &m in mask {
                    if m < 0 {
                        r.extend(self.zeros(&e)?);
                    } else {
                        let m = m as usize;
                        r.extend_from_slice(&all[m * k..(m + 1) * k]);
                    }
                }
                self.set(i, r);
            }
            Op::AtomicRmw { op, atomic, .. } => self.atomicrmw(i, *op, atomic.ordering)?,
            Op::CmpXchg { success, failure, .. } => self.cmpxchg(i, success.ordering, *failure)?,
            Op::VaArg => self.va_arg(i)?,
            Op::Fence(a) => {
                self.emit(lir::Op::Fence(a.ordering), Vec::new(), &[]);
            }
            Op::Invoke { .. } | Op::LandingPad { .. } | Op::Resume | Op::CatchSwitch { .. } | Op::CatchPad | Op::CleanupPad | Op::CatchRet(_) | Op::CleanupRet(_) => {
                return Err(Error("exceptions are not supported yet".into()));
            }
            Op::IndirectBr(_) => return Err(Error("indirectbr is not compiled".into())),
            Op::Phi { .. } => return Err(Error("a phi after the start of a block".into())),
        }
        Ok(())
    }

    /// Where the scalars of the part of `t` at `path` start, and how many there are.
    fn range(&self, t: &T, path: &[u32]) -> Result<(usize, usize), Error> {
        let mut start = 0;
        let mut cur = t.clone();
        for &k in path {
            let k = k as usize;
            cur = match self.shape(&cur)? {
                Shape::Struct(fields, _) if k < fields.len() => {
                    for f in &fields[..k] {
                        start += self.count(f)?;
                    }
                    fields[k].clone()
                }
                Shape::Array(_, e) | Shape::Vector(_, e) => {
                    start += k * self.count(&e)?;
                    e
                }
                _ => return Err(Error(format!("no position {k} in {cur}"))),
            };
        }
        Ok((start, self.count(&cur)?))
    }

    // ---- arithmetic ----

    pub(super) fn bin(&mut self, op: BinOp, t: &T, a: &[Val], b: &[Val]) -> Result<Vec<Val>, Error> {
        self.bin_flags(op, Flags::default(), t, a, b)
    }

    fn bin_flags(&mut self, op: BinOp, flags: Flags, t: &T, a: &[Val], b: &[Val]) -> Result<Vec<Val>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for m in 0..n {
                out.extend(self.bin_flags(op, flags, &e, &a[m * k..(m + 1) * k], &b[m * k..(m + 1) * k])?);
            }
            return Ok(out);
        }
        if self.is_wide(t)? {
            return self.wide_bin(op, self.width(t)?, a, b);
        }
        if let Shape::Float(k) = self.shape(t)? {
            if op == BinOp::FRem {
                let f = if k == FloatKind::Float { "fmodf" } else { "fmod" };
                let rets: Vec<T> = self.leaves(t)?.into_iter().map(|(t, _)| t).collect();
                let mut args = a.to_vec();
                args.extend_from_slice(b);
                return Ok(self.call(f, &args, &rets));
            }
            if self.legal.soft_float {
                let base = soft(op).ok_or_else(|| Error(format!("{} without an FPU", op.keyword())))?;
                let f = format!("__{base}{}f3", if k == FloatKind::Float { "s" } else { "d" });
                let rets: Vec<T> = self.leaves(t)?.into_iter().map(|(t, _)| t).collect();
                let mut args = a.to_vec();
                args.extend_from_slice(b);
                return Ok(self.call(&f, &args, &rets));
            }
        }
        Ok(vec![self.val(lir::Op::Bin(op, flags), vec![a[0], b[0]], t.clone())])
    }

    fn wide_bin(&mut self, op: BinOp, w: u32, a: &[Val], b: &[Val]) -> Result<Vec<Val>, Error> {
        let r = self.reg();
        let (lt, ht) = (int(r), int(w - r));
        let plain = |tr: &mut Self, x: Val, y: Val, t: T| tr.val(lir::Op::Bin(op, Flags::default()), vec![x, y], t);
        Ok(match op {
            BinOp::And | BinOp::Or | BinOp::Xor => vec![plain(self, a[0], b[0], lt), plain(self, a[1], b[1], ht)],
            BinOp::Add => {
                let lo = self.op2(BinOp::Add, a[0], b[0]);
                let c = self.icmp1(IPred::Ult, lo, a[0]);
                let c = self.cast1(CastOp::ZExt, c, ht);
                let hi = self.op2(BinOp::Add, a[1], b[1]);
                let hi = self.op2(BinOp::Add, hi, c);
                vec![lo, hi]
            }
            BinOp::Sub => {
                let lo = self.op2(BinOp::Sub, a[0], b[0]);
                let c = self.icmp1(IPred::Ult, a[0], b[0]);
                let c = self.cast1(CastOp::ZExt, c, ht);
                let hi = self.op2(BinOp::Sub, a[1], b[1]);
                let hi = self.op2(BinOp::Sub, hi, c);
                vec![lo, hi]
            }
            _ => {
                if w != 2 * r {
                    return Err(Error(format!("{} of i{w}", op.keyword())));
                }
                let base = wide(op).ok_or_else(|| Error(format!("{} of i{w}", op.keyword())))?;
                let f = format!("__{base}{}i3", if w == 128 { "t" } else { "d" });
                if op.is_shift() {
                    let amt = if r == 32 { b[0] } else { self.cast1(CastOp::Trunc, b[0], int(32)) };
                    self.call(&f, &[a[0], a[1], amt], &[lt, ht])
                } else {
                    self.call(&f, &[a[0], a[1], b[0], b[1]], &[lt, ht])
                }
            }
        })
    }

    fn fneg(&mut self, t: &T, a: &[Val]) -> Result<Vec<Val>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for m in 0..n {
                out.extend(self.fneg(&e, &a[m * k..(m + 1) * k])?);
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
            out[last] = self.op2(BinOp::Xor, top, m);
            return Ok(out);
        }
        Ok(vec![self.val(lir::Op::FNeg, vec![a[0]], t.clone())])
    }

    pub(super) fn icmp(&mut self, p: IPred, t: &T, a: &[Val], b: &[Val]) -> Result<Vec<Val>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for m in 0..n {
                out.extend(self.icmp(p, &e, &a[m * k..(m + 1) * k], &b[m * k..(m + 1) * k])?);
            }
            return Ok(out);
        }
        if a.len() == 2 {
            if matches!(p, IPred::Eq | IPred::Ne) {
                let x = self.op2(BinOp::Xor, a[0], b[0]);
                let y = self.op2(BinOp::Xor, a[1], b[1]);
                let y = if self.ty(y) == self.ty(x) { y } else { self.cast1(CastOp::ZExt, y, self.ty(x)) };
                let o = self.op2(BinOp::Or, x, y);
                let z = self.cint(self.ty(o), 0);
                return Ok(vec![self.icmp1(p, o, z)]);
            }
            let same = self.icmp1(IPred::Eq, a[1], b[1]);
            let lo = self.icmp1(unsigned(p), a[0], b[0]);
            let hi = self.icmp1(p, a[1], b[1]);
            return Ok(vec![self.sel1(same, lo, hi)]);
        }
        Ok(vec![self.icmp1(p, a[0], b[0])])
    }

    fn fcmp(&mut self, p: FPred, t: &T, a: &[Val], b: &[Val]) -> Result<Vec<Val>, Error> {
        if let Some((n, e)) = self.vector(t)? {
            let k = a.len() / n;
            let mut out = Vec::new();
            for m in 0..n {
                out.extend(self.fcmp(p, &e, &a[m * k..(m + 1) * k], &b[m * k..(m + 1) * k])?);
            }
            return Ok(out);
        }
        if !self.is_soft(t)? {
            return Ok(vec![self.val(lir::Op::FCmp(p), vec![a[0], b[0]], Type::I1)]);
        }
        let s = if matches!(self.shape(t)?, Shape::Float(FloatKind::Float)) { "sf2" } else { "df2" };
        let mut args = a.to_vec();
        args.extend_from_slice(b);
        // the libcall and how its result compares with 0
        let test = |tr: &mut Self, f: &str, pred: IPred| {
            let r = tr.call(&format!("__{f}{s}"), &args, &[int(32)])[0];
            let z = tr.cint(int(32), 0);
            tr.icmp1(pred, r, z)
        };
        Ok(vec![match p {
            FPred::False => self.cint(int(1), 0),
            FPred::True => self.cint(int(1), 1),
            FPred::Oeq => test(self, "eq", IPred::Eq),
            FPred::Ogt => test(self, "gt", IPred::Sgt),
            FPred::Oge => test(self, "ge", IPred::Sge),
            FPred::Olt => test(self, "lt", IPred::Slt),
            FPred::Ole => test(self, "le", IPred::Sle),
            FPred::One => {
                let o = test(self, "unord", IPred::Eq);
                let n = test(self, "ne", IPred::Ne);
                self.op2(BinOp::And, o, n)
            }
            FPred::Ord => test(self, "unord", IPred::Eq),
            FPred::Ueq => {
                let u = test(self, "unord", IPred::Ne);
                let e = test(self, "eq", IPred::Eq);
                self.op2(BinOp::Or, u, e)
            }
            FPred::Ugt => test(self, "le", IPred::Sgt),
            FPred::Uge => test(self, "lt", IPred::Sge),
            FPred::Ult => test(self, "ge", IPred::Slt),
            FPred::Ule => test(self, "gt", IPred::Sle),
            FPred::Une => test(self, "ne", IPred::Ne),
            FPred::Uno => test(self, "unord", IPred::Ne),
        }])
    }

    /// An integer of `fw` bits as one of `tw`.
    pub(super) fn resize(&mut self, fw: u32, tw: u32, signed: bool, a: &[Val]) -> Vec<Val> {
        let r = self.reg();
        if fw == tw {
            return a.to_vec();
        }
        let ext = if signed { CastOp::SExt } else { CastOp::ZExt };
        match (fw <= r, tw <= r) {
            (true, true) => vec![self.cast1(if tw > fw { ext } else { CastOp::Trunc }, a[0], int(tw))],
            (true, false) => {
                let lo = if fw < r { self.cast1(ext, a[0], int(r)) } else { a[0] };
                let hi = if signed {
                    let s = self.cint(int(r), i128::from(r - 1));
                    self.op2(BinOp::AShr, lo, s)
                } else {
                    self.cint(int(r), 0)
                };
                let hi = if tw - r < r { self.cast1(CastOp::Trunc, hi, int(tw - r)) } else { hi };
                vec![lo, hi]
            }
            (false, true) => {
                if tw < r {
                    vec![self.cast1(CastOp::Trunc, a[0], int(tw))]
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

    /// Any cast: the same bits (`bitcast`, `addrspacecast`) or [`cast`](Self::cast).
    fn cast_any(&mut self, op: CastOp, from: &T, to: &T, a: &[Val]) -> Result<Vec<Val>, Error> {
        match op {
            CastOp::BitCast => self.bitcast(from, to, a),
            CastOp::AddrSpaceCast => Ok(a.to_vec()),
            op => self.cast(op, from, to, a),
        }
    }

    fn cast(&mut self, op: CastOp, from: &T, to: &T, a: &[Val]) -> Result<Vec<Val>, Error> {
        if let (Some((n, fe)), Some((_, te))) = (self.vector(from)?, self.vector(to)?) {
            let k = a.len() / n;
            let mut out = Vec::new();
            for m in 0..n {
                out.extend(self.cast(op, &fe, &te, &a[m * k..(m + 1) * k])?);
            }
            return Ok(out);
        }
        let (fs, ts) = (self.shape(from)?, self.shape(to)?);
        let r = self.reg();
        let rets = |tr: &Self, t: &T| -> Result<Vec<T>, Error> { Ok(tr.leaves(t)?.into_iter().map(|(t, _)| t).collect()) };
        let bad = || Error(format!("{} from {from} to {to}", op.keyword()));
        Ok(match op {
            CastOp::ZExt | CastOp::SExt | CastOp::Trunc => {
                let (Shape::Int(fw), Shape::Int(tw)) = (fs, ts) else { return Err(bad()) };
                self.resize(fw, tw, op == CastOp::SExt, a)
            }
            CastOp::PtrToInt => {
                let Shape::Int(w) = ts else { return Err(bad()) };
                let p = self.legal.ptr_bits;
                if w <= r {
                    vec![self.cast1(CastOp::PtrToInt, a[0], int(w))]
                } else {
                    let lo = self.cast1(CastOp::PtrToInt, a[0], int(p));
                    self.resize(p, w, false, &[lo])
                }
            }
            CastOp::IntToPtr => vec![self.cast1(CastOp::IntToPtr, a[0], ptr())],
            CastOp::SIToFP | CastOp::UIToFP => {
                let (Shape::Int(w), Shape::Float(k)) = (fs, ts) else { return Err(bad()) };
                if !self.legal.soft_float && w <= r {
                    return Ok(vec![self.cast1(op, a[0], to.clone())]);
                }
                let signed = op == CastOp::SIToFP;
                let (ew, src) = if w <= 32 { (32, "si") } else if w <= 64 { (64, "di") } else { (128, "ti") };
                let x = self.resize(w, ew, signed, a);
                let f = format!("__float{}{src}{}", if signed { "" } else { "un" }, fsuffix(k));
                let rt = rets(self, to)?;
                self.call(&f, &x, &rt)
            }
            CastOp::FPToSI | CastOp::FPToUI => {
                let (Shape::Float(k), Shape::Int(w)) = (fs, ts) else { return Err(bad()) };
                if !self.legal.soft_float && w <= r {
                    return Ok(vec![self.cast1(op, a[0], to.clone())]);
                }
                let signed = op == CastOp::FPToSI;
                let (ew, dst) = if w <= 32 { (32, "si") } else if w <= 64 { (64, "di") } else { (128, "ti") };
                let f = format!("__fix{}{}{dst}", if signed { "" } else { "uns" }, fsuffix(k));
                let rt = rets(self, &int(ew))?;
                let x = self.call(&f, a, &rt);
                self.resize(ew, w, signed, &x)
            }
            CastOp::FPExt | CastOp::FPTrunc => {
                if !self.legal.soft_float {
                    return Ok(vec![self.cast1(op, a[0], to.clone())]);
                }
                let f = if op == CastOp::FPExt { "__extendsfdf2" } else { "__truncdfsf2" };
                let rt = rets(self, to)?;
                self.call(f, a, &rt)
            }
            CastOp::BitCast | CastOp::AddrSpaceCast => return self.cast_any(op, from, to, a),
        })
    }

    /// The same bits as another type: the scalars as they are, or through memory.
    pub(super) fn bitcast(&mut self, from: &T, to: &T, a: &[Val]) -> Result<Vec<Val>, Error> {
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

    fn load(&mut self, i: InstId, align: Option<u64>, volatile: bool, ordering: Option<Ordering>) -> Result<(), Error> {
        let inst = self.f.inst(i);
        let t = inst.ty.clone();
        let p = self.get1(&inst.args[0])?;
        if let Some(o) = ordering.filter(|&o| o != Ordering::Unordered) {
            let n = self.layout.size(&t)?;
            let o = self.cint(int(32), c_order(o));
            let it = int((n * 8) as u32);
            let rt: Vec<T> = self.leaves(&it)?.into_iter().map(|(t, _)| t).collect();
            let x = self.call(&format!("__atomic_load_{n}"), &[p, o], &rt);
            let v = self.bitcast_int(&it, &t, &x)?;
            self.set(i, v);
            return Ok(());
        }
        let l = self.leaves(&t)?;
        if l.len() == 1 && l[0].0 == t {
            let align = align.unwrap_or(self.layout.align(&t)?);
            let r = self.load_scalar(t, p, align, volatile)?;
            self.set(i, vec![r]);
            return Ok(());
        }
        let align = align.unwrap_or(self.layout.align(&t)?);
        let v = self.load_leaves_at(&t, p, align, volatile)?;
        self.set(i, v);
        Ok(())
    }

    fn store(&mut self, i: InstId, align: Option<u64>, volatile: bool, ordering: Option<Ordering>) -> Result<(), Error> {
        let inst = self.f.inst(i);
        let t = self.vty(&inst.args[0]);
        let vals = self.get(&inst.args[0])?;
        let p = self.get1(&inst.args[1])?;
        if let Some(o) = ordering.filter(|&o| o != Ordering::Unordered) {
            let n = self.layout.size(&t)?;
            let it = int((n * 8) as u32);
            let mut args = vec![p];
            args.extend(self.bitcast_int(&t, &it, &vals)?);
            args.push(self.cint(int(32), c_order(o)));
            self.call(&format!("__atomic_store_{n}"), &args, &[]);
            return Ok(());
        }
        let l = self.leaves(&t)?;
        if l.len() == 1 && l[0].0 == t {
            let align = align.unwrap_or(self.layout.align(&t)?);
            return self.store_scalar(vals[0], p, align, volatile);
        }
        let align = align.unwrap_or(self.layout.align(&t)?);
        self.store_leaves_at(&t, &vals, p, align, volatile)
    }

    /// Between an integer and a pointer or float of its size.
    fn bitcast_int(&mut self, from: &T, to: &T, a: &[Val]) -> Result<Vec<Val>, Error> {
        match (self.shape(from)?, self.shape(to)?) {
            (Shape::Int(_), Shape::Ptr) => Ok(vec![self.cast1(CastOp::IntToPtr, a[0], ptr())]),
            (Shape::Ptr, Shape::Int(w)) => Ok(vec![self.cast1(CastOp::PtrToInt, a[0], int(w))]),
            _ => self.bitcast(from, to, a),
        }
    }

    fn gep(&mut self, i: InstId, elem: &T) -> Result<(), Error> {
        let inst = self.f.inst(i);
        let base = self.get(&inst.args[0])?;
        if base.len() != 1 {
            return Err(Error("a getelementptr over a vector of pointers".into()));
        }
        let pw = self.legal.ptr_bits;
        let mut konst: i64 = 0;
        let mut terms: Vec<Val> = Vec::new();
        let mut cur = elem.clone();
        for (k, idx) in inst.args[1..].iter().enumerate() {
            let (stride, next) = if k == 0 {
                (self.layout.size(elem)?, elem.clone())
            } else {
                match self.shape(&cur)? {
                    Shape::Struct(fields, packed) => {
                        let f = Self::const_of(idx).ok_or_else(|| Error("a dynamic struct index".into()))? as usize;
                        let offs = self.layout.offsets(&fields, packed)?;
                        konst += *offs.get(f).ok_or_else(|| Error(format!("no field {f} in {cur}")))? as i64;
                        cur = fields[f].clone();
                        continue;
                    }
                    Shape::Array(_, e) | Shape::Vector(_, e) => (self.layout.size(&e)?, e),
                    _ => return Err(Error(format!("an index into {cur}"))),
                }
            };
            if let Some(c) = Self::const_of(idx) {
                konst = konst.wrapping_add((c as i64).wrapping_mul(stride as i64));
            } else {
                let w = self.width(&self.vty(idx))?;
                let l = self.get(idx)?;
                if l.len() != 1 && !self.is_wide(&self.vty(idx))? {
                    return Err(Error("a getelementptr with a vector of indices".into()));
                }
                let x = self.ptr_int(&l, w);
                let term = if stride == 1 {
                    x
                } else {
                    let s = self.cint(int(pw), i128::from(stride));
                    self.op2(BinOp::Mul, x, s)
                };
                terms.push(term);
            }
            cur = next;
        }
        let mut off: Option<Val> = None;
        for t in terms {
            off = Some(match off {
                None => t,
                Some(o) => self.op2(BinOp::Add, o, t),
            });
        }
        let p = match off {
            None if konst == 0 => base[0],
            None if i32::try_from(konst).is_ok() => self.at(base[0], konst as u64),
            o => {
                let o = match o {
                    Some(o) if konst == 0 => o,
                    Some(o) => {
                        let c = self.cint(int(pw), i128::from(konst));
                        self.op2(BinOp::Add, o, c)
                    }
                    None => self.cint(int(pw), i128::from(konst)),
                };
                self.at_dyn(base[0], o)
            }
        };
        self.set(i, vec![p]);
        Ok(())
    }

    fn alloca(&mut self, i: InstId, elem: &T, align: Option<u64>) -> Result<(), Error> {
        let inst = self.f.inst(i);
        let size = self.layout.size(elem)?;
        let align = align.unwrap_or(0).max(self.layout.align(elem)?);
        let count = inst.args.first();
        let p = match count.map_or(Some(1), Self::const_of) {
            Some(c) => self.slot(c as u64 * size, align),
            None => {
                let n = count.cloned().unwrap_or(Value::Const(Constant::int(32, 1)));
                let w = self.width(&self.vty(&n))?;
                let l = self.get(&n)?;
                let x = self.ptr_int(&l, w);
                let pw = self.legal.ptr_bits;
                let bytes = if size == 1 {
                    x
                } else {
                    let s = self.cint(int(pw), i128::from(size));
                    self.op2(BinOp::Mul, x, s)
                };
                self.val(lir::Op::Alloca { align }, vec![bytes], ptr())
            }
        };
        self.set(i, vec![p]);
        Ok(())
    }

    // ---- calls and branches ----

    /// Whether a value of `t` is a scalar of two registers (`Legal::pairs`).
    fn pair(&self, t: &T) -> Result<bool, Error> {
        let r = self.legal.reg_bits;
        Ok(match self.layout.shape(t)? {
            Shape::Int(w) => w > r && w <= 2 * r,
            Shape::Float(FloatKind::Double) => self.legal.soft_float && r == 32,
            _ => false,
        })
    }

    /// The argument words a leaf takes (a `double` of a 32-bit target two).
    fn words(&self, t: &T) -> u32 {
        match t {
            Type::Float(FloatKind::Double) => 64u32.div_ceil(self.legal.reg_bits),
            _ => 1,
        }
    }

    /// The instruction a call of an intrinsic kept for the target is ([`crate::intrinsics::Intrinsic::machine`]).
    fn kept(&self, i: InstId) -> Option<lir::Op> {
        let (name, fty) = crate::intrinsics::intrinsic_call(self.f, i)?;
        let (intr, _) = self.intrinsics.resolve(&name, &fty)?;
        intr.machine()
    }

    fn call_inst(&mut self, i: InstId) -> Result<(), Error> {
        let inst = self.f.inst(i);
        let Op::Call(call) = &inst.op else { return Err(Error("not a call".into())) };
        let Type::Function(fty) = &call.fty else { return Err(Error(format!("a call of type {}", call.fty))) };
        if let Some((name, _)) = crate::intrinsics::intrinsic_call(self.f, i) {
            let Some(m) = self.kept(i) else { return Err(Error(format!("{name} is not lowered for the target"))) };
            let mut args = Vec::new();
            for v in inst.call_args() {
                args.push(self.get1(v)?);
            }
            let tys: Vec<T> = if inst.ty.is_void() { Vec::new() } else { vec![inst.ty.clone()] };
            let r = self.emit(m, args, &tys);
            self.set(i, r);
            return Ok(());
        }
        // the callee: a symbol, inline assembly, or an address
        let callee = match &inst.args[0] {
            Value::Const(Constant { kind: ConstKind::Global(name), .. }) if !self.tls.contains(name) => Callee::Direct(name.clone()),
            Value::Const(Constant { kind: ConstKind::Asm(asm), .. }) => {
                let mut args = Vec::new();
                for v in inst.call_args() {
                    args.push(self.get1(v)?);
                }
                let tys: Vec<T> = if inst.ty.is_void() { Vec::new() } else { vec![inst.ty.clone()] };
                if tys.first().is_some_and(|t| self.leaves(t).is_ok_and(|l| l.len() != 1 || l[0].0 != *t)) {
                    return Err(Error(format!("inline assembly of a result of type {}", inst.ty)));
                }
                let r = self.emit(lir::Op::InlineAsm(asm.clone()), args, &tys);
                self.set(i, r);
                return Ok(());
            }
            _ => Callee::Indirect,
        };
        let indirect = usize::from(callee == Callee::Indirect);
        let nfixed = fty.params.len();
        let mut args = Vec::new();
        let mut abis = Vec::new();
        if indirect == 1 {
            args.push(self.get1(&inst.args[0])?);
        }
        let (mut words, mut fixed_leaves) = (0, args.len());
        for (k, v) in inst.call_args().iter().enumerate() {
            let t = self.vty(v);
            let pad = match self.legal.pairs {
                Pairs::All => true,
                Pairs::Variadic => k >= nfixed,
                Pairs::None => false,
            };
            if pad && self.pair(&t)? && words % 2 == 1 {
                let z = self.cint(int(self.legal.reg_bits), 0);
                args.push(z);
                abis.push(ArgAbi { group: 1000 + k as u32, size: self.legal.reg_bits / 8, align: self.legal.reg_bits / 8, flags: 0 });
                words += 1;
            }
            let before = args.len();
            let a = abi::Attrs::of(call.attrs.args.get(k));
            let leaves = self.get(v)?;
            self.pass(leaves, &t, &a, k as u32, &mut args, &mut abis)?;
            for &a in &args[before..] {
                words += self.words(&self.ty(a));
            }
            if k + 1 == nfixed {
                fixed_leaves = args.len();
            }
        }
        // a call on kept vectors is made on their lanes (`on_lanes`): the ABI's are the lanes
        let rets = self.packed_types(&inst.ty)?;
        let fixed = fty.vararg.then_some(if nfixed == 0 && indirect == 0 { 0 } else { fixed_leaves as u32 });
        let results = self.emit(lir::Op::Call { callee, abi: abis, fixed }, args, &rets);
        let leaves = self.unpack(&inst.ty, &results)?;
        self.set(i, leaves);
        Ok(())
    }

    /// Compares and branches, one case after another.
    fn switch(&mut self, x: &Value, default: ir::BlockId, cases: &[(Constant, ir::BlockId)]) -> Result<(), Error> {
        let t = self.vty(x);
        let xv = self.get(x)?;
        for (c, to) in cases {
            let cv = self.constant(c)?;
            let cond = self.icmp(IPred::Eq, &t, &xv, &cv)?[0];
            let args = self.edge(*to)?;
            let to = self.target(*to)?;
            let next = self.out.block(&[]);
            let then_args = args.len() as u32;
            let mut all = vec![cond];
            all.extend(args);
            self.emit(lir::Op::CondBr { then: to, then_args, else_: next }, all, &[]);
            self.cur = next;
        }
        let args = self.edge(default)?;
        let d = self.target(default)?;
        self.emit(lir::Op::Br(d), args, &[]);
        Ok(())
    }

    // ---- atomics and va_arg ----

    fn atomicrmw(&mut self, i: InstId, op: RmwOp, ordering: Ordering) -> Result<(), Error> {
        let inst = self.f.inst(i);
        let t = self.vty(&inst.args[1]);
        let n = self.layout.size(&t)?;
        let f = match op {
            RmwOp::Xchg => "exchange",
            RmwOp::Add => "fetch_add",
            RmwOp::Sub => "fetch_sub",
            RmwOp::And => "fetch_and",
            RmwOp::Nand => "fetch_nand",
            RmwOp::Or => "fetch_or",
            RmwOp::Xor => "fetch_xor",
            op => return Err(Error(format!("atomicrmw {} is not supported", op.keyword()))),
        };
        let it = int((n * 8) as u32);
        let p = self.get1(&inst.args[0])?;
        let mut args = vec![p];
        let xv = self.get(&inst.args[1])?;
        args.extend(self.bitcast_int(&t, &it, &xv)?);
        args.push(self.cint(int(32), c_order(ordering)));
        let rt: Vec<T> = self.leaves(&it)?.into_iter().map(|(t, _)| t).collect();
        let res = self.call(&format!("__atomic_{f}_{n}"), &args, &rt);
        let v = self.bitcast_int(&it, &t, &res)?;
        self.set(i, v);
        Ok(())
    }

    fn cmpxchg(&mut self, i: InstId, success: Ordering, failure: Ordering) -> Result<(), Error> {
        let inst = self.f.inst(i);
        let t = self.vty(&inst.args[1]);
        let n = self.layout.size(&t)?;
        let it = int((n * 8) as u32);
        let p = self.get1(&inst.args[0])?;
        let tmp = self.slot(n, n);
        let cmp = self.get(&inst.args[1])?;
        self.store_leaves(&t, &cmp, tmp)?;
        let nv = self.get(&inst.args[2])?;
        let mut args = vec![p, tmp];
        args.extend(self.bitcast_int(&t, &it, &nv)?);
        args.push(self.cint(int(32), c_order(success)));
        args.push(self.cint(int(32), c_order(failure)));
        let ok = self.call(&format!("__atomic_compare_exchange_{n}"), &args, &[int(8)])[0];
        let z = self.cint(int(8), 0);
        let ok = self.icmp1(IPred::Ne, ok, z);
        let mut old = self.load_leaves(&t, tmp)?;
        old.push(ok);
        self.set(i, old);
        Ok(())
    }

    fn va_arg(&mut self, i: InstId) -> Result<(), Error> {
        let VaList::Pointer { slot, max_align } = self.legal.va_list else {
            return Err(Error("va_arg on a target whose va_list is a struct".into()));
        };
        let inst = self.f.inst(i);
        let t = inst.ty.clone();
        let ap = self.get1(&inst.args[0])?;
        let mut p = self.load1(ap, ptr());
        let align = self.layout.align(&t)?.min(max_align);
        if align > slot {
            let pw = self.legal.ptr_bits;
            let n = self.cast1(CastOp::PtrToInt, p, int(pw));
            let a = self.cint(int(pw), i128::from(align - 1));
            let n = self.op2(BinOp::Add, n, a);
            let m = self.cint(int(pw), -i128::from(align));
            let n = self.op2(BinOp::And, n, m);
            p = self.cast1(CastOp::IntToPtr, n, ptr());
        }
        let v = self.load_leaves(&t, p)?;
        let size = self.layout.size(&t)?.div_ceil(slot) * slot;
        let np = self.at(p, size);
        self.store1(np, ap);
        self.set(i, v);
        Ok(())
    }
}

/// The blocks reachable from the entry, in reverse post-order.
fn rpo(f: &ir::Function) -> Vec<ir::BlockId> {
    let entry = f.layout[0];
    let mut seen = BTreeSet::new();
    let mut post = Vec::new();
    let mut stack: Vec<(ir::BlockId, usize)> = vec![(entry, 0)];
    seen.insert(entry);
    while let Some(&mut (b, ref mut i)) = stack.last_mut() {
        let succ: Vec<ir::BlockId> = f.block(b).insts.last().map(|&t| f.inst(t).op.successors()).unwrap_or_default();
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

#[cfg(test)]
mod tests {
    use alloc::string::{String, ToString};
    use alloc::vec::Vec;

    use crate::codegen::Legal;
    use crate::intrinsics::Intrinsics;
    use crate::intrinsics::{arm64, expect, riscv32, x86_64};
    use crate::ir;

    /// `src`'s functions read, their intrinsics lowered and legalized for `legal`: written.
    fn legalized(src: &str, legal: &Legal) -> String {
        let r = Intrinsics::builtin();
        let mut m = ir::parse(src).unwrap_or_else(|e| panic!("{e}\n{src}"));
        r.check(&mut m).unwrap();
        r.lower(&mut m, legal).unwrap();
        let fs = super::super::legalize(&m, legal, &r).unwrap_or_else(|e| panic!("{e}\n{src}"));
        fs.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn phis_are_block_parameters() {
        let src = "define i32 @t(i1 %c, i32 %a) {\nentry:\n  br i1 %c, label %l, label %r\nl:\n  br label %j\nr:\n  br label %j\nj:\n  %x = phi i32 [ %a, %l ], [ 7, %r ]\n  ret i32 %x\n}\n";
        expect("legal::phis_are_block_parameters", &legalized(src, &x86_64()), "func t() {\nbb0(%1: i1, %2: i32):\n  condbr bb2 bb1 %1\nbb1():\n  %3: i32 = int 7\n  br bb3 %3\nbb2():\n  br bb3 %2\nbb3(%0: i32):\n  ret %0\n}\n");
    }

    #[test]
    fn a_wide_add_carries() {
        let src = "define i64 @t(i64 %a, i64 %b) {\n  %1 = add i64 %a, %b\n  ret i64 %1\n}\n";
        expect("legal::a_wide_add_carries", &legalized(src, &riscv32()), "func t() {\nbb0(%0: i32, %1: i32, %2: i32, %3: i32):\n  %4: i32 = add %0, %2\n  %5: i1 = icmp ult %4, %0\n  %6: i32 = zext %5\n  %7: i32 = add %1, %3\n  %8: i32 = add %7, %6\n  ret %4, %8\n}\n");
    }

    #[test]
    fn soft_float_is_libcalls() {
        let src = "define double @t(double %a, double %b) {\n  %1 = fadd double %a, %b\n  %2 = fcmp olt double %1, %b\n  %3 = select i1 %2, double %a, double %1\n  ret double %3\n}\n";
        expect("legal::soft_float_is_libcalls", &legalized(src, &riscv32()), "func t() {\nbb0(%0: i32, %1: i32, %2: i32, %3: i32):\n  %4: i32, %5: i32 = call @__adddf3 %0, %1, %2, %3\n  %6: i32 = call @__ltdf2 %4, %5, %2, %3\n  %7: i32 = int 0\n  %8: i1 = icmp slt %6, %7\n  %9: i32 = select %8, %0, %4\n  %10: i32 = select %8, %1, %5\n  ret %9, %10\n}\n");
    }

    #[test]
    fn a_switch_is_compares() {
        let src = "define i32 @t(i32 %x) {\nentry:\n  switch i32 %x, label %d [\n    i32 1, label %a\n    i32 5, label %b\n  ]\na:\n  ret i32 10\nb:\n  ret i32 20\nd:\n  ret i32 0\n}\n";
        expect("legal::a_switch_is_compares", &legalized(src, &x86_64()), "func t() {\nbb0(%0: i32):\n  %1: i32 = int 1\n  %2: i1 = icmp eq %0, %1\n  condbr bb2 bb4 %2\nbb1():\n  %5: i32 = int 20\n  ret %5\nbb2():\n  %6: i32 = int 10\n  ret %6\nbb3():\n  %7: i32 = int 0\n  ret %7\nbb4():\n  %3: i32 = int 5\n  %4: i1 = icmp eq %0, %3\n  condbr bb1 bb5 %4\nbb5():\n  br bb3\n}\n");
    }

    #[test]
    fn structs_are_their_fields() {
        let src = "%struct.P = type { i32, double }\ndefine double @t(ptr %p, { i32, double } %v) {\n  %1 = load %struct.P, ptr %p\n  %2 = extractvalue %struct.P %1, 1\n  %3 = extractvalue { i32, double } %v, 1\n  %4 = fadd double %2, %3\n  %5 = getelementptr inbounds %struct.P, ptr %p, i64 2, i32 1\n  store double %4, ptr %5\n  ret double %4\n}\n";
        expect("legal::structs_are_their_fields", &legalized(src, &x86_64()), "func t() {\nbb0(%0: ptr, %1: i32, %2: double):\n  %3: i32 = load align 4 %0\n  %4: ptr = gep +8 %0\n  %5: double = load align 8 %4\n  %6: double = fadd %5, %2\n  %7: ptr = gep +40 %0\n  store align 8 %6, %7\n  ret %6\n}\n");
    }

    #[test]
    fn calls_pass_their_abi() {
        let src = "%struct.S = type { i64, i64, i64 }\ndeclare void @f(ptr sret(%struct.S), ptr byval(%struct.S), i8 signext, ...)\ndefine void @t(ptr %r, ptr %s) {\n  call void (ptr, ptr, i8, ...) @f(ptr sret(%struct.S) %r, ptr byval(%struct.S) %s, i8 signext -1, double 1.0)\n  ret void\n}\n";
        expect("legal::calls_pass_their_abi", &legalized(src, &x86_64()), "func t() {\nbb0(%0: ptr, %1: ptr):\n  %2: i64 = int 24\n  %3: ptr = alloca align 8 %2\n  %4: i64 = int 24\n  %5: ptr = call @memcpy %3, %1, %4\n  %6: i64 = load align 8 %3\n  %7: ptr = gep +8 %3\n  %8: i64 = load align 8 %7\n  %9: ptr = gep +16 %3\n  %10: i64 = load align 8 %9\n  %11: i8 = int 255\n  %12: i32 = sext %11\n  %13: double = float 0x3ff0000000000000\n  call @f fixed 5 %0, %6, %8, %10, %12, %13\n  ret\n}\n");
    }

    #[test]
    fn misaligned_accesses_are_pieces() {
        let mut legal = riscv32();
        legal.strict_align = true;
        let src = "define i32 @t(ptr %p, i64 %v) {\n  %1 = load i32, ptr %p, align 1\n  store i64 %v, ptr %p, align 2\n  ret i32 %1\n}\n";
        expect("legal::misaligned_accesses_are_pieces", &legalized(src, &legal), "func t() {\nbb0(%0: ptr, %1: i32, %2: i32):\n  %3: i8 = load align 1 %0\n  %4: i32 = zext %3\n  %5: ptr = gep +1 %0\n  %6: i8 = load align 1 %5\n  %7: i32 = zext %6\n  %8: i32 = int 8\n  %9: i32 = shl %7, %8\n  %10: i32 = or %4, %9\n  %11: ptr = gep +2 %0\n  %12: i8 = load align 1 %11\n  %13: i32 = zext %12\n  %14: i32 = int 16\n  %15: i32 = shl %13, %14\n  %16: i32 = or %10, %15\n  %17: ptr = gep +3 %0\n  %18: i8 = load align 1 %17\n  %19: i32 = zext %18\n  %20: i32 = int 24\n  %21: i32 = shl %19, %20\n  %22: i32 = or %16, %21\n  %23: i16 = trunc %1\n  store align 2 %23, %0\n  %24: i32 = int 16\n  %25: i32 = lshr %1, %24\n  %26: i16 = trunc %25\n  %27: ptr = gep +2 %0\n  store align 2 %26, %27\n  %28: ptr = gep +4 %0\n  %29: i16 = trunc %2\n  store align 2 %29, %28\n  %30: i32 = int 16\n  %31: i32 = lshr %2, %30\n  %32: i16 = trunc %31\n  %33: ptr = gep +2 %28\n  store align 2 %32, %33\n  ret %22\n}\n");
    }

    #[test]
    fn hardware_math_is_kept() {
        let src = "declare double @llvm.sqrt.f64(double)\ndefine double @t(double %a) {\n  %1 = call double @llvm.sqrt.f64(double %a)\n  ret double %1\n}\n";
        expect("legal::hardware_math_is_kept", &legalized(src, &arm64()), "func t() {\nbb0(%0: double):\n  %1: double = sqrt %0\n  ret %1\n}\n");
    }

    #[test]
    fn neon_vectors_are_kept() {
        let mut legal = arm64();
        legal.vectors = true;
        let src = "define <4 x i32> @t(<4 x i32> %a, <4 x i32> %b) {\n  %1 = add <4 x i32> %a, %b\n  %2 = add <4 x i32> %1, <i32 1, i32 2, i32 3, i32 4>\n  ret <4 x i32> %2\n}\n";
        expect("legal::neon_vectors_are_kept", &legalized(src, &legal), "func t() {\nbb0(%0: i32, %1: i32, %2: i32, %3: i32, %4: i32, %5: i32, %6: i32, %7: i32):\n  %8: <4 x i32> = undef\n  %9: i64 = int 0\n  %10: <4 x i32> = insertelement %8, %0, %9\n  %11: i64 = int 1\n  %12: <4 x i32> = insertelement %10, %1, %11\n  %13: i64 = int 2\n  %14: <4 x i32> = insertelement %12, %2, %13\n  %15: i64 = int 3\n  %16: <4 x i32> = insertelement %14, %3, %15\n  %17: <4 x i32> = undef\n  %18: i64 = int 0\n  %19: <4 x i32> = insertelement %17, %4, %18\n  %20: i64 = int 1\n  %21: <4 x i32> = insertelement %19, %5, %20\n  %22: i64 = int 2\n  %23: <4 x i32> = insertelement %21, %6, %22\n  %24: i64 = int 3\n  %25: <4 x i32> = insertelement %23, %7, %24\n  %26: <4 x i32> = add %16, %25\n  %27: <2 x i64> = zero\n  %28: i64 = int 8589934593\n  %29: i64 = int 0\n  %30: <2 x i64> = insertelement %27, %28, %29\n  %31: i64 = int 17179869187\n  %32: i64 = int 1\n  %33: <2 x i64> = insertelement %30, %31, %32\n  %34: <4 x i32> = bitcast %33\n  %35: <4 x i32> = add %26, %34\n  %36: i64 = int 0\n  %37: i32 = extractelement %35, %36\n  %38: i64 = int 1\n  %39: i32 = extractelement %35, %38\n  %40: i64 = int 2\n  %41: i32 = extractelement %35, %40\n  %42: i64 = int 3\n  %43: i32 = extractelement %35, %42\n  ret %37, %39, %41, %43\n}\n");
    }

    #[test]
    fn thread_locals_and_constant_expressions() {
        let src = "@tl = thread_local global i32 0\n@a = global [4 x i32] zeroinitializer\ndefine i32 @t() {\n  %1 = load i32, ptr @tl\n  %2 = load i32, ptr getelementptr inbounds ([4 x i32], ptr @a, i64 0, i64 3)\n  %3 = add i32 %1, %2\n  ret i32 %3\n}\n";
        expect("legal::thread_locals_and_constant_expressions", &legalized(src, &x86_64()), "func t() {\nbb0():\n  %0: ptr = tlsaddr @tl\n  %1: i32 = load align 4 %0\n  %2: ptr = addr @a\n  %3: ptr = gep +12 %2\n  %4: i32 = load align 4 %3\n  %5: i32 = add %1, %4\n  ret %5\n}\n");
    }

    #[test]
    fn a_kept_intrinsic_works_on_each_piece() {
        let src = "declare <4 x double> @llvm.sqrt.v4f64(<4 x double>)\ndefine void @t(ptr %p) {\n  %1 = load <4 x double>, ptr %p, align 8\n  %2 = call <4 x double> @llvm.sqrt.v4f64(<4 x double> %1)\n  store <4 x double> %2, ptr %p\n  ret void\n}\n";
        expect("legal::a_kept_intrinsic_works_on_each_piece", &legalized(src, &crate::intrinsics::arm64_neon()), "func t() {\nbb0(%0: ptr):\n  %1: <2 x double> = load align 8 %0\n  %2: ptr = gep +16 %0\n  %3: <2 x double> = load align 8 %2\n  %4: <2 x double> = sqrt %1\n  %5: <2 x double> = sqrt %3\n  store align 16 %4, %0\n  %6: ptr = gep +16 %0\n  store align 16 %5, %6\n  ret\n}\n");
    }
}
