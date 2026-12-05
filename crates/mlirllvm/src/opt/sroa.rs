//! `sroa` (LLVM's `SROAPass`): each alloca of the entry block (the last first) cut into the
//! partitions LLVM's `AllocaSlices` makes of its loads, stores, `memset`s and lifetime markers
//! (the bytes each touches, sorted by offset; `memset`s, lifetime markers and loads and stores
//! of whole integers splittable), each partition a new alloca `<name>.sroa.<k>` (`k` the
//! number of slices before it) of the type its loads and stores use, or the alloca itself when
//! the partition is all of it in its own type; a `memset` becomes a store of its byte repeated
//! into each partition it covers, a `memcpy` a load of each partition's bytes from the other
//! side and a store of it (`<partition>.<offset>.copyload`, the other side's address
//! `<partition>.<offset>.<other>.sroa_idx`; an alloca there is looked at again), lifetime
//! markers go; then all the new allocas promoted to SSA values ([`super::mem2reg`]) in one go.
//! An alloca nothing uses is removed.
//!
//! Only allocas whose every partition SROA would promote, reached through constant
//! `getelementptr`s by loads and stores (not volatile, not atomic) of a scalar type and
//! `memset`s / `memcpy`s of a constant length (a `memset` of a constant byte) over whole
//! partitions: each partition's loads and stores over all of it and of one type, a partition
//! only a `memset` or `memcpy` covers of a native integer (or float, or pointer) type. Others
//! are left as they are. Not (yet): `memmove`, loads and stores of several types or sizes over
//! the same bytes (integer widening, vectors), phis and selects of pointers into an alloca,
//! aggregate loads and stores.

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::mem2reg::promote_these;
use super::{Context, FunctionPass};
use crate::codegen::{Layout, Shape};
use crate::ir::{BinOp, BlockId, CastOp, ConstExpr, ConstKind, Constant, FloatKind, Function, GepFlags, Inst, InstId, Op, Type, Value};

pub struct Sroa;

impl FunctionPass for Sroa {
    fn name(&self) -> &str {
        "sroa"
    }

    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool {
        run(f, cx.layout)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Load,
    Store,
    /// A `memset` of this byte.
    MemSet(u8),
    /// A `memcpy` into the alloca (`true`) or out of it.
    MemCpy(bool),
    Lifetime,
}

/// A use of an alloca: by what, at what bytes (LLVM's `Slice`).
struct Slice {
    inst: InstId,
    /// The operand that is the pointer.
    operand: usize,
    begin: u64,
    end: u64,
    splittable: bool,
    kind: Kind,
    /// What a load or store reads or writes.
    ty: Type,
    /// A volatile load or store: the partition is not promoted.
    volatile: bool,
}

/// A partition (LLVM's `Partition`): its bytes, the slices that start in it (`si..sj`) and
/// those of earlier ones that reach into it.
struct Part {
    begin: u64,
    end: u64,
    si: usize,
    sj: usize,
    tails: Vec<usize>,
}

impl Part {
    /// Its slices: the tails, then those that start in it.
    fn slices(&self) -> impl Iterator<Item = usize> + '_ {
        self.tails.iter().copied().chain(self.si..self.sj)
    }
}

/// What an alloca is to SROA.
enum Plan {
    Dead,
    Leave,
    /// Its slices, sorted, its partitions with the type of each, and the geps into it.
    /// Each partition with whether it is promoted.
    Split(Vec<Slice>, Vec<(Part, Type, bool)>, Vec<InstId>),
}

/// The users of each instruction (in program order, a new one last) and its block, kept as
/// SROA adds and removes instructions.
struct State {
    /// The bits of a pointer, of an index.
    ptr_bits: u32,
    users: Vec<Vec<(InstId, usize)>>,
    block: Vec<Option<BlockId>>,
    dead: Vec<bool>,
    names: BTreeSet<String>,
}

impl State {
    fn users(&self, i: InstId) -> impl DoubleEndedIterator<Item = (InstId, usize)> + '_ {
        self.users[i.0 as usize].iter().copied().filter(|u| !self.dead[u.0.0 as usize])
    }

    /// Puts `inst` before `at`.
    fn insert(&mut self, f: &mut Function, at: InstId, inst: Inst) -> InstId {
        let i = f.new_inst(inst);
        let n = f.insts.len();
        self.users.resize(n, Vec::new());
        self.block.resize(n, None);
        self.dead.resize(n, false);
        let Some(b) = self.block[at.0 as usize] else { unreachable!() };
        let k = f.block(b).insts.iter().position(|&x| x == at).unwrap_or(0);
        f.block_mut(b).insts.insert(k, i);
        self.block[i.0 as usize] = Some(b);
        for (k, a) in f.inst(i).args.iter().enumerate() {
            if let Value::Inst(d) = a {
                self.users[d.0 as usize].push((i, k));
            }
        }
        i
    }

    fn remove(&mut self, f: &mut Function, i: InstId) {
        if core::mem::replace(&mut self.dead[i.0 as usize], true) {
            return;
        }
        if let Some(b) = self.block[i.0 as usize] {
            f.remove(b, i);
        }
        if let Some(n) = &f.inst(i).name {
            self.names.remove(n);
        }
    }

    fn name(&mut self, f: &mut Function, base: &str) -> String {
        f.unique_name(base, &mut self.names)
    }

    /// Every use of `old` becomes `new` (LLVM's `replaceAllUsesWith`).
    fn replace(&mut self, f: &mut Function, old: InstId, new: &Value) {
        let users = core::mem::take(&mut self.users[old.0 as usize]);
        for (u, k) in users {
            if self.dead[u.0 as usize] {
                continue;
            }
            f.inst_mut(u).args[k] = new.clone();
            if let Value::Inst(n) = new {
                self.users[n.0 as usize].push((u, k));
            }
        }
    }
}

/// The fields of an aggregate type (`None` for a single value).
fn fields(layout: &Layout, ty: &Type) -> Option<Vec<Type>> {
    match layout.shape(ty).ok()? {
        Shape::Struct(fs, _) => Some(fs),
        Shape::Array(n, e) => Some(vec![e; n as usize]),
        _ => None,
    }
}

/// Field `k` of a constant aggregate, if it folds.
fn const_field(layout: &Layout, c: &Constant, k: usize) -> Option<Constant> {
    let ty = fields(layout, &c.ty)?.get(k)?.clone();
    let kind = match &c.kind {
        ConstKind::Aggregate(es) => return es.get(k).cloned(),
        ConstKind::Str(bytes) => ConstKind::Int(u128::from(*bytes.get(k)?)),
        ConstKind::Zero => super::simplify::zero_kind(&ty),
        k @ (ConstKind::Undef | ConstKind::Poison) => k.clone(),
        _ => return None,
    };
    Some(Constant { ty, kind })
}

/// What splitting an aggregate load or store emits for one field: the access, its type, the
/// indices of the field, its name.
struct Splitter {
    at: InstId,
    ptr: Value,
    base: Type,
    align: Option<u64>,
    /// The load's value being built, or the stored value.
    agg: Value,
    load: bool,
}

impl Splitter {
    /// LLVM's `OpSplitter::emitSplitOps`.
    fn emit(&mut self, f: &mut Function, layout: &Layout, st: &mut State, ty: &Type, idx: &mut Vec<u32>, name: &str) {
        if let Some(fs) = fields(layout, ty) {
            for (k, ft) in fs.iter().enumerate() {
                idx.push(k as u32);
                self.emit(f, layout, st, ft, idx, &format!("{name}.{k}"));
                idx.pop();
            }
            return;
        }
        let path: Vec<i64> = core::iter::once(0).chain(idx.iter().map(|&k| i64::from(k))).collect();
        let off = layout.offset(&self.base, &path).map_or(0, |o| o.0 as u64);
        let align = self.align.map(|a| common_align(a, off));
        let gep_args: Vec<Value> = core::iter::once(self.ptr.clone()).chain(path.iter().map(|&k| Value::Const(Constant::int(32, k as u128)))).collect();
        let ptr_ty = f.value_type(&self.ptr);
        let gep = |st: &mut State, f: &mut Function| {
            let n = st.name(f, &format!("{name}.gep"));
            let g = Inst { op: Op::Gep { elem: self.base.clone(), flags: GepFlags { inbounds: true, ..Default::default() } }, ty: ptr_ty.clone(), args: gep_args.clone(), name: Some(n) };
            Value::Inst(st.insert(f, self.at, g))
        };
        if self.load {
            let g = gep(st, f);
            let n = st.name(f, &format!("{name}.load"));
            let l = st.insert(f, self.at, Inst { op: Op::Load { align, volatile: false, atomic: None }, ty: ty.clone(), args: vec![g], name: Some(n) });
            let n = st.name(f, &format!("{name}.insert"));
            let i = Inst { op: Op::InsertValue(idx.clone()), ty: self.base.clone(), args: vec![self.agg.clone(), Value::Inst(l)], name: Some(n) };
            self.agg = Value::Inst(st.insert(f, self.at, i));
        } else {
            let folded = match &self.agg {
                Value::Const(c) => idx.iter().try_fold(c.clone(), |c, &k| const_field(layout, &c, k as usize)).map(Value::Const),
                _ => None,
            };
            let v = match folded {
                Some(v) => v,
                None => {
                    let n = st.name(f, &format!("{name}.extract"));
                    let e = Inst { op: Op::ExtractValue(idx.clone()), ty: ty.clone(), args: vec![self.agg.clone()], name: Some(n) };
                    Value::Inst(st.insert(f, self.at, e))
                }
            };
            let g = gep(st, f);
            st.insert(f, self.at, Inst { op: Op::Store { align, volatile: false, atomic: None }, ty: Type::Void, args: vec![v, g], name: None });
        }
    }
}

