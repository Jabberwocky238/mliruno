//! The SelectionDAG instruction selection both CPU targets share (`SelectionDAGISel`'s
//! matching): a block's instructions seen as the nodes a target's lowering leaves
//! (`Lowering::view`), each root matched against the generated patterns in LLVM's order,
//! single-use operands folded in.
//! Which nodes exist, the complex patterns and the predicates are each target's.

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use smallvec::SmallVec;

use super::{Constant, DagPattern, DagSrc, Func, Mvt, Sd};
use crate::codegen::lir::{BlockId, InstId, Op, Val};
use crate::ir::{BinOp, CastOp, Type};

/// What a node's operand is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kid {
    V(Val),
    /// A shift amount: the patterns' amount type, whatever its own.
    Amt(Val),
    /// An integer narrower than 32 bits as the `i32` its register holds it zero-extended to.
    Wide(Val),
    /// The compare an `icmp` is.
    Cmp(InstId),
    /// The compare of a value against zero.
    Test(Val),
    /// A constant the lowering puts there (the zero of a `Test`, the `1` of a `cset`).
    Const(i64),
    /// A condition code, the target's number.
    Cond(u8),
    Bb(BlockId),
    /// A store or a branch: the root instruction itself.
    Root(InstId),
}

pub struct View {
    pub op: Sd,
    pub vt: Option<Mvt>,
    pub kids: SmallVec<[Kid; 4]>,
}

/// `base + index (scaled) + disp`, or a stencil's frame slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Val(Val),
    Slot(Val),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Addr {
    pub base: Base,
    pub index: Option<(Val, u8)>,
    pub disp: i32,
}

/// What a pattern's named operand matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    None,
    Val(Val),
    Imm(i64),
    Addr(Addr),
    Cond(u8),
    Bb(BlockId),
    /// A register and the shift applied to it (AArch64's shifted-register operands).
    Shifted(Val, i64),
}

/// A root matched: the pattern, its operands, the flags it reads (the compare matched on its
/// own, emitted first), values copied to physical registers, the instructions folded into it.
pub struct Match<R> {
    pub pat: usize,
    pub caps: Vec<Cap>,
    pub flags: Option<Box<Match<R>>>,
    pub phys: Vec<(R, Val)>,
    pub folded: Vec<InstId>,
    /// A name bound twice to different operands (`addr:$dst` of a load and of the store it
    /// feeds must be the same address): the pattern does not match.
    clash: bool,
}

impl<R> Match<R> {
    pub fn set(&mut self, name: u8, c: Cap) {
        let n = usize::from(name);
        if self.caps.len() <= n {
            self.caps.resize(n + 1, Cap::None);
        }
        match self.caps[n] {
            Cap::None => self.caps[n] = c,
            old => self.clash |= old != c,
        }
    }
}

/// A pattern of target `T`'s table.
pub type Pattern<'t, T> = DagPattern<'t, <T as Lowering>::Opcode, <T as Lowering>::Class, <T as Lowering>::Reg, <T as Lowering>::Pred, <T as Lowering>::Complex, <T as Lowering>::SubReg, <T as Lowering>::XForm>;

/// A target's side of the selection.
pub trait Lowering: Sized {
    type Opcode: Copy;
    type Class: Copy;
    type Reg: Copy + PartialEq;
    type Pred: Copy;
    type Complex: Copy;
    type SubReg: Copy;
    type XForm: Copy;

    /// The flags register a compare defines and a branch reads.
    const FLAGS: Self::Reg;
    /// The node a condition code is (`timm` on x86, `imm` on AArch64).
    const COND: Sd;

