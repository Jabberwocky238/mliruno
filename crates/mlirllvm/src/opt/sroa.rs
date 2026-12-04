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
use crate::ir::{BlockId, ConstExpr, ConstKind, Constant, FloatKind, Function, GepFlags, Inst, InstId, Op, Type, Value};

pub struct Sroa;

impl FunctionPass for Sroa {
    fn name(&self) -> &str {
        "sroa"
    }

    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool {
        run(f, &cx.layout)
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
    Split(Vec<Slice>, Vec<(Part, Type)>, Vec<InstId>),
}

/// The users of each instruction (in program order, a new one last) and its block, kept as
/// SROA adds and removes instructions.
struct State {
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
    }

    fn name(&mut self, f: &mut Function, base: &str) -> String {
        f.unique_name(base, &mut self.names)
    }
}

/// The alloca a pointer is into (through constant geps), if one.
fn alloca_of(f: &Function, v: &Value) -> Option<InstId> {
    let mut v = v.clone();
    while let Value::Inst(i) = v {
        match &f.inst(i).op {
            Op::Alloca { .. } => return Some(i),
            Op::Gep { .. } if f.inst(i).args[1..].iter().all(|a| a.as_const().is_some()) => v = f.inst(i).args[0].clone(),
            _ => return None,
        }
    }
    None
}

/// The name of a value, as LLVM's `getName` (empty for a numbered one or a constant).
fn name_of(f: &Function, v: &Value) -> String {
    match v {
        Value::Inst(i) => f.inst(*i).name.clone().unwrap_or_default(),
        Value::Arg(k) => f.params.get(*k as usize).and_then(|p| p.name.clone()).unwrap_or_default(),
        Value::Const(_) => String::new(),
    }
}

/// LLVM's `commonAlignment`.
fn common_align(a: u64, off: u64) -> u64 {
    if off == 0 { a } else { a.min(1 << off.trailing_zeros()) }
}