/// LLVM's `AggLoadStoreRewriter`: each load and store of an aggregate through `a` (through
/// geps, phis, selects) split into one of each field.
fn split_aggregates(f: &mut Function, layout: &Layout, st: &mut State, a: InstId) -> bool {
    let Op::Alloca { elem, .. } = &f.inst(a).op else { return false };
    if st.users(a).next().is_none() || f.inst(a).args.first().is_some_and(|n| n.as_const().and_then(super::fold::int).map(|x| x.1) != Some(1)) {
        return false;
    }
    if !layout.size(elem).is_ok_and(|s| s > 0) {
        return false;
    }
    let mut changed = false;
    let mut visited: BTreeSet<InstId> = BTreeSet::new();
    let mut queue: Vec<(InstId, usize)> = Vec::new();
    let enqueue = |st: &State, i: InstId, visited: &mut BTreeSet<InstId>, queue: &mut Vec<(InstId, usize)>| {
        for (u, k) in st.users(i).rev() {
            if visited.insert(u) {
                queue.push((u, k));
            }
        }
    };
    enqueue(st, a, &mut visited, &mut queue);
    while let Some((u, k)) = queue.pop() {
        if st.dead[u.0 as usize] {
            continue;
        }
        let inst = f.inst(u);
        match &inst.op {
            Op::Load { align, volatile: false, atomic: None } if fields(layout, &inst.ty).is_some() => {
                let ty = inst.ty.clone();
                let name = format!("{}.fca", inst.name.clone().unwrap_or_default());
                let mut sp = Splitter { at: u, ptr: inst.args[0].clone(), base: ty.clone(), align: *align, agg: Value::Const(Constant::poison(ty.clone())), load: true };
                sp.emit(f, layout, st, &ty, &mut Vec::new(), &name);
                st.replace(f, u, &sp.agg);
                st.remove(f, u);
                changed = true;
            }
            Op::Store { align, volatile: false, atomic: None } if k == 1 && fields(layout, &f.value_type(&inst.args[0])).is_some() => {
                let v = inst.args[0].clone();
                let ty = f.value_type(&v);
                let name = format!("{}.fca", f.value_name(&v));
                let mut sp = Splitter { at: u, ptr: inst.args[1].clone(), base: ty.clone(), align: *align, agg: v, load: false };
                sp.emit(f, layout, st, &ty, &mut Vec::new(), &name);
                st.remove(f, u);
                changed = true;
            }
            Op::Gep { .. } | Op::Phi { .. } | Op::Select(_) | Op::Cast(CastOp::BitCast | CastOp::AddrSpaceCast, _) => enqueue(st, u, &mut visited, &mut queue),
            _ => {}
        }
    }
    changed
}

/// The alloca a pointer is into (through constant geps and bitcasts), if one.
fn alloca_of(f: &Function, v: &Value) -> Option<InstId> {
    let mut v = v.clone();
    while let Value::Inst(i) = v {
        match &f.inst(i).op {
            Op::Alloca { .. } => return Some(i),
            Op::Gep { .. } if f.inst(i).args[1..].iter().all(|a| a.as_const().is_some()) => v = f.inst(i).args[0].clone(),
            Op::Cast(CastOp::BitCast, _) => v = f.inst(i).args[0].clone(),
            _ => return None,
        }
    }
    None
}

/// LLVM's `commonAlignment`.
fn common_align(a: u64, off: u64) -> u64 {
    if off == 0 { a } else { a.min(1 << off.trailing_zeros()) }
}

pub fn run(f: &mut Function, layout: &Layout) -> bool {
    let Some(entry) = f.entry() else { return false };
    let insts = &f.block(entry).insts;
    let mut work: Vec<InstId> = insts[..insts.len().saturating_sub(1)].iter().copied().filter(|&i| matches!(f.inst(i).op, Op::Alloca { .. })).collect();
    let mut changed = false;
    // LLVM's rounds: the allocas stored pointers of are looked at again after promotion
    while !work.is_empty() {
        let (c, post) = round(f, layout, work);
        changed |= c;
        work = post;
    }
    changed
}

/// The pointer `v` is, through `inbounds` geps and casts (LLVM's `stripInBoundsOffsets`).
fn strip_inbounds(f: &Function, v: &Value) -> Value {
    let mut v = v.clone();
    while let Value::Inst(i) = v {
        match &f.inst(i).op {
            Op::Gep { flags, .. } if flags.inbounds => v = f.inst(i).args[0].clone(),
            Op::Cast(CastOp::BitCast | CastOp::AddrSpaceCast, _) => v = f.inst(i).args[0].clone(),
            _ => break,
        }
    }
    v
}