    fn patterns<'t>() -> &'t [Pattern<'t, Self>];
    fn is_float(c: Self::Class) -> bool;
    /// The node `k` is, as the target's lowering leaves the legalized function.
    fn view(s: &Selector<'_, '_, Self>, k: Kid) -> Option<View>;
    /// A predicate on a constant.
    fn imm(p: Self::Pred, c: i64) -> bool;
    /// A predicate on the node `def` computes, part of `root`.
    fn node(p: Self::Pred, s: &Selector<'_, '_, Self>, def: Option<InstId>, root: InstId) -> bool;
    /// A complex pattern on `k`: its operands set by name.
    fn complex(s: &Selector<'_, '_, Self>, pat: Self::Complex, names: &[u8], k: Kid, root: InstId, m: &mut Match<Self::Reg>) -> bool;
}

/// Selection of one function: its matches by root instruction, and each instruction folded
/// into another.
pub struct Selected<R> {
    pub roots: BTreeMap<InstId, Match<R>>,
    pub folded: BTreeMap<InstId, InstId>,
}

pub struct Selector<'b, 'a, T: Lowering> {
    pub f: &'b Func<'a>,
    pub slots: Option<&'b BTreeMap<Val, alloc::string::String>>,
    by_root: BTreeMap<Sd, Vec<usize>>,
    taken: BTreeSet<InstId>,
    _t: core::marker::PhantomData<T>,
}

impl<'b, 'a, T: Lowering> Selector<'b, 'a, T> {
    pub fn select(f: &'b Func<'a>, slots: Option<&'b BTreeMap<Val, alloc::string::String>>) -> Selected<T::Reg> {
        let mut by_root: BTreeMap<Sd, Vec<usize>> = BTreeMap::new();
        for (i, p) in T::patterns().iter().enumerate() {
            match p.src {
                DagSrc::Node { op, .. } => by_root.entry(op).or_default().push(i),
                // `(i64 0)` and the like: a constant node.
                DagSrc::Int(_) => by_root.entry(Sd::Imm).or_default().push(i),
                _ => {}
            }
        }
        let mut s = Selector::<T> { f, slots, by_root, taken: BTreeSet::new(), _t: core::marker::PhantomData };
        let (mut roots, mut folded) = (BTreeMap::new(), BTreeMap::new());
        for &b in &f.layout {
            for &op in f.insts_of(b).iter().rev() {
                if s.taken.contains(&op) {
                    continue;
                }
                let d = f.inst(op);
                let kid = match d.op {
                    Op::Store { .. } | Op::CondBr { .. } => Kid::Root(op),
                    _ if d.results.len() == 1 => Kid::V(d.results[0]),
                    _ => continue,
                };
                if let Some(m) = s.best(kid, op) {
                    s.claim(&m, op, &mut folded);
                    roots.insert(op, m);
                }
            }
        }
        Selected { roots, folded }
    }

    fn claim(&mut self, m: &Match<T::Reg>, root: InstId, folded: &mut BTreeMap<InstId, InstId>) {
        for &f in &m.folded {
            self.taken.insert(f);
            // an address shared by several loads and stores: read where the last of them is
            // (the roots are matched last to first)
            folded.entry(f).or_insert(root);
        }
        if let Some(fl) = &m.flags {
            self.claim(fl, root, folded);
        }
    }

    pub fn mvt(&self, v: Val) -> Option<Mvt> {
        Mvt::try_from(self.f.ty(v)).ok()
    }

    /// The type of `v` when it is exactly an LLVM type (`i1`, `i7` are not their `i8`).
    pub fn exact(&self, v: Val) -> Option<Mvt> {
        let t = self.mvt(v)?;
        match self.f.ty(v) {
            Type::Int(width) if *width != t.bits() => None,
            _ => Some(t),
        }
    }

    /// The constant `v` is, sign-extended from its type.
    pub fn constant(&self, v: Val) -> Option<i64> {
        let d = self.f.def_of(v)?;
        let t = self.mvt(v)?;
        // a null pointer or an integer zero
        if matches!(self.f.op(d), Op::Zero) && !t.is_float() {
            return Some(0);
        }
        let bits = Constant::bits(self.f, d, t)?;
        Some(match t {
            Mvt::I1 | Mvt::I8 => i64::from(bits as u8 as i8),
            Mvt::I16 => i64::from(bits as u16 as i16),
            Mvt::I32 | Mvt::F32 => i64::from(bits as u32 as i32),
            _ => bits.cast_signed(),
        })
    }

    pub fn is_slot(&self, p: Val) -> bool {
        self.slots.is_some_and(|s| s.contains_key(&p))
    }

    /// The `icmp` a condition is, when it is used only here and computed in this block.
    pub fn single_icmp(&self, c: Val, user: InstId) -> Option<InstId> {
        let d = self.f.def_of(c)?;
        (matches!(self.f.op(d), Op::ICmp(_)) && self.foldable(d, user)).then_some(d)
    }