pub fn run(f: &mut Function, layout: &Layout) -> bool {
    let Some(entry) = f.entry() else { return false };
    let insts = &f.block(entry).insts;
    let mut work: Vec<InstId> = insts[..insts.len().saturating_sub(1)].iter().copied().filter(|&i| matches!(f.inst(i).op, Op::Alloca { .. })).collect();
    let n = f.insts.len();
    let mut st = State { users: vec![Vec::new(); n], block: vec![None; n], dead: vec![false; n], names: f.names() };
    for (b, i) in f.walk() {
        st.block[i.0 as usize] = Some(b);
        for (k, a) in f.inst(i).args.iter().enumerate() {
            if let Value::Inst(d) = a {
                st.users[d.0 as usize].push((i, k));
            }
        }
    }
    let mut promotable: Vec<InstId> = Vec::new();
    let mut changed = false;
    while let Some(a) = work.pop() {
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
        let Op::Alloca { elem, align, addrspace } = f.inst(a).op.clone() else { unreachable!() };
        let base = f.inst(a).name.clone().unwrap_or_default();
        let mut reused = false;
        for (p, ty) in &parts {
            let part = if *ty == elem && p.begin == 0 {
                reused = true;
                a
            } else {
                let name = st.name(f, &format!("{base}.sroa.{}", p.si));
                let align = align.map(|x| common_align(x, p.begin));
                st.insert(f, a, Inst { op: Op::Alloca { elem: ty.clone(), align, addrspace }, ty: Type::Ptr(addrspace), args: Vec::new(), name: Some(name) })
            };
            let part_name = f.inst(part).name.clone().unwrap_or_default();
            let part_align = match f.inst(part).op {
                Op::Alloca { align, .. } => align,
                _ => None,
            };
            for s in p.slices() {
                let s = &slices[s];
                match s.kind {
                    Kind::Load | Kind::Store => f.inst_mut(s.inst).args[s.operand] = Value::Inst(part),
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
                        let adj = if off == 0 {
                            other.clone()
                        } else if let Value::Const(c) = &other {
                            Value::Const(Constant { ty: c.ty.clone(), kind: ConstKind::Expr(Box::new(ConstExpr::Gep { flags: GepFlags { inbounds: true, ..Default::default() }, elem: Type::Int(8), base: c.clone(), indices: vec![Constant::int(64, u128::from(off))] })) })
                        } else {
                            let name = st.name(f, &format!("{prefix}{}.sroa_idx", name_of(f, &other)));
                            let g = Inst { op: Op::Gep { elem: Type::Int(8), flags: GepFlags { inbounds: true, ..Default::default() } }, ty: f.value_type(&other), args: vec![other.clone(), Value::Const(Constant::int(64, u128::from(off)))], name: Some(name) };
                            Value::Inst(st.insert(f, s.inst, g))
                        };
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
            promotable.push(part);
        }
        for s in &slices {
            if matches!(s.kind, Kind::MemSet(_) | Kind::MemCpy(_) | Kind::Lifetime) {
                st.remove(f, s.inst);
            }
        }
        for g in geps {
            st.remove(f, g);
        }
        if !reused {
            st.remove(f, a);
        }
    }
    if !promotable.is_empty() {
        promote_these(f, promotable);
    }
    changed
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

/// LLVM's `getTypePartition`: the type of `ty` at `off` of `size` bytes, an array of integers
/// as a native integer; `Ok(None)` where it has none (padding, parts of several elements),
/// `Err` where it is an aggregate.
fn type_part(layout: &Layout, ty: &Type, off: u64, size: u64) -> Result<Option<Type>, ()> {
    let (mut ty, mut off) = (ty.clone(), off);
    let native = |size: u64| if layout.legal_int(size * 8) { Ok(Some(Type::Int((size * 8) as u32))) } else { Err(()) };
    loop {
        let total = layout.size(&ty).map_err(|_| ())?;
        if off == 0 && total == size {
            // `stripAggregateTypeWrapping`
            loop {
                match layout.shape(&ty).map_err(|_| ())? {
                    Shape::Struct(fs, _) if fs.len() == 1 && layout.size(&fs[0]).map_err(|_| ())? == size => ty = fs[0].clone(),
                    Shape::Array(1, e) => ty = e,
                    _ => break,
                }
            }
            return match layout.shape(&ty).map_err(|_| ())? {
                Shape::Array(_, Type::Int(_)) => native(size),
                Shape::Int(_) | Shape::Float(_) | Shape::Ptr => Ok(Some(ty)),
                _ => Err(()),
            };
        }
        if off + size > total {
            return Ok(None);
        }
        match layout.shape(&ty).map_err(|_| ())? {
            Shape::Struct(fs, packed) => {
                let offs = layout.offsets(&fs, packed).map_err(|_| ())?;
                let Some(k) = offs.iter().rposition(|&o| o <= off) else { return Ok(None) };
                let fsize = layout.size(&fs[k]).map_err(|_| ())?;
                let inner = off - offs[k];
                if inner >= fsize {
                    // padding
                    return Ok(None);
                }
                if inner + size > fsize {
                    // several fields: a struct of them if it starts and ends where fields do
                    if inner != 0 {
                        return Ok(None);
                    }
                    let end = off + size;
                    if end < total {
                        let Some(ek) = offs.iter().rposition(|&o| o <= end) else { return Ok(None) };
                        if ek == k || offs[ek] != end {
                            return Ok(None);
                        }
                    }
                    return Err(());
                }
                off = inner;
                ty = fs[k].clone();
            }
            Shape::Array(_, e) => {
                let es = layout.size(&e).map_err(|_| ())?;
                if es == 0 {
                    return Err(());
                }
                let k = off % es;
                if k == 0 && size >= es {
                    if !size.is_multiple_of(es) {
                        return Ok(None);
                    }
                    if size == es {
                        off = 0;
                        ty = e;
                        continue;
                    }
                    return if matches!(e, Type::Int(_)) { native(size) } else { Err(()) };
                }
                if k + size > es {
                    return Ok(None);
                }
                off = k;
                ty = e;
            }
            _ => return Ok(None),
        }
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
    if matches!(elem, Type::Vector { .. }) {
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
                (Op::Load { volatile: false, atomic: None, .. }, 0) => (Kind::Load, ui.ty.clone(), None),
                (Op::Store { volatile: false, atomic: None, .. }, 1) => (Kind::Store, f.value_type(&ui.args[0]), None),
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
                    if !scalar(&ty) {
                        return Plan::Leave;
                    }
                    let Ok(n) = layout.store_size(&ty) else { return Plan::Leave };
                    if off + n > size {
                        return Plan::Leave;
                    }
                    n
                }
            };
            // loads and stores of whole integers may be split (LLVM's `handleLoadOrStore`)
            let splittable = match kind {
                Kind::Load | Kind::Store => matches!(ty, Type::Int(w) if w % 8 == 0),
                _ => true,
            };
            slices.push(Slice { inst: u, operand: k, begin: off, end: off + n, splittable, kind, ty });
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
        let mut ty: Option<Type> = None;
        let mut bytes: Vec<u8> = Vec::new();
        let mut copies = false;
        for s in p.slices() {
            let s = &slices[s];
            match s.kind {
                Kind::Load | Kind::Store => {
                    if s.begin != p.begin || s.end != p.end || ty.as_ref().is_some_and(|t| *t != s.ty) {
                        return Plan::Leave;
                    }
                    ty = Some(s.ty.clone());
                }
                Kind::MemSet(_) | Kind::MemCpy(_) if s.begin > p.begin || s.end < p.end => return Plan::Leave,
                Kind::MemSet(b) => bytes.push(b),
                Kind::MemCpy(_) => copies = true,
                Kind::Lifetime => {}
            }
        }
        let ty = match ty {
            Some(t) => t,
            // only memsets and lifetime markers: a native scalar, which the store a memset
            // becomes and promotion take away
            None if !bytes.is_empty() || copies => match type_part(layout, elem, p.begin, p.end - p.begin) {
                Ok(Some(t)) if layout.legal_int(bits(layout, &t)) => t,
                Ok(None) if layout.legal_int((p.end - p.begin) * 8) => Type::Int(((p.end - p.begin) * 8) as u32),
                _ => return Plan::Leave,
            },
            None if p.begin == 0 && p.end == size => elem.clone(),
            None => Type::Array(p.end - p.begin, Box::new(Type::Int(8))),
        };
        if bytes.iter().any(|&b| splat(&ty, b).is_none()) {
            return Plan::Leave;
        }
        parts.push((p, ty));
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
    fn memset() {
        check("sroa", include_str!("../../tests/opt/sroa/memset.ll"), include_str!("../../tests/opt/sroa/memset.expected.ll"));
    }
}