/// SROA's allocas `work`, then promotion: whether it changed anything, and the allocas to look
/// at again.
fn round(f: &mut Function, layout: &Layout, mut work: Vec<InstId>) -> (bool, Vec<InstId>) {
    let n = f.insts.len();
    let mut st = State { ptr_bits: (layout.ptr_bytes * 8) as u32, users: vec![Vec::new(); n], block: vec![None; n], dead: vec![false; n], names: f.names() };
    for (b, i) in f.walk() {
        st.block[i.0 as usize] = Some(b);
        for (k, a) in f.inst(i).args.iter().enumerate() {
            if let Value::Inst(d) = a {
                st.users[d.0 as usize].push((i, k));
            }
        }
    }
    let mut promotable: Vec<InstId> = Vec::new();
    let mut post: Vec<InstId> = Vec::new();
    let mut changed = false;
    while let Some(a) = work.pop() {
        changed |= split_aggregates(f, layout, &mut st, a);
        let (slices, parts, geps) = match plan(f, layout, &st, &promotable, a) {
            Plan::Leave => continue,
            Plan::Dead => {
                st.remove(f, a);
                changed = true;
                continue;
            }
            Plan::Split(slices, parts, geps) => (slices, parts, geps),
        };
        changed = true;
        let Op::Alloca { elem, align, addrspace, .. } = f.inst(a).op.clone() else { unreachable!() };
        let base = f.inst(a).name.clone().unwrap_or_default();
        let mut reused = false;
        // the loads and stores rewritten as new ones
        let mut split: Vec<InstId> = Vec::new();
        // the names of the loads renamed, freed when the alloca is done
        let mut renamed: Vec<String> = Vec::new();
        for (p, ty, promote) in &parts {
            let part = if *ty == elem && p.begin == 0 {
                reused = true;
                a
            } else {
                let name = st.name(f, &format!("{base}.sroa.{}", p.si));
                // no more than the type's ABI one: the type's preferred one (LLVM's `IsUnconstrained`)
                let align = align.map(|x| common_align(x, p.begin)).map(|x| match (layout.align(ty), layout.pref_align(ty)) {
                    (Ok(t), Ok(pref)) if x <= t => pref,
                    _ => x,
                });
                st.insert(f, a, Inst { op: Op::Alloca { elem: ty.clone(), align, addrspace, inalloca: false }, ty: Type::Ptr(addrspace), args: Vec::new(), name: Some(name) })
            };
            let part_name = f.inst(part).name.clone().unwrap_or_default();
            let part_align = match f.inst(part).op {
                Op::Alloca { align, .. } => align,
                _ => None,
            };
            let widen = int_widening(layout, &slices, p, ty);
            for s in p.slices() {
                let s = &slices[s];
                // LLVM's rewritten load's name: `load` on an integer partition, else the old one's,
                // after the partition and offset
                let load_name = |f: &Function| {
                    let old = if widen && s.ty.is_int() { "load" } else { f.inst(s.inst).name.as_deref().unwrap_or("") };
                    format!("{part_name}.{}.{old}", s.begin)
                };
                // a pointer stored: the alloca it is of looked at again (LLVM's
                // `visitStoreInst`)
                if s.kind == Kind::Store
                    && f.value_type(&f.inst(s.inst).args[0]).is_ptr()
                    && let Value::Inst(o) = strip_inbounds(f, &f.inst(s.inst).args[0])
                    && matches!(f.inst(o).op, Op::Alloca { .. })
                    && !post.contains(&o)
                {
                    post.push(o);
                }
                if !promote {
                    rewrite_unpromoted(f, layout, &mut st, s, p, part, part_align, &mut work, &mut split);
                    continue;
                }
                match s.kind {
                    Kind::Load if s.begin >= p.begin && s.end <= p.end && s.ty == *ty => {
                        // a new load in LLVM, the old one going with the alloca's dead
                        let name = load_name(f);
                        let name = st.name(f, &name);
                        if let Some(old) = f.inst_mut(s.inst).name.replace(name) {
                            renamed.push(old);
                        }
                        f.inst_mut(s.inst).args[s.operand] = Value::Inst(part);
                    }
                    Kind::Store if s.begin >= p.begin && s.end <= p.end && s.ty == *ty => f.inst_mut(s.inst).args[s.operand] = Value::Inst(part),
                    // an element of a vector (LLVM's `rewriteVectorizedLoadInst` /
                    // `rewriteVectorizedStoreInst`): the vector loaded, the element extracted or
                    // inserted
                    Kind::Load | Kind::Store if let Some(k) = vector_element(layout, ty, s, p) => {
                        let prefix = format!("{part_name}.{}.", s.begin);
                        let name = st.name(f, &format!("{prefix}load"));
                        let l = st.insert(f, s.inst, Inst { op: Op::Load { align: part_align, volatile: false, atomic: None }, ty: ty.clone(), args: vec![Value::Inst(part)], name: Some(name) });
                        let idx = Value::Const(Constant::int(64, u128::from(k)));
                        if s.kind == Kind::Load {
                            let name = st.name(f, &format!("{prefix}vec.extract"));
                            let e = st.insert(f, s.inst, Inst { op: Op::ExtractElement, ty: s.ty.clone(), args: vec![Value::Inst(l), idx], name: Some(name) });
                            st.replace(f, s.inst, &Value::Inst(e));
                        } else {
                            let name = st.name(f, &format!("{prefix}vec.insert"));
                            let v = f.inst(s.inst).args[0].clone();
                            let n = st.insert(f, s.inst, Inst { op: Op::InsertElement, ty: ty.clone(), args: vec![Value::Inst(l), v, idx], name: Some(name) });
                            st.insert(f, s.inst, Inst { op: Op::Store { align: part_align, volatile: false, atomic: None }, ty: Type::Void, args: vec![Value::Inst(n), Value::Inst(part)], name: None });
                        }
                        split.push(s.inst);
                    }
                    Kind::Load => {
                        // a load of another type, or a piece of a wider integer load
                        let prefix = format!("{part_name}.{}.", s.begin);
                        let name = load_name(f);
                        let lname = Some(st.name(f, &name));
                        let l = st.insert(f, s.inst, Inst { op: Op::Load { align: part_align, volatile: false, atomic: None }, ty: ty.clone(), args: vec![Value::Inst(part)], name: lname });
                        if s.begin >= p.begin && s.end <= p.end {
                            let v = if widen && s.ty.is_int() && s.ty != *ty {
                                // LLVM's `rewriteIntegerLoad`: the integer the partition is,
                                // the load's bytes taken out
                                let int = Type::Int(bits(layout, ty) as u32);
                                let v = convert(f, &mut st, s.inst, Value::Inst(l), &int);
                                let off = int_offset(layout, ty, &s.ty, s.begin - p.begin);
                                extract_integer(f, &mut st, s.inst, v, &s.ty, off, &format!("{prefix}extract"))
                            } else {
                                convert(f, &mut st, s.inst, Value::Inst(l), &s.ty)
                            };
                            st.replace(f, s.inst, &v);
                            split.push(s.inst);
                        } else {
                            let narrow = Type::Int(((p.end - p.begin) * 8) as u32);
                            let v = convert(f, &mut st, s.inst, Value::Inst(l), &narrow);
                            insert_integer(f, &mut st, s.inst, v, split_offset(layout, s, p), &format!("{prefix}insert"));
                            if !split.contains(&s.inst) {
                                split.push(s.inst);
                            }
                        }
                    }
                    Kind::Store => {
                        let prefix = format!("{part_name}.{}.", s.begin);
                        // of a vector of another type: LLVM's `rewriteVectorizedStoreInst` loads
                        // the vector to mix in, for nothing when all of it is stored
                        if fixed_vector(ty) {
                            let name = st.name(f, &format!("{prefix}load"));
                            renamed.push(name);
                        }
                        let mut v = f.inst(s.inst).args[0].clone();
                        if s.begin < p.begin || s.end > p.end {
                            let narrow = Type::Int(((p.end - p.begin) * 8) as u32);
                            v = extract_integer(f, &mut st, s.inst, v, &narrow, split_offset(layout, s, p), &format!("{prefix}extract"));
                        } else if widen && s.ty.is_int() && bits(layout, &s.ty) != bits(layout, ty) {
                            // LLVM's `rewriteIntegerStore`: put into the integer the partition is
                            let int = Type::Int(bits(layout, ty) as u32);
                            let name = st.name(f, &format!("{prefix}oldload"));
                            let old = st.insert(f, s.inst, Inst { op: Op::Load { align: part_align, volatile: false, atomic: None }, ty: ty.clone(), args: vec![Value::Inst(part)], name: Some(name) });
                            let old = convert(f, &mut st, s.inst, Value::Inst(old), &int);
                            let off = int_offset(layout, ty, &s.ty, s.begin - p.begin);
                            v = put_integer(f, &mut st, s.inst, old, v, off, &format!("{prefix}insert"));
                        }
                        let v = convert(f, &mut st, s.inst, v, ty);
                        st.insert(f, s.inst, Inst { op: Op::Store { align: part_align, volatile: false, atomic: None }, ty: Type::Void, args: vec![v, Value::Inst(part)], name: None });
                        if !split.contains(&s.inst) {
                            split.push(s.inst);
                        }
                    }
                    Kind::MemSet(byte) => {
                        let Some(v) = splat(ty, byte) else { unreachable!() };
                        st.insert(f, s.inst, Inst { op: Op::Store { align: part_align, volatile: false, atomic: None }, ty: Type::Void, args: vec![Value::Const(v), Value::Inst(part)], name: None });
                    }
                    Kind::MemCpy(into) => {
                        // LLVM's `visitMemTransferInst`: a load of the other side and a store
                        // of it, named after the partition and where the memcpy was
                        let prefix = format!("{part_name}.{}.", s.begin);
                        let k = if into { 2 } else { 1 };
                        let other = f.inst(s.inst).args[k].clone();
                        let other_align = match &f.inst(s.inst).op {
                            Op::Call(c) => c.attrs.args.get(k - 1).and_then(|x| x.align()).unwrap_or(1),
                            _ => 1,
                        };
                        let off = p.begin - s.begin;
                        let other_align = common_align(other_align, off);
                        let adj = adjusted(f, &mut st, s.inst, &other, off, &prefix);
                        let (from, to) = if into { (adj, Value::Inst(part)) } else { (Value::Inst(part), adj) };
                        let from_align = if into { Some(other_align) } else { part_align };
                        let name = st.name(f, &format!("{prefix}copyload"));
                        let l = st.insert(f, s.inst, Inst { op: Op::Load { align: from_align, volatile: false, atomic: None }, ty: ty.clone(), args: vec![from], name: Some(name) });
                        let to_align = if into { part_align } else { Some(other_align) };
                        st.insert(f, s.inst, Inst { op: Op::Store { align: to_align, volatile: false, atomic: None }, ty: Type::Void, args: vec![Value::Inst(l), to], name: None });
                        if let Some(o) = alloca_of(f, &other)
                            && !work.contains(&o)
                        {
                            work.push(o);
                        }
                    }
                    Kind::Lifetime => {}
                }
            }
            if *promote {
                promotable.push(part);
            } else if part != a && !work.contains(&part) {
                // not promoted: looked at again, for what splitting this one shows
                work.push(part);
            }
        }
        for s in &slices {
            if matches!(s.kind, Kind::MemSet(_) | Kind::MemCpy(_) | Kind::Lifetime) {
                st.remove(f, s.inst);
            }
        }
        for i in split {
            // what still uses a split load (the innermost insert) takes undef
            if matches!(f.inst(i).op, Op::Load { .. }) {
                let undef = Value::Const(Constant::undef(f.inst(i).ty.clone()));
                st.replace(f, i, &undef);
            }
            st.remove(f, i);
        }
        for g in geps {
            st.remove(f, g);
        }
        if !reused {
            st.remove(f, a);
        }
        for n in renamed {
            st.names.remove(&n);
        }
    }
    post.retain(|&a| !st.dead[a.0 as usize]);
    if !promotable.is_empty() {
        promote_these(f, promotable);
        changed = true;
    }
    // what promotion took away
    post.retain(|&a| f.walk().any(|(_, i)| i == a));
    (changed, post)
}

/// `other` `off` bytes on (LLVM's `getAdjustedPtr`): a constant `getelementptr` of a constant,
/// else an `i8` one before `at` named `<prefix><other>.sroa_idx`.
fn adjusted(f: &mut Function, st: &mut State, at: InstId, other: &Value, off: u64, prefix: &str) -> Value {
    if off == 0 {
        return other.clone();
    }
    let flags = GepFlags { inbounds: true, ..Default::default() };
    // an index as wide as the pointer
    let idx = Constant::int(st.ptr_bits, u128::from(off));
    if let Value::Const(c) = other {
        return Value::Const(Constant { ty: c.ty.clone(), kind: ConstKind::Expr(Box::new(ConstExpr::Gep { flags, elem: Type::Int(8), base: c.clone(), indices: vec![idx] })) });
    }
    let name = st.name(f, &format!("{prefix}{}.sroa_idx", f.value_name(other)));
    let g = Inst { op: Op::Gep { elem: Type::Int(8), flags }, ty: f.value_type(other), args: vec![other.clone(), Value::Const(idx)], name: Some(name) };
    Value::Inst(st.insert(f, at, g))
}

/// The name of an old pointer in the name of a new one (LLVM's `getNewAllocaSlicePtr`): after
/// its last `.sroa.<index>.<offset>.`, before any `.sroa_`.
fn sroa_stem(name: &str) -> &str {
    let mut n = name;
    if let Some(k) = n.rfind(".sroa.") {
        n = &n[k + ".sroa.".len()..];
        let digits = |x: &str| x.find(|c: char| !c.is_ascii_digit());
        if let Some(i) = digits(n)
            && n.as_bytes()[i] == b'.'
        {
            n = &n[i + 1..];
            if let Some(o) = digits(n)
                && n.as_bytes()[o] == b'.'
            {
                n = &n[o + 1..];
            }
        }
    }
    n.find(".sroa_").map_or(n, |k| &n[..k])
}