    /// An instruction whose result's low bits only its operands' low bits make
    /// (`SimplifyDemandedBits`).
    fn low_bits_only(&self, op: InstId) -> bool {
        matches!(self.f.op(op), Op::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::And | BinOp::Or | BinOp::Xor, _))
    }

    /// `op` can become part of `root`'s instructions: used once, there, in the same block
    /// before it, not taken by another root, and (a load) no write to memory between them.
    pub fn foldable(&self, op: InstId, root: InstId) -> bool {
        self.foldable_into(op, root, &[])
    }

    /// As [`foldable`](Self::foldable), its one use `root` or an instruction already folded into
    /// it (`inner`): a node under a node of the pattern.
    pub fn foldable_into(&self, op: InstId, root: InstId, inner: &[InstId]) -> bool {
        let d = self.f.inst(op);
        if self.taken.contains(&op) || d.results.len() != 1 || self.f.single_use(d.results[0]).is_none_or(|(u, _)| u != root && !inner.contains(&u)) {
            return false;
        }
        let (Some((b, i)), Some((rb, ri))) = (self.f.at(op), self.f.at(root)) else { return false };
        if b != rb || i >= ri {
            return false;
        }
        if !matches!(d.op, Op::Load { .. }) {
            return true;
        }
        self.f.insts_of(b)[i + 1..ri].iter().all(|&o| !matches!(self.f.op(o), Op::Store { .. } | Op::Call { .. } | Op::InlineAsm(_) | Op::Fence(_)))
    }

    /// A pointer plus an offset every use of which is the address of a load or store in its
    /// block after it: each takes it into its addressing mode (as `CodeGenPrepare` sinks
    /// addresses), `root` among them. Its operands are read where the last of them is (`claim`).
    pub fn shared_address(&self, g: InstId, root: InstId) -> bool {
        let d = self.f.inst(g);
        let (Some((b, i)), Some((rb, ri))) = (self.f.at(g), self.f.at(root)) else { return false };
        if b != rb || i >= ri || d.results.len() != 1 {
            return false;
        }
        self.f.users(d.results[0]).iter().all(|&(u, k)| {
            let addr = match self.f.op(u) {
                Op::Load { .. } => k == 0,
                Op::Store { .. } => k == 1,
                _ => false,
            };
            addr && self.f.at(u).is_some_and(|(ub, ui)| ub == b && ui > i)
        })
    }

    /// `op` is used once, by `user`, and sits before `root` in its block: part of an operand
    /// `root` folds in through `user` (an address's index, folded with its address).
    pub fn through(&self, op: InstId, user: InstId, root: InstId) -> bool {
        let d = self.f.inst(op);
        if d.results.len() != 1 || self.f.single_use(d.results[0]).is_none_or(|(u, _)| u != user) {
            return false;
        }
        matches!((self.f.at(op), self.f.at(root)), (Some((b, i)), Some((rb, ri))) if b == rb && i < ri)
    }

    pub fn single_use(&self, def: Option<InstId>, root: InstId) -> bool {
        def.is_some_and(|d| self.foldable(d, root) || d == root)
    }

    pub fn best(&self, kid: Kid, root: InstId) -> Option<Match<T::Reg>> {
        let view = T::view(self, kid)?;
        for &i in self.by_root.get(&view.op)? {
            let mut m = Match { pat: i, caps: Vec::new(), flags: None, phys: Vec::new(), folded: Vec::new(), clash: false };
            if self.matches(&T::patterns()[i].src, kid, root, true, &mut m) && !m.clash {
                return Some(m);
            }
        }
        None
    }