/// A slice of a partition not promoted made one of the new alloca `part`: a load or store of
/// it, a `memcpy` of the partition's bytes between it and the other side, a lifetime marker of
/// it.
#[allow(clippy::too_many_arguments)]
fn rewrite_unpromoted(f: &mut Function, layout: &Layout, st: &mut State, s: &Slice, p: &Part, part: InstId, part_align: Option<u64>, work: &mut Vec<InstId>, gone: &mut Vec<InstId>) {
    let mut call = f.inst(s.inst).clone();
    match s.kind {
        // a new load or store of the new alloca (LLVM's `visitLoadInst` / `visitStoreInst`): of
        // all of it if of a type it converts to or from, else of its bytes there (a pointer
        // `<partition>.<offset>.<old pointer>.sroa_idx`); a store over more than the partition
        // storing its part; a load named `<partition>.<offset>.<old name>`
        Kind::Load | Kind::Store => {
            let part_name = f.inst(part).name.clone().unwrap_or_default();
            let prefix = format!("{part_name}.{}.", s.begin);
            let Op::Alloca { elem: ty, .. } = f.inst(part).op.clone() else { unreachable!() };
            let (begin, end) = (s.begin.max(p.begin), s.end.min(p.end));
            let old_ptr = f.value_name(&call.args[s.operand]);
            let mut inst = call;
            if s.kind == Kind::Store && (s.begin < p.begin || s.end > p.end) {
                let narrow = Type::Int(((end - begin) * 8) as u32);
                inst.args[0] = extract_integer(f, st, s.inst, inst.args[0].clone(), &narrow, split_offset(layout, s, p), &format!("{prefix}extract"));
            }
            let vty = if s.kind == Kind::Store { f.value_type(&inst.args[0]) } else { inst.ty.clone() };
            let whole = begin == p.begin && end == p.end && if s.kind == Kind::Store { convertible(layout, &vty, &ty) } else { convertible(layout, &ty, &vty) };
            let off = begin - p.begin;
            let (ptr, align) = if whole || off == 0 {
                (Value::Inst(part), part_align)
            } else {
                let name = st.name(f, &format!("{prefix}{}.sroa_idx", sroa_stem(&old_ptr)));
                let flags = GepFlags { inbounds: true, ..Default::default() };
                let idx = Value::Const(Constant::int(st.ptr_bits, u128::from(off)));
                let g = st.insert(f, s.inst, Inst { op: Op::Gep { elem: Type::Int(8), flags }, ty: f.inst(part).ty.clone(), args: vec![Value::Inst(part), idx], name: Some(name) });
                (Value::Inst(g), part_align.map(|a| common_align(a, off)))
            };
            inst.args[s.operand] = ptr;
            match &mut inst.op {
                Op::Load { align: a, .. } | Op::Store { align: a, .. } => *a = align,
                _ => unreachable!(),
            }
            if whole && s.kind == Kind::Store {
                inst.args[0] = convert(f, st, s.inst, inst.args[0].clone(), &ty);
            }
            if s.kind == Kind::Load {
                let old = f.inst(s.inst).name.clone().unwrap_or_default();
                inst.name = Some(st.name(f, &format!("{prefix}{old}")));
                if whole {
                    inst.ty = ty.clone();
                }
            }
            let n = st.insert(f, s.inst, inst);
            if s.kind == Kind::Load {
                let v = convert(f, st, s.inst, Value::Inst(n), &vty);
                st.replace(f, s.inst, &v);
            }
            gone.push(s.inst);
        }
        // the whole of the alloca, kept: a memcpy of all of it stays as it is
        Kind::MemCpy(_) if s.begin == p.begin && s.end == p.end && alloca_of(f, &call.args[s.operand]) == Some(part) => {
            call.args[s.operand] = Value::Inst(part);
            st.insert(f, s.inst, call);
        }
        Kind::MemCpy(into) => {
            let part_name = f.inst(part).name.clone().unwrap_or_default();
            let prefix = format!("{part_name}.{}.", s.begin);
            let k = if into { 2 } else { 1 };
            let other = call.args[k].clone();
            let Op::Call(c) = &mut call.op else { unreachable!() };
            let other_align = c.attrs.args.get(k - 1).and_then(|x| x.align()).unwrap_or(1);
            let off = p.begin - s.begin;
            let other_align = common_align(other_align, off);
            let adj = adjusted(f, st, s.inst, &other, off, &prefix);
            let (dst, src, dst_align, src_align) = if into { (Value::Inst(part), adj.clone(), part_align, Some(other_align)) } else { (adj.clone(), Value::Inst(part), Some(other_align), part_align) };
            // LLVM's `CreateMemCpy`: the alignments, nothing else
            let attr = |a: Option<u64>| crate::ir::ParamAttrs(a.map(crate::ir::Attr::Align).into_iter().collect());
            c.attrs.args = vec![attr(dst_align), attr(src_align)];
            let len_ty = f.value_type(&call.args[3]);
            let Type::Int(w) = len_ty else { unreachable!() };
            call.args[1] = dst;
            call.args[2] = src;
            call.args[3] = Value::Const(Constant::int(w, u128::from(p.end - p.begin)));
            call.name = None;
            st.insert(f, s.inst, call);
            if let Some(o) = alloca_of(f, &other)
                && !work.contains(&o)
            {
                work.push(o);
            }
        }
        Kind::Lifetime => {
            call.args[s.operand] = Value::Inst(part);
            st.insert(f, s.inst, call);
        }
        // a new memset of the partition's bytes (LLVM's `visitMemSetInst` of a type no value is
        // stored as)
        Kind::MemSet(_) => {
            let Op::Call(c) = &mut call.op else { unreachable!() };
            let attr = |a: Option<u64>| crate::ir::ParamAttrs(a.map(crate::ir::Attr::Align).into_iter().collect());
            c.attrs.args = vec![attr(part_align)];
            let Type::Int(w) = f.value_type(&call.args[3]) else { unreachable!() };
            call.args[1] = Value::Inst(part);
            call.args[3] = Value::Const(Constant::int(w, u128::from(p.end - p.begin)));
            call.name = None;
            st.insert(f, s.inst, call);
        }
    }
}

/// `v` as a `ty` of the same size (LLVM's `convertValue`): itself, or a cast before `at`.
fn convert(f: &mut Function, st: &mut State, at: InstId, v: Value, ty: &Type) -> Value {
    let from = f.value_type(&v);
    if from == *ty {
        return v;
    }
    let is_ptr = |t: &Type| matches!(t.scalar(), Type::Ptr(_));
    let is_int = |t: &Type| matches!(t.scalar(), Type::Int(_));
    let ptr_bits = st.ptr_bits;
    // the integer (vector) of a pointer (vector): LLVM's `getIntPtrType`
    let int_of_ptr = |t: &Type| match t {
        Type::Vector { len, scalable, .. } => Type::Vector { len: *len, scalable: *scalable, elem: Box::new(Type::Int(ptr_bits)) },
        _ => Type::Int(ptr_bits),
    };
    let one = |f: &mut Function, st: &mut State, op: CastOp, v: Value, ty: &Type| -> Value {
        if f.value_type(&v) == *ty {
            return v;
        }
        if let Value::Const(c) = &v
            && let Some(c) = super::fold::cast(op, c, ty)
        {
            return Value::Const(c);
        }
        Value::Inst(st.insert(f, at, Inst { op: Op::Cast(op, Default::default()), ty: ty.clone(), args: vec![v], name: None }))
    };
    if is_int(&from) && is_ptr(ty) {
        let v = one(f, st, CastOp::BitCast, v, &int_of_ptr(ty));
        return one(f, st, CastOp::IntToPtr, v, ty);
    }
    if is_ptr(&from) && is_int(ty) {
        let v = one(f, st, CastOp::PtrToInt, v, &int_of_ptr(&from));
        return one(f, st, CastOp::BitCast, v, ty);
    }
    let space = |t: &Type| match t.scalar() {
        Type::Ptr(a) => Some(*a),
        _ => None,
    };
    if (is_ptr(&from) || is_ptr(ty)) && space(&from) != space(ty) {
        let v = one(f, st, CastOp::PtrToInt, v, &int_of_ptr(&from));
        return one(f, st, CastOp::IntToPtr, v, ty);
    }
    one(f, st, CastOp::BitCast, v, ty)
}

/// A binary operation before `at`, folded if of constants.
fn binary(f: &mut Function, st: &mut State, at: InstId, op: BinOp, ty: &Type, [a, b]: [Value; 2], name: &str) -> Value {
    if let (Some(x), Some(y)) = (a.as_const(), b.as_const())
        && let Some(c) = super::fold::bin(op, x, y)
    {
        return Value::Const(c);
    }
    let name = st.name(f, name);
    Value::Inst(st.insert(f, at, Inst { op: Op::Bin(op, Default::default()), ty: ty.clone(), args: vec![a, b], name: Some(name) }))
}

/// A cast before `at`, folded if of a constant.
fn cast(f: &mut Function, st: &mut State, at: InstId, op: CastOp, v: Value, ty: &Type, name: &str) -> Value {
    if let Value::Const(c) = &v
        && let Some(c) = super::fold::cast(op, c, ty)
    {
        return Value::Const(c);
    }
    let name = st.name(f, name);
    Value::Inst(st.insert(f, at, Inst { op: Op::Cast(op, Default::default()), ty: ty.clone(), args: vec![v], name: Some(name) }))
}

/// LLVM's `extractInteger`: the `ty` at byte `off` (from the low end) of `v`, before `at`.
fn extract_integer(f: &mut Function, st: &mut State, at: InstId, v: Value, ty: &Type, off: u64, name: &str) -> Value {
    let wide = f.value_type(&v);
    let Type::Int(w) = wide else { unreachable!() };
    let mut v = v;
    if off > 0 {
        v = binary(f, st, at, BinOp::LShr, &wide, [v, Value::Const(Constant::int(w, u128::from(off * 8)))], &format!("{name}.shift"));
    }
    if *ty != wide {
        v = cast(f, st, at, CastOp::Trunc, v, ty, &format!("{name}.trunc"));
    }
    v
}

/// The byte of the integer a partition of type `part` is where a `ty` `off` bytes into it
/// starts, counted from the low end (LLVM's big-endian `ShAmt`).
fn int_offset(layout: &Layout, part: &Type, ty: &Type, off: u64) -> u64 {
    if layout.big_endian() { bits(layout, part) / 8 - bits(layout, ty) / 8 - off } else { off }
}

/// The byte, counted from the low end, of the integer a split load or store `s` is where its
/// part in `p` is (LLVM's big-endian `ShAmt`).
fn split_offset(layout: &Layout, s: &Slice, p: &Part) -> u64 {
    let (begin, end) = (s.begin.max(p.begin), s.end.min(p.end));
    if layout.big_endian() { (s.end - s.begin) - (end - begin) - (begin - s.begin) } else { begin - s.begin }
}

/// LLVM's `insertInteger`: `v` put at byte `off` of the integer `old`, before `at`.
fn put_integer(f: &mut Function, st: &mut State, at: InstId, old: Value, v: Value, off: u64, name: &str) -> Value {
    let wide = f.value_type(&old);
    let (Type::Int(w), Type::Int(n)) = (wide.clone(), f.value_type(&v)) else { unreachable!() };
    let mut v = v;
    if n != w {
        v = cast(f, st, at, CastOp::ZExt, v, &wide, &format!("{name}.ext"));
    }
    let sh = off * 8;
    if sh > 0 {
        v = binary(f, st, at, BinOp::Shl, &wide, [v, Value::Const(Constant::int(w, u128::from(sh)))], &format!("{name}.shift"));
    }
    if sh > 0 || n < w {
        let low = if n >= 128 { u128::MAX } else { (1u128 << n) - 1 };
        let mask = crate::ir::truncate(!(low << sh), w);
        let old = binary(f, st, at, BinOp::And, &wide, [old, Value::Const(Constant::int(w, mask))], &format!("{name}.mask"));
        v = binary(f, st, at, BinOp::Or, &wide, [old, v], &format!("{name}.insert"));
    }
    v
}

/// LLVM's `insertInteger` as a split load does it: `v` put at byte `off` of what the load `l`
/// is, right after it; what used `l` uses the result, and the result uses `l` (the bytes not
/// yet put).
fn insert_integer(f: &mut Function, st: &mut State, l: InstId, v: Value, off: u64, name: &str) {
    let Some(b) = st.block[l.0 as usize] else { return };
    let insts = &f.block(b).insts;
    let at = insts[insts.iter().position(|&x| x == l).unwrap() + 1];
    let before: Vec<(InstId, usize)> = st.users(l).collect();
    let wide = f.inst(l).ty.clone();
    let (Type::Int(w), Type::Int(n)) = (wide.clone(), f.value_type(&v)) else { unreachable!() };
    let mut v = v;
    if n != w {
        v = cast(f, st, at, CastOp::ZExt, v, &wide, &format!("{name}.ext"));
    }
    let sh = off * 8;
    if sh > 0 {
        v = binary(f, st, at, BinOp::Shl, &wide, [v, Value::Const(Constant::int(w, u128::from(sh)))], &format!("{name}.shift"));
    }
    if sh > 0 || n < w {
        let low = if n >= 128 { u128::MAX } else { (1u128 << n) - 1 };
        let mask = crate::ir::truncate(!(low << sh), w);
        let old = binary(f, st, at, BinOp::And, &wide, [Value::Inst(l), Value::Const(Constant::int(w, mask))], &format!("{name}.mask"));
        v = binary(f, st, at, BinOp::Or, &wide, [old, v], &format!("{name}.insert"));
    }
    for (u, k) in before {
        f.inst_mut(u).args[k] = v.clone();
        if let Value::Inst(d) = &v {
            st.users[d.0 as usize].push((u, k));
        }
    }
    st.users[l.0 as usize].retain(|(u, _)| !st.dead[u.0 as usize] && f.inst(*u).args.contains(&Value::Inst(l)));
}

/// Whether a `from` converts to a `to` (LLVM's `canConvertValue`, for scalars).
fn convertible(layout: &Layout, from: &Type, to: &Type) -> bool {
    if from == to {
        return true;
    }
    if matches!((from, to), (Type::Int(_), Type::Int(_))) {
        return false;
    }
    if size_bits(layout, from).is_none() || size_bits(layout, from) != size_bits(layout, to) {
        return false;
    }
    // single values (no aggregates); pointers to and from integers, of one address space or
    // another (all integral here)
    let single = |t: &Type| matches!(t, Type::Int(_) | Type::Float(_) | Type::Ptr(_) | Type::Vector { scalable: false, .. });
    if !single(from) || !single(to) {
        return false;
    }
    let (a, b) = (from.scalar(), to.scalar());
    match (a, b) {
        (Type::Ptr(_), Type::Ptr(_)) | (Type::Int(_), Type::Ptr(_)) | (Type::Ptr(_), Type::Int(_)) => true,
        (Type::Ptr(_), _) | (_, Type::Ptr(_)) => false,
        _ => true,
    }
}

/// The bits of a type as LLVM's `getTypeSizeInBits` counts them: a vector's its elements'.
fn size_bits(layout: &Layout, t: &Type) -> Option<u64> {
    match t {
        Type::Vector { len, scalable: false, elem } => size_bits(layout, elem).map(|b| b * u64::from(*len)),
        Type::Vector { .. } => None,
        Type::Int(w) => Some(u64::from(*w)),
        _ => layout.bits(t).ok().map(u64::from),
    }
}

/// LLVM's `findCommonType` over the slices that start a partition: the type all its loads and
/// stores over all of it have, if one, and the widest integer of them.
fn common_type(slices: &[Slice], p: &Part) -> (Option<Type>, Option<Type>) {
    if p.si == p.sj {
        return (None, None);
    }
    let first = slices[p.si].begin;
    let (mut ty, mut common, mut int): (Option<Type>, bool, Option<u32>) = (None, true, None);
    for s in &slices[p.si..p.sj] {
        if !matches!(s.kind, Kind::Load | Kind::Store) || s.begin != first || s.end != p.end {
            continue;
        }
        if let Type::Int(w) = s.ty
            && w % 8 == 0
            && u64::from(w / 8) <= p.end - first
            && int.is_none_or(|i| i < w)
        {
            int = Some(w);
        }
        if ty.as_ref().is_some_and(|t| *t != s.ty) {
            common = false;
        } else {
            ty = Some(s.ty.clone());
        }
    }
    (if common { ty } else { None }, int.map(Type::Int))
}

/// LLVM's `isIntegerWideningViable`: whether the partition `p` of type `ty` is rewritten as an
/// integer (its integer loads then named `load`).
fn int_widening(layout: &Layout, slices: &[Slice], p: &Part, ty: &Type) -> bool {
    let Ok(bits) = layout.bits(ty).map(u64::from) else { return false };
    let Ok(size) = layout.store_size(ty) else { return false };
    if !scalar(ty) || bits > (1 << 23) || bits != size * 8 || !convertible(layout, ty, &Type::Int(bits as u32)) {
        return false;
    }
    let mut whole = p.si == p.sj && layout.legal_int(bits);
    for k in p.slices() {
        let s = &slices[k];
        if matches!(s.kind, Kind::Lifetime) {
            continue;
        }
        if s.end - p.begin > size {
            return false;
        }
        match s.kind {
            Kind::Load | Kind::Store => {
                if s.begin < p.begin || layout.store_size(&s.ty).is_ok_and(|x| x > size) {
                    return false;
                }
                let covers = s.begin == p.begin && s.end - p.begin == size;
                whole |= covers && !matches!(s.ty, Type::Vector { .. });
                match &s.ty {
                    Type::Int(w) => {
                        if u64::from(*w) % 8 != 0 {
                            return false;
                        }
                    }
                    t => {
                        let ok = if matches!(s.kind, Kind::Load) { convertible(layout, ty, t) } else { convertible(layout, t, ty) };
                        if !covers || !ok {
                            return false;
                        }
                    }
                }
            }
            _ => {
                if !s.splittable {
                    return false;
                }
            }
        }
    }
    whole
}

/// The element of a vector partition of type `ty` a load or store is all of, if it is one.
fn vector_element(layout: &Layout, ty: &Type, s: &Slice, p: &Part) -> Option<u64> {
    let Type::Vector { scalable: false, elem, .. } = ty else { return None };
    if !matches!(s.kind, Kind::Load | Kind::Store) || s.ty != **elem || s.volatile {
        return None;
    }
    let es = layout.size(elem).ok()?;
    if es == 0 || u64::from(layout.bits(elem).ok()?) != es * 8 {
        return None;
    }
    let off = s.begin.checked_sub(p.begin)?;
    (off.is_multiple_of(es) && s.end - s.begin == es && s.end <= p.end).then_some(off / es)
}