    fn matches(&self, s: &DagSrc<'_, T::Class, T::Reg, T::Pred, T::Complex>, k: Kid, root: InstId, top: bool, m: &mut Match<T::Reg>) -> bool {
        match *s {
            DagSrc::Node { op, vt, kids, preds, name } => {
                if let (Kid::Cond(c), true) = (k, op == T::COND) {
                    if let Some(n) = name {
                        m.set(n, Cap::Cond(c));
                    }
                    return true;
                }
                let Some(view) = T::view(self, k) else { return false };
                if view.op != op || (vt.is_some() && view.vt.is_some() && vt != view.vt) {
                    return false;
                }
                match op {
                    Sd::Imm | Sd::Fpimm => {
                        let c = match k {
                            Kid::V(v) | Kid::Amt(v) => match self.constant(v) {
                                Some(c) => c,
                                None => return false,
                            },
                            Kid::Wide(v) => match (self.constant(v), self.mvt(v)) {
                                (Some(c), Some(t)) if t.bits() < 32 => c & ((1 << t.bits()) - 1),
                                _ => return false,
                            },
                            Kid::Const(c) => c,
                            _ => return false,
                        };
                        if matches!(k, Kid::Amt(_)) && !(0..i64::from(Mvt::I64.bits())).contains(&c) {
                            return false;
                        }
                        if !preds.iter().all(|&p| T::imm(p, c)) {
                            return false;
                        }
                        if let Some(n) = name {
                            m.set(n, Cap::Imm(c));
                        }
                        return true;
                    }
                    Sd::Bb => {
                        let Kid::Bb(b) = k else { return false };
                        if let Some(n) = name {
                            m.set(n, Cap::Bb(b));
                        }
                        return true;
                    }
                    _ => {}
                }
                if view.kids.len() != kids.len() {
                    return false;
                }
                let def = match k {
                    Kid::V(v) | Kid::Wide(v) => self.f.def_of(v),
                    Kid::Cmp(o) | Kid::Root(o) => Some(o),
                    _ => None,
                };
                if !top {
                    match (k, def) {
                        (Kid::V(_) | Kid::Wide(_), Some(d)) if self.foldable_into(d, root, &m.folded) => m.folded.push(d),
                        (Kid::Cmp(d), _) if self.foldable(d, root) => m.folded.push(d),
                        (Kid::Test(_) | Kid::Amt(_), _) => {}
                        _ => return false,
                    }
                }
                if !preds.iter().all(|&p| T::node(p, self, def, root)) {
                    return false;
                }
                for (s, &k) in kids.iter().zip(view.kids.iter()) {
                    if !self.matches(s, k, root, false, m) {
                        return false;
                    }
                }
                if let (Kid::V(v) | Kid::Wide(v), Some(n)) = (k, name) {
                    m.set(n, Cap::Val(v));
                }
                true
            }
            DagSrc::Class { class, vt, preds, name } => {
                let (Kid::V(v) | Kid::Amt(v) | Kid::Wide(v)) = k else { return false };
                let Some(t) = self.mvt(v) else { return false };
                let t = if matches!(k, Kid::Wide(_)) && !t.is_float() && t.bits() < 32 { Mvt::I32 } else { t };
                if vt.is_some_and(|w| w != t.legal()) || T::is_float(class) != t.is_float() || !preds.iter().all(|&p| T::node(p, self, self.f.def_of(v), root)) {
                    return false;
                }
                // a 32-bit operand truncated from a 64-bit value: that value's low half (the
                // `EXTRACT_SUBREG` LLVM selects a `trunc` to, coalesced away), the trunc folded
                let v = match self.f.def_of(v) {
                    Some(d) if vt == Some(Mvt::I32) && self.mvt(v) == Some(Mvt::I32) && matches!(self.f.op(d), Op::Cast(CastOp::Trunc)) && self.foldable_into(d, root, &m.folded) => {
                        let src = self.f.args(d)[0];
                        if self.mvt(src) == Some(Mvt::I64) {
                            m.folded.push(d);
                            src
                        } else {
                            v
                        }
                    }
                    // a narrow operand (promoted to 32 bits) truncated from a wider value, of
                    // an op whose low bits only its operands' low bits make (the result's are
                    // cleared above its width when written): the wider value, the trunc folded
                    Some(d)
                        if matches!(k, Kid::Wide(_))
                            && !t.is_float()
                            && matches!(self.f.op(d), Op::Cast(CastOp::Trunc))
                            && self.mvt(v).is_some_and(|n| n.bits() < 32)
                            && self.f.single_use(v).is_some_and(|(u, _)| self.low_bits_only(u))
                            && self.foldable_into(d, root, &m.folded) =>
                    {
                        let src = self.f.args(d)[0];
                        if matches!(self.mvt(src), Some(Mvt::I32 | Mvt::I64)) {
                            m.folded.push(d);
                            src
                        } else {
                            v
                        }
                    }
                    _ => v,
                };
                if let Some(n) = name {
                    m.set(n, Cap::Val(v));
                }
                true
            }
            DagSrc::Complex { pat, names } => T::complex(self, pat, names, k, root, m),
            DagSrc::Phys(r) if r == T::FLAGS => {
                // The compare is matched on its own, its uses checked where it is.
                let at = match k {
                    Kid::Cmp(c) => c,
                    Kid::Test(_) => root,
                    _ => return false,
                };
                match self.best(k, at) {
                    Some(f) => {
                        if at != root {
                            m.folded.push(at);
                        }
                        m.flags = Some(Box::new(f));
                        true
                    }
                    None => false,
                }
            }
            DagSrc::Phys(r) => match k {
                Kid::V(v) | Kid::Amt(v) => {
                    m.phys.push((r, v));
                    true
                }
                _ => false,
            },
            DagSrc::Int(n) => match k {
                Kid::V(v) | Kid::Amt(v) => self.constant(v) == Some(n),
                Kid::Const(c) => n == c,
                _ => false,
            },
            DagSrc::Bb(name) => match k {
                Kid::Bb(b) => {
                    m.set(name, Cap::Bb(b));
                    true
                }
                _ => false,
            },
            DagSrc::Any { name } => match k {
                Kid::V(v) => {
                    if let Some(n) = name {
                        m.set(n, Cap::Val(v));
                    }
                    true
                }
                _ => false,
            },
        }
    }