/// LLVM's `isVectorPromotionViable`: the vector type partition `p` is promoted as, if one: of
/// the types of the loads and stores of all of it, and vectors of as many bits of the types of
/// the others.
fn vector_promotion(layout: &Layout, slices: &[Slice], p: &Part) -> Option<Type> {
    let mut c = Candidates { have_common_elem: true, have_common_ptr: true, ..Default::default() };
    let (mut tys, mut deferred): (Vec<Type>, Vec<Type>) = (Vec::new(), Vec::new());
    for k in p.slices() {
        let s = &slices[k];
        if !matches!(s.kind, Kind::Load | Kind::Store) {
            continue;
        }
        let whole = s.begin == p.begin && s.end == p.end;
        let scalar_ty = match &s.ty {
            Type::Vector { elem, .. } => &**elem,
            t => t,
        };
        if matches!(scalar_ty, Type::Ptr(_)) && !whole {
            if !deferred.contains(&s.ty) {
                deferred.push(s.ty.clone());
            }
            continue;
        }
        if !tys.contains(&s.ty) {
            tys.push(s.ty.clone());
        }
        if whole {
            c.check(layout, &s.ty);
        }
    }
    let copy = c.tys.clone();
    if let Some(t) = c.choose(layout, slices, p, &copy, &tys) {
        return Some(t);
    }
    c.tys.clear();
    c.choose(layout, slices, p, &copy, &deferred)
}

/// The candidate vector types of [`vector_promotion`].
#[derive(Default)]
struct Candidates {
    tys: Vec<Type>,
    common_elem: Option<Type>,
    have_common_elem: bool,
    have_ptr: bool,
    common_ptr: Option<Type>,
    have_common_ptr: bool,
}

impl Candidates {
    /// LLVM's `CheckCandidateType`.
    fn check(&mut self, layout: &Layout, t: &Type) {
        let Type::Vector { scalable: false, elem, .. } = t else { return };
        if let Some(v) = self.tys.first()
            && layout.bits(t).ok() != layout.bits(v).ok()
        {
            self.tys.clear();
            return;
        }
        self.tys.push(t.clone());
        match &self.common_elem {
            None => self.common_elem = Some((**elem).clone()),
            Some(c) if c != &**elem => self.have_common_elem = false,
            Some(_) => {}
        }
        if matches!(**elem, Type::Ptr(_)) {
            self.have_ptr = true;
            match &self.common_ptr {
                None => self.common_ptr = Some(t.clone()),
                Some(c) if c != t => self.have_common_ptr = false,
                Some(_) => {}
            }
        }
    }

    /// LLVM's `createAndCheckVectorTypesForPromotion` with `checkVectorTypesForPromotion`.
    fn choose(&mut self, layout: &Layout, slices: &[Slice], p: &Part, copy: &[Type], others: &[Type]) -> Option<Type> {
        for t in others {
            let Ok(ts) = layout.bits(t) else { continue };
            if !scalar(t) || ts == 0 {
                continue;
            }
            for v in copy {
                let Type::Vector { elem, .. } = v else { continue };
                let (Ok(vs), Ok(es)) = (layout.bits(v), layout.bits(elem)) else { continue };
                if ts != vs && ts != es && vs % ts == 0 {
                    self.check(layout, &Type::Vector { len: vs / ts, scalable: false, elem: Box::new(t.clone()) });
                }
            }
        }
        if self.tys.is_empty() || (self.have_ptr && !self.have_common_ptr) {
            return None;
        }
        let mut cands = if !self.have_common_elem && self.have_ptr {
            vec![self.common_ptr.clone()?]
        } else if !self.have_common_elem {
            // integer vectors, by their lengths
            let len = |t: &Type| if let Type::Vector { len, .. } = t { *len } else { 0 };
            let mut v: Vec<Type> = self
                .tys
                .iter()
                .map(|t| match t {
                    Type::Vector { len, elem, .. } if !elem.is_int() => Type::Vector { len: *len, scalable: false, elem: Box::new(Type::Int(layout.bits(elem).unwrap_or(0))) },
                    t => t.clone(),
                })
                .collect();
            v.sort_by_key(len);
            v.dedup_by_key(|t| len(t));
            v
        } else {
            vec![self.tys[0].clone()]
        };
        cands.retain(|t| matches!(t, Type::Vector { len, .. } if *len <= u32::from(u16::MAX)));
        cands.into_iter().find(|t| {
            let Type::Vector { len, elem, .. } = t else { return false };
            let Ok(es) = layout.bits(elem) else { return false };
            es % 8 == 0 && p.slices().all(|k| vector_slice(layout, &slices[k], p, *len, elem, u64::from(es / 8)))
        })
    }
}

/// LLVM's `isVectorPromotionViableForSlice`: whether slice `s` of `p` may be of a vector of
/// `len` elements `elem` of `es` bytes.
fn vector_slice(layout: &Layout, s: &Slice, p: &Part, len: u32, elem: &Type, es: u64) -> bool {
    let begin = s.begin.max(p.begin) - p.begin;
    let end = s.end.min(p.end) - p.begin;
    if !begin.is_multiple_of(es) || begin / es >= u64::from(len) || !end.is_multiple_of(es) || end / es > u64::from(len) || end <= begin {
        return false;
    }
    let n = (end - begin) / es;
    let slice_ty = if n == 1 { elem.clone() } else { Type::Vector { len: n as u32, scalable: false, elem: Box::new(elem.clone()) } };
    match s.kind {
        Kind::MemSet(_) | Kind::MemCpy(_) => s.splittable,
        Kind::Lifetime => true,
        Kind::Load | Kind::Store => {
            if s.volatile || matches!(s.ty, Type::Struct { .. } | Type::Named(_)) {
                return false;
            }
            let ty = if s.begin < p.begin || s.end > p.end { Type::Int((n * es * 8) as u32) } else { s.ty.clone() };
            if s.kind == Kind::Load { convertible(layout, &slice_ty, &ty) } else { convertible(layout, &ty, &slice_ty) }
        }
    }
}

/// A vector of a fixed length.
fn fixed_vector(t: &Type) -> bool {
    matches!(t, Type::Vector { scalable: false, .. })
}

/// A type a partition with loads and stores may be promoted as (no aggregates or vectors).
fn scalar(t: &Type) -> bool {
    matches!(t, Type::Int(_) | Type::Float(_) | Type::Ptr(_))
}

/// `byte` repeated over a `ty`, as SROA makes a `memset` a store (LLVM's `getIntegerSplat` and
/// the cast to `ty`); `None` where that would not fold to a plain constant.
fn splat(ty: &Type, byte: u8) -> Option<Constant> {
    let rep = |bits: u32| (0..bits / 8).fold(0u128, |acc, _| (acc << 8) | u128::from(byte));
    match ty {
        Type::Int(w) if w % 8 == 0 && *w <= 128 => Some(Constant::int(*w, rep(*w))),
        Type::Float(k @ (FloatKind::Half | FloatKind::BFloat | FloatKind::Float | FloatKind::Double)) => Some(Constant::float(*k, rep(k.bits()))),
        Type::Ptr(a) if byte == 0 => Some(Constant::null(*a)),
        _ => None,
    }
}

/// The bits of a scalar type.
fn bits(layout: &Layout, t: &Type) -> u64 {
    match t {
        Type::Int(w) => u64::from(*w),
        Type::Float(k) => u64::from(k.bits()),
        Type::Ptr(_) => layout.ptr_bytes * 8,
        _ => 0,
    }
}

/// LLVM's `stripAggregateTypeWrapping`: a struct's first field or an array's element, while
/// it is all of it.
fn strip_wrapping(layout: &Layout, ty: Type) -> Option<Type> {
    let mut ty = ty;
    loop {
        let size = layout.size(&ty).ok()?;
        let inner = match layout.shape(&ty).ok()? {
            Shape::Struct(fs, _) => fs.first().cloned(),
            Shape::Array(_, e) => Some(e),
            _ => None,
        };
        match inner {
            Some(t) if layout.size(&t).ok()? >= size => ty = t,
            _ => return Some(ty),
        }
    }
}

/// LLVM's `getTypePartition`: the type of `ty` at `off` of `size` bytes, if it has one there.
fn type_part(layout: &Layout, ty: &Type, off: u64, size: u64) -> Option<Type> {
    let total = layout.size(ty).ok()?;
    if off == 0 && total == size {
        return strip_wrapping(layout, ty.clone());
    }
    if off > total || total - off < size {
        return None;
    }
    match layout.shape(ty).ok()? {
        Shape::Array(n, e) | Shape::Vector(n, e) => {
            let es = layout.size(&e).ok()?;
            if es == 0 {
                return None;
            }
            let skipped = off / es;
            if skipped >= n {
                return None;
            }
            let off = off - skipped * es;
            if off > 0 || size < es {
                if off + size > es {
                    return None;
                }
                return type_part(layout, &e, off, size);
            }
            if size == es {
                return strip_wrapping(layout, e);
            }
            if !size.is_multiple_of(es) {
                return None;
            }
            Some(Type::Array(size / es, Box::new(e)))
        }
        Shape::Struct(fs, packed) => {
            let offs = layout.offsets(&fs, packed).ok()?;
            if off >= total || off + size > total {
                return None;
            }
            let k = offs.iter().rposition(|&o| o <= off)?;
            let inner = off - offs[k];
            let es = layout.size(&fs[k]).ok()?;
            if inner >= es {
                // padding
                return None;
            }
            if inner > 0 || size < es {
                if inner + size > es {
                    return None;
                }
                return type_part(layout, &fs[k], inner, size);
            }
            if size == es {
                return strip_wrapping(layout, fs[k].clone());
            }
            let end = off + size;
            let mut ek = fs.len();
            if end < total {
                ek = offs.iter().rposition(|&o| o <= end)?;
                if ek == k || offs[ek] != end {
                    return None;
                }
            }
            // a sub-struct of the fields
            let sub = Type::Struct { packed, fields: fs[k..ek].to_vec() };
            (layout.size(&sub).ok()? == size).then_some(sub)
        }
        _ => None,
    }
}

/// LLVM's `partition_iterator` over `slices` (sorted).
fn partitions(slices: &[Slice]) -> Vec<Part> {
    let n = slices.len();
    let mut out = Vec::new();
    let (mut si, mut sj, mut end) = (0usize, 0usize, 0u64);
    let mut tails: Vec<usize> = Vec::new();
    let mut max_split = 0u64;
    while si < n || !tails.is_empty() {
        if !tails.is_empty() {
            if end >= max_split {
                tails.clear();
                max_split = 0;
            } else {
                tails.retain(|&t| slices[t].end > end);
            }
        }
        if si == n && tails.is_empty() {
            break;
        }
        if si != sj {
            for (s, x) in slices.iter().enumerate().take(sj).skip(si) {
                if x.splittable && x.end > end {
                    tails.push(s);
                    max_split = max_split.max(x.end);
                }
            }
            si = sj;
            if si == n {
                // with no tails left this is the end
                if !tails.is_empty() {
                    out.push(Part { begin: end, end: max_split, si, sj, tails: tails.clone() });
                    end = max_split;
                }
                continue;
            }
            if !tails.is_empty() && slices[si].begin != end && !slices[si].splittable {
                out.push(Part { begin: end, end: slices[si].begin, si, sj, tails: tails.clone() });
                end = slices[si].begin;
                continue;
            }
        }
        let begin = if tails.is_empty() { slices[si].begin } else { end };
        end = slices[si].end;
        sj += 1;
        if !slices[si].splittable {
            while sj < n && slices[sj].begin < end {
                if !slices[sj].splittable {
                    end = end.max(slices[sj].end);
                }
                sj += 1;
            }
        } else {
            while sj < n && slices[sj].begin < end && slices[sj].splittable {
                end = end.max(slices[sj].end);
                sj += 1;
            }
            if sj < n && slices[sj].begin < end {
                end = slices[sj].begin;
            }
        }
        out.push(Part { begin, end, si, sj, tails: tails.clone() });
    }
    out
}

/// The slices of `a` (LLVM's `AllocaSlices`), its partitions and their types, if every use is
/// one this SROA handles and every partition one it promotes.
fn plan(f: &Function, layout: &Layout, st: &State, promotable: &[InstId], a: InstId) -> Plan {
    let inst = f.inst(a);
    let Op::Alloca { elem, .. } = &inst.op else { return Plan::Leave };
    if st.users(a).next().is_none() {
        return Plan::Dead;
    }
    if let Some(n) = inst.args.first()
        && n.as_const().and_then(super::fold::int).map(|x| x.1) != Some(1)
    {
        return Plan::Leave;
    }
    if matches!(elem, Type::Vector { scalable: true, .. }) {
        return Plan::Leave;
    }
    let Ok(size) = layout.size(elem) else { return Plan::Leave };
    if size == 0 {
        return Plan::Leave;
    }
    let mut slices: Vec<Slice> = Vec::new();
    let mut geps: Vec<InstId> = Vec::new();
    // the uses, visited as LLVM's `PtrUseVisitor` does: depth first, in program order
    let mut work: Vec<(InstId, usize, u64)> = st.users(a).rev().map(|(u, k)| (u, k, 0)).collect();
    let int = |v: &Value| v.as_const().and_then(super::fold::int).map(|x| x.1);
    while let Some((u, k, off)) = work.pop() {
        {
            let ui = f.inst(u);
            let (kind, ty, len) = match (&ui.op, k) {
                (Op::Load { atomic: None, .. }, 0) => (Kind::Load, ui.ty.clone(), None),
                (Op::Store { atomic: None, .. }, 1) => (Kind::Store, f.value_type(&ui.args[0]), None),
                (Op::Gep { elem: ge, .. }, 0) => {
                    let idx: Option<Vec<i64>> = ui.args[1..].iter().map(|x| x.as_const().and_then(super::fold::int).map(|(w, v)| crate::ir::sign_extend(v, w) as i64)).collect();
                    let Some(Ok((d, _))) = idx.map(|idx| layout.offset(ge, &idx)) else { return Plan::Leave };
                    let Ok(o) = u64::try_from(off as i64 + d) else { return Plan::Leave };
                    if o >= size || matches!(ui.ty, Type::Vector { .. }) {
                        return Plan::Leave;
                    }
                    geps.push(u);
                    work.extend(st.users(u).rev().map(|(x, j)| (x, j, o)));
                    continue;
                }
                // a pointer bitcast: the same pointer (LLVM's `visitBitCastInst`)
                (Op::Cast(CastOp::BitCast, _), 0) if matches!(ui.ty, Type::Ptr(_)) => {
                    geps.push(u);
                    work.extend(st.users(u).rev().map(|(x, j)| (x, j, off)));
                    continue;
                }
                (Op::Call(_), 1 | 2) => {
                    let Value::Const(Constant { kind: ConstKind::Global(callee), .. }) = &ui.args[0] else { return Plan::Leave };
                    if callee.starts_with("llvm.memcpy.") && ui.args.len() == 5 && int(&ui.args[4]) == Some(0) {
                        let Some(len) = int(&ui.args[3]) else { return Plan::Leave };
                        let other = &ui.args[3 - k];
                        // the other side: not this alloca, not one already promoted, a
                        // global or not a constant
                        let o = alloca_of(f, other);
                        if len == 0 || o == Some(a) || o.is_some_and(|o| promotable.contains(&o)) || matches!(other.as_const(), Some(c) if !matches!(c.kind, ConstKind::Global(_))) {
                            return Plan::Leave;
                        }
                        (Kind::MemCpy(k == 1), Type::Void, Some(u64::try_from(len).unwrap_or(u64::MAX).min(size - off)))
                    } else if k != 1 {
                        return Plan::Leave;
                    } else if callee.starts_with("llvm.lifetime.start") || callee.starts_with("llvm.lifetime.end") {
                        (Kind::Lifetime, Type::Void, Some(size - off))
                    } else if callee.starts_with("llvm.memset.") && ui.args.len() == 5 && int(&ui.args[4]) == Some(0) {
                        let (Some(byte), Some(len)) = (int(&ui.args[2]), int(&ui.args[3])) else { return Plan::Leave };
                        if len == 0 {
                            return Plan::Leave;
                        }
                        (Kind::MemSet(byte as u8), Type::Void, Some(u64::try_from(len).unwrap_or(u64::MAX).min(size - off)))
                    } else {
                        return Plan::Leave;
                    }
                }
                _ => return Plan::Leave,
            };
            let n = match len {
                Some(n) => n,
                None => {
                    if !scalar(&ty) && !fixed_vector(&ty) {
                        return Plan::Leave;
                    }
                    let Ok(n) = layout.store_size(&ty) else { return Plan::Leave };
                    if off + n > size {
                        return Plan::Leave;
                    }
                    n
                }
            };
            let volatile = matches!(f.inst(u).op, Op::Load { volatile: true, .. } | Op::Store { volatile: true, .. });
            // loads and stores of whole integers may be split (LLVM's `handleLoadOrStore`)
            let splittable = match kind {
                Kind::Load | Kind::Store => !volatile && matches!(ty, Type::Int(w) if w % 8 == 0),
                _ => true,
            };
            slices.push(Slice { inst: u, operand: k, begin: off, end: off + n, splittable, kind, ty, volatile });
        }
    }
    if slices.is_empty() {
        return Plan::Leave;
    }
    // LLVM's `splitAlloca`: a load or store stays splittable only if its ends are where no
    // other slice is
    if size <= 1024 {
        let mut ok = vec![true; size as usize + 1];
        for s in &slices {
            for o in s.begin + 1..s.end.min(size) {
                ok[o as usize] = false;
            }
        }
        for s in &mut slices {
            if s.splittable && matches!(s.kind, Kind::Load | Kind::Store) && !(ok[s.begin as usize] && (s.end > size || ok[s.end as usize])) {
                s.splittable = false;
            }
        }
    } else {
        for s in &mut slices {
            if s.splittable && matches!(s.kind, Kind::Load | Kind::Store) && !(s.begin == 0 && s.end >= size) {
                s.splittable = false;
            }
        }
    }
    slices.sort_by_key(|s| (s.begin, s.splittable, core::cmp::Reverse(s.end)));
    let mut parts = Vec::new();
    for p in partitions(&slices) {
        let len = p.end - p.begin;
        let (mut bytes, mut copies, mut accesses) = (Vec::new(), false, false);
        for s in p.slices() {
            let s = &slices[s];
            match s.kind {
                Kind::Load | Kind::Store => accesses = true,
                Kind::MemSet(_) | Kind::MemCpy(_) if s.begin > p.begin || s.end < p.end => return Plan::Leave,
                Kind::MemSet(b) => bytes.push(b),
                Kind::MemCpy(_) => copies = true,
                Kind::Lifetime => {}
            }
        }
        // LLVM's `selectPartitionType`
        let vector = vector_promotion(layout, &slices, &p);
        let (common, widest) = common_type(&slices, &p);
        let mut ty = if let Some(v @ Type::Vector { len: 2.., elem, .. }) = &vector
            && matches!(**elem, Type::Float(_))
        {
            Some(v.clone())
        } else {
            common.filter(|t| layout.size(t).is_ok_and(|n| n >= len)).map(|t| vector.clone().unwrap_or(t))
        };
        if ty.is_none()
            && let Some(t) = type_part(layout, elem, p.begin, len)
        {
            // an integer array a native integer spans: that integer
            let t = match t {
                Type::Array(_, e) if e.is_int() && layout.legal_int(len * 8) => Type::Int((len * 8) as u32),
                t => t,
            };
            ty = Some(match &vector {
                Some(v) if !int_widening(layout, &slices, &p, &t) => v.clone(),
                _ => t,
            });
        }
        if ty.is_none() {
            ty = widest.filter(|t| layout.size(t).is_ok_and(|n| n >= len));
        }
        if ty.is_none() && layout.legal_int(len * 8) {
            ty = Some(Type::Int((len * 8) as u32));
        }
        let mut ty = ty.unwrap_or_else(|| Type::Array(len, Box::new(Type::Int(8))));
        // only stored to, of an aggregate type (padding): LLVM's stores go as they are into a
        // new alloca of that type, which the next round splits as what they store
        if !scalar(&ty) && accesses && bytes.is_empty() && !copies {
            let mut whole: Option<Type> = None;
            let only_stores = p.slices().all(|k| {
                let s = &slices[k];
                match s.kind {
                    Kind::Store if s.begin == p.begin && s.end == p.end => {
                        let same = whole.as_ref().is_none_or(|t| *t == s.ty);
                        whole = Some(s.ty.clone());
                        same
                    }
                    Kind::Store => s.splittable && s.begin <= p.begin && s.end >= p.end,
                    Kind::Lifetime => true,
                    _ => false,
                }
            });
            if only_stores {
                ty = whole.unwrap_or(Type::Int((len * 8) as u32));
            }
        }
        // a partition only memcpys (and lifetime markers) cover, of an aggregate: a new alloca
        // of its own, not promoted, the memcpys of it (LLVM's `EmitMemCpy`)
        let mut promote = true;
        // a vector: loads and stores all of it, of its type (no element accesses, no vector
        // promotion of other types)
        let whole_vector = fixed_vector(&ty)
            && bytes.is_empty()
            && p.slices().all(|k| {
                let s = &slices[k];
                !matches!(s.kind, Kind::Load | Kind::Store) || (s.begin == p.begin && s.end == p.end && convertible(layout, &s.ty, &ty)) || vector_element(layout, &ty, s, &p).is_some()
            });
        if (accesses || !bytes.is_empty() || copies) && !scalar(&ty) && !(accesses && whole_vector) {
            // not promoted: a new alloca the loads and stores in it are of, the stores split
            // over it storing their part (LLVM's `AllocaSliceRewriter` with neither an integer
            // nor a vector type)
            let in_part = |s: &Slice| match s.kind {
                Kind::Load => s.begin >= p.begin && s.end <= p.end,
                Kind::Store => (s.begin >= p.begin && s.end <= p.end) || (s.splittable && s.ty.is_int()),
                _ => true,
            };
            if accesses && !p.slices().all(|k| in_part(&slices[k])) {
                return Plan::Leave;
            }
            promote = false;
        }
        // a volatile load or store: not promoted, its loads and stores (all of it, of its type)
        // made again of the new alloca
        if p.slices().any(|k| slices[k].volatile) {
            let whole = |s: &Slice| s.begin == p.begin && s.end == p.end && s.ty == ty;
            if !bytes.is_empty() || p.slices().any(|k| matches!(slices[k].kind, Kind::Load | Kind::Store) && !whole(&slices[k])) {
                return Plan::Leave;
            }
            promote = false;
        }
        // only memsets and memcpys: a native scalar, which promotion takes away
        if promote && !accesses && (!bytes.is_empty() || copies) && !layout.legal_int(bits(layout, &ty)) {
            return Plan::Leave;
        }
        let mut widen = None;
        for s in p.slices() {
            let s = &slices[s];
            if !matches!(s.kind, Kind::Load | Kind::Store) || !promote {
                continue;
            }
            let ok = if s.begin >= p.begin && s.end <= p.end {
                (s.begin == p.begin && s.end == p.end && convertible(layout, &s.ty, &ty))
                    || vector_element(layout, &ty, s, &p).is_some()
                    // an integer in an integer-widened partition
                    || (s.ty.is_int() && *widen.get_or_insert_with(|| int_widening(layout, &slices, &p, &ty)))
            } else {
                s.splittable && s.begin <= p.begin && s.end >= p.end && convertible(layout, &Type::Int((len * 8) as u32), &ty)
            };
            if !ok {
                return Plan::Leave;
            }
        }
        if promote && bytes.iter().any(|&b| splat(&ty, b).is_none()) {
            return Plan::Leave;
        }
        parts.push((p, ty, promote));
    }
    // all of it, as it is: nothing to do (LLVM rewrites its loads and stores in place, here only
    // volatile ones)
    if let [(p, ty, false)] = parts.as_slice()
        && p.begin == 0
        && ty == elem
        && !slices.iter().any(|s| s.volatile)
    {
        return Plan::Leave;
    }
    Plan::Split(slices, parts, geps)
}