    /// The common part of `selectAddr` / `SelectAddrModeIndexed`: a stencil frame slot, or a
    /// pointer plus an offset folded in (constant bytes, or a 64-bit index times 1, 2, 4 or 8
    /// and constant bytes).
    pub fn address(&self, p: Val, root: InstId, m: &mut Match<T::Reg>) -> Addr {
        if self.is_slot(p) {
            return Addr { base: Base::Slot(p), index: None, disp: 0 };
        }
        let plain = Addr { base: Base::Val(p), index: None, disp: 0 };
        let Some(g) = self.f.def_of(p) else { return plain };
        let Op::Gep(off) = *self.f.op(g) else { return plain };
        if !(self.foldable(g, root) || self.shared_address(g, root)) {
            return plain;
        }
        let base = self.f.args(g)[0];
        let out = match off {
            Some(c) => match i32::try_from(c) {
                Ok(d) => Addr { base: Base::Val(base), index: None, disp: d },
                Err(_) => return plain,
            },
            None => {
                let mut x = self.f.args(g)[1];
                if self.exact(x) != Some(Mvt::I64) {
                    return plain;
                }
                let mut disp = 0;
                // `index + c`
                if let Some(a) = self.f.def_of(x)
                    && let Op::Bin(BinOp::Add, _) = self.f.op(a)
                    && let [l, r] = self.f.args(a)[..]
                    && let Some(c) = self.constant(r).and_then(|c| i32::try_from(c).ok())
                    && self.through(a, g, root)
                {
                    m.folded.push(a);
                    disp = c;
                    x = l;
                }
                let mut scale = 1;
                // `index * 2^k`, `index << k`
                if let Some(s) = self.f.def_of(x)
                    && let [l, r] = self.f.args(s)[..]
                    && let Some(c) = self.constant(r)
                    && let Some(k) = match self.f.op(s) {
                        Op::Bin(BinOp::Mul, _) if matches!(c, 1 | 2 | 4 | 8) => Some(c as u8),
                        Op::Bin(BinOp::Shl, _) if (0..=3).contains(&c) => Some(1u8 << c),
                        _ => None,
                    }
                    && self.through(s, if disp != 0 { self.f.def_of(self.f.args(g)[1]).unwrap_or(g) } else { g }, root)
                {
                    m.folded.push(s);
                    scale = k;
                    x = l;
                }
                Addr { base: Base::Val(base), index: Some((x, scale)), disp }
            }
        };
        m.folded.push(g);
        out
    }
}