#[cfg(test)]
mod tests {
    use super::super::check;

    #[test]
    fn split() {
        check("sroa", include_str!("../../tests/opt/sroa/split.ll"), include_str!("../../tests/opt/sroa/split.expected.ll"));
    }

    #[test]
    fn memcpy() {
        check("sroa", include_str!("../../tests/opt/sroa/memcpy.ll"), include_str!("../../tests/opt/sroa/memcpy.expected.ll"));
    }

    #[test]
    fn aggregates() {
        check("sroa", include_str!("../../tests/opt/sroa/fca.ll"), include_str!("../../tests/opt/sroa/fca.expected.ll"));
    }

    #[test]
    fn split_integers() {
        check("sroa", include_str!("../../tests/opt/sroa/widen.ll"), include_str!("../../tests/opt/sroa/widen.expected.ll"));
    }

    #[test]
    fn memset() {
        check("sroa", include_str!("../../tests/opt/sroa/memset.ll"), include_str!("../../tests/opt/sroa/memset.expected.ll"));
    }

    #[test]
    fn names() {
        check("sroa", include_str!("../../tests/opt/sroa/names.ll"), include_str!("../../tests/opt/sroa/names.expected.ll"));
    }

    #[test]
    fn unpromoted() {
        check("sroa", include_str!("../../tests/opt/sroa/unpromoted.ll"), include_str!("../../tests/opt/sroa/unpromoted.expected.ll"));
    }

    #[test]
    fn conversions() {
        check("sroa", include_str!("../../tests/opt/sroa/convert.ll"), include_str!("../../tests/opt/sroa/convert.expected.ll"));
    }

    #[test]
    fn memset_unpromoted() {
        check("sroa", include_str!("../../tests/opt/sroa/unionmemset.ll"), include_str!("../../tests/opt/sroa/unionmemset.expected.ll"));
    }

    #[test]
    fn split_stores_unpromoted() {
        check("sroa", include_str!("../../tests/opt/sroa/splitstore.ll"), include_str!("../../tests/opt/sroa/splitstore.expected.ll"));
        check("sroa", include_str!("../../tests/opt/sroa/splitstorebe.ll"), include_str!("../../tests/opt/sroa/splitstorebe.expected.ll"));
    }

    #[test]
    fn integer_widening() {
        check("sroa", include_str!("../../tests/opt/sroa/intwiden.ll"), include_str!("../../tests/opt/sroa/intwiden.expected.ll"));
        check("sroa", include_str!("../../tests/opt/sroa/intwidenbe.ll"), include_str!("../../tests/opt/sroa/intwidenbe.expected.ll"));
    }

    #[test]
    fn vector_promotion() {
        check("sroa", include_str!("../../tests/opt/sroa/vecpromote.ll"), include_str!("../../tests/opt/sroa/vecpromote.expected.ll"));
    }

    #[test]
    fn volatile() {
        check("sroa", include_str!("../../tests/opt/sroa/volatile.ll"), include_str!("../../tests/opt/sroa/volatile.expected.ll"));
    }

    #[test]
    fn bitcasts() {
        check("sroa", include_str!("../../tests/opt/sroa/bitcast.ll"), include_str!("../../tests/opt/sroa/bitcast.expected.ll"));
    }

    #[test]
    fn vectors() {
        check("sroa", include_str!("../../tests/opt/sroa/vector.ll"), include_str!("../../tests/opt/sroa/vector.expected.ll"));
    }

    #[test]
    fn preferred_alignment() {
        check("sroa", include_str!("../../tests/opt/sroa/prefalign.ll"), include_str!("../../tests/opt/sroa/prefalign.expected.ll"));
    }
}
