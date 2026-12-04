use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::codegen::lir::{Callee as Target, InstId, Op, Val};
use crate::ir::{Error, FloatKind, Type};

use super::Func;

#[derive(Clone, Debug)]
#[cfg_attr(not(any(feature = "target.x86_64", feature = "target.aarch64")), allow(dead_code, reason = "the slot backends' allocation reads only the bounds"))]
pub struct Interval {
    pub value: Val,
    pub lo: u32,
    pub hi: u32,
    /// Where the value is defined (a block parameter: its block's start).
    pub def: u32,
    /// Where it is live, `lo..=hi` with the holes taken out: one range per block it is live in,
    /// adjacent ones joined, in order.
    pub ranges: smallvec::SmallVec<[(u32, u32); 2]>,
    pub float: bool,
    pub across_call: bool,
}

impl Interval {
    const PSEUDO: [&str; 3] = [Template::HOLE, Template::SLOT, Template::JUMP];

    /// A call: a direct or indirect one but a stencil's pseudo-calls (holes, slots, jumps).
    pub fn clobbers(f: &Func<'_>, i: InstId) -> bool {
        match f.op(i) {
            Op::Call { callee: Target::Direct(c), .. } => !Self::PSEUDO.iter().any(|p| c.starts_with(p)),
            Op::Call { .. } => true,
            _ => false,
        }
    }

    /// Live intervals of the function's values over its instructions in block order. `folded`
    /// maps an instruction the instruction selector folded into another (a load into an add) to
    /// that one, where its operands are read.
    #[cfg(any(feature = "target.x86_64", feature = "target.aarch64"))]
    pub fn of(f: &Func<'_>, folded: &BTreeMap<InstId, InstId>) -> Result<Vec<Interval>, Error> {
        Self::of_with(f, folded, &|i| Self::clobbers(f, i))
    }

    /// `of`, with the instructions a call's clobbers count at (`across_call`) the ones `calls`
    /// says: a libcall the target makes for an instruction as well as a call.
    pub fn of_with(f: &Func<'_>, folded: &BTreeMap<InstId, InstId>, calls_at: &dyn Fn(InstId) -> bool) -> Result<Vec<Interval>, Error> {
        let blocks = &f.layout;
        let mut op_pos: BTreeMap<InstId, u32> = BTreeMap::new();
        let mut index: BTreeMap<Val, u32> = BTreeMap::new();
        let mut values: Vec<Val> = Vec::new();
        let mut def: Vec<u32> = Vec::new();
        let mut used: Vec<u32> = Vec::new();
        let block_at: BTreeMap<_, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let (mut start, mut end) = (alloc::vec![0u32; blocks.len()], alloc::vec![0u32; blocks.len()]);
        let mut calls = Vec::new();
        let mut uses: Vec<Vec<u32>> = alloc::vec![Vec::new(); blocks.len()];
        let mut defs: Vec<Vec<u32>> = alloc::vec![Vec::new(); blocks.len()];
        let mut succs: Vec<Vec<usize>> = alloc::vec![Vec::new(); blocks.len()];
        let mut pos = 0u32;
        let define = |v: Val, at: u32, index: &mut BTreeMap<Val, u32>, values: &mut Vec<Val>, def: &mut Vec<u32>, used: &mut Vec<u32>| -> u32 {
            let k = u32::try_from(values.len()).unwrap_or(u32::MAX);
            index.insert(v, k);
            values.push(v);
            def.push(at);
            used.push(at);
            k
        };
        for (bi, &b) in blocks.iter().enumerate() {
            start[bi] = pos;
            for &a in &f.blk(b).params {
                let k = define(a, pos, &mut index, &mut values, &mut def, &mut used);
                defs[bi].push(k);
            }
            for &op in f.insts_of(b) {
                pos += 1;
                op_pos.insert(op, pos);
                for &r in &f.inst(op).results {
                    let k = define(r, pos, &mut index, &mut values, &mut def, &mut used);
                    defs[bi].push(k);
                }
                if calls_at(op) {
                    calls.push(pos);
                }
            }
            succs[bi] = f.successors(b).iter().filter_map(|s| block_at.get(s).copied()).collect();
            end[bi] = pos;
            pos += 1;
        }
        let mut seen = alloc::vec![u32::MAX; values.len()];
        // the last read of each value in each block it is read in
        let mut last: BTreeMap<(u32, usize), u32> = BTreeMap::new();
        for (bi, &b) in blocks.iter().enumerate() {
            let mut at = start[bi];
            for &k in &defs[bi] {
                seen[k as usize] = u32::try_from(bi).unwrap_or(u32::MAX);
            }
            for &op in f.insts_of(b) {
                at += 1;
                let read = folded.get(&op).and_then(|r| op_pos.get(r)).copied().unwrap_or(at);
                for &v in &f.inst(op).args {
                    let k = *index.get(&v).ok_or_else(|| Error("a value defined outside the function".into()))?;
                    used[k as usize] = used[k as usize].max(read);
                    let l = last.entry((k, bi)).or_insert(read);
                    *l = (*l).max(read);
                    let local = seen[k as usize] == u32::try_from(bi).unwrap_or(u32::MAX) && def[k as usize] < at;
                    if !local {
                        uses[bi].push(k);
                    }
                }
            }
        }
        let n = values.len();
        let words = n.div_ceil(64);
        let bits = |list: &[u32]| {
            let mut w = alloc::vec![0u64; words];
            for &k in list {
                w[k as usize / 64] |= 1 << (k % 64);
            }
            w
        };
        let gen_: Vec<Vec<u64>> = uses.iter().map(|u| bits(u)).collect();
        let kill: Vec<Vec<u64>> = defs.iter().map(|d| bits(d)).collect();
        let mut live_in = alloc::vec![alloc::vec![0u64; words]; blocks.len()];
        let mut live_out = alloc::vec![alloc::vec![0u64; words]; blocks.len()];
        loop {
            let mut changed = false;
            for i in (0..blocks.len()).rev() {
                let mut out = alloc::vec![0u64; words];
                for &s in &succs[i] {
                    for (o, x) in out.iter_mut().zip(&live_in[s]) {
                        *o |= *x;
                    }
                }
                let inn: Vec<u64> = gen_[i].iter().zip(&out).zip(&kill[i]).map(|((g, o), k)| g | (o & !k)).collect();
                if out != live_out[i] || inn != live_in[i] {
                    changed = true;
                    live_out[i] = out;
                    live_in[i] = inn;
                }
            }
            if !changed {
                break;
            }
        }
        let (mut lo, mut hi): (Vec<u32>, Vec<u32>) = (def.clone(), def.iter().zip(&used).map(|(d, u)| (*d).max(*u)).collect());
        for i in 0..blocks.len() {
            for (wi, (&li, &lo_)) in live_in[i].iter().zip(&live_out[i]).enumerate() {
                let mut w = li;
                while w != 0 {
                    let k = wi * 64 + w.trailing_zeros() as usize;
                    w &= w - 1;
                    lo[k] = lo[k].min(start[i]);
                    hi[k] = hi[k].max(start[i]);
                }
                let mut w = lo_;
                while w != 0 {
                    let k = wi * 64 + w.trailing_zeros() as usize;
                    w &= w - 1;
                    hi[k] = hi[k].max(end[i]);
                }
            }
        }
        // the block each value is defined in
        let mut home = alloc::vec![usize::MAX; n];
        for (i, d) in defs.iter().enumerate() {
            for &k in d {
                home[k as usize] = i;
            }
        }
        let has = |w: &[u64], k: usize| w[k / 64] >> (k % 64) & 1 != 0;
        let mut out = Vec::with_capacity(n);
        for (k, &value) in values.iter().enumerate() {
            let float = matches!(f.ty(value), Type::Float(FloatKind::Double));
            let mut ranges: smallvec::SmallVec<[(u32, u32); 2]> = smallvec::SmallVec::new();
            for i in 0..blocks.len() {
                let (inn, out_) = (has(&live_in[i], k), has(&live_out[i], k));
                if !inn && !out_ && home[k] != i {
                    continue;
                }
                let a = if inn { start[i] } else { def[k] };
                let b = if out_ { end[i] } else { last.get(&(k as u32, i)).copied().unwrap_or(a).max(a) };
                match ranges.last_mut() {
                    Some(r) if r.1 + 1 >= a => r.1 = r.1.max(b),
                    _ => ranges.push((a, b)),
                }
            }
            if ranges.is_empty() {
                ranges.push((def[k], def[k]));
            }
            // a call strictly inside a range: one the value is live across
            let across_call = ranges.iter().any(|&(a, b)| {
                let first = calls.partition_point(|&c| c <= a);
                calls.get(first).is_some_and(|&c| c < b)
            });
            out.push(Interval { value, lo: lo[k], hi: hi[k], def: def[k], ranges, float, across_call });
        }
        out.sort_by_key(|iv| (iv.lo, iv.hi));
        Ok(out)
    }
}

pub struct Template;

impl Template {
    /// Below the frame pointer a stencil's caller has pushed its five callee-saved registers; spills
    /// start under them.
    pub const SAVED_END: i32 = -8 * 5;
    pub const SPILL_TOP: i32 = Self::SAVED_END;
    pub const SPILL_WORDS: i32 = 16;
    pub const ATTR: &str = "stencil";
    pub const HOLE: &str = "hole.";
    pub const SLOT: &str = "slot.";
    pub const JUMP: &str = "jump.";

    /// The function a direct call names.
    pub fn callee<'f>(f: &Func<'f>, i: InstId) -> Option<&'f str> {
        match f.op(i) {
            Op::Call { callee: Target::Direct(c), .. } => Some(c),
            _ => None,
        }
    }

    /// A stencil's frame slots: the values that are a slot's address (`@slot.N`'s result, the
    /// frame pointer plus one, a slot as a pointer), each with the slot's name.
    pub fn slots(f: &Func<'_>) -> Option<BTreeMap<Val, String>> {
        if !f.stencil {
            return None;
        }
        let frame = f.blk(f.entry()).params.get(1).copied();
        let mut slots: BTreeMap<Val, String> = BTreeMap::new();
        for &b in &f.layout {
            for &op in f.insts_of(b) {
                let args = f.args(op);
                let virt = match Self::callee(f, op) {
                    Some(c) if c.starts_with(Self::SLOT) => Some(String::from(c)),
                    _ => match (f.op(op), args.first(), args.get(1)) {
                        (Op::Bin(crate::ir::BinOp::Add, _) | Op::Gep(None), Some(&a), Some(o)) if Some(a) == frame => slots.get(o).cloned(),
                        (Op::Bin(crate::ir::BinOp::Add, _), Some(o), Some(&a)) if Some(a) == frame => slots.get(o).cloned(),
                        (Op::Cast(crate::ir::CastOp::IntToPtr | crate::ir::CastOp::PtrToInt), Some(a), _) => slots.get(a).cloned(),
                        _ => None,
                    },
                };
                if let (Some(name), Some(r)) = (virt, f.result(op)) {
                    slots.insert(r, name);
                }
            }
        }
        Some(slots)
    }
}

/// What a template's call names: a frame slot, a constant or address filled in when copied,
/// a jump to the next stencil, or a runtime function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callee<'s> {
    Slot(&'s str),
    Hole(&'s str),
    Jump(&'s str),
    Runtime(&'s str),
}

impl<'s> From<&'s str> for Callee<'s> {
    fn from(name: &'s str) -> Self {
        if name.starts_with(Template::SLOT) {
            Callee::Slot(name)
        } else if name.starts_with(Template::HOLE) {
            Callee::Hole(name)
        } else if name.starts_with(Template::JUMP) {
            Callee::Jump(name)
        } else {
            Callee::Runtime(name)
        }
    }
}

/// A constant's bits.
pub struct Constant;

impl Constant {
    /// The bits of the constant `i` defines as a `t` (an integer masked to its width, a float's
    /// IEEE bits), if it is one.
    pub fn bits(f: &Func<'_>, i: InstId, t: super::Mvt) -> Option<u64> {
        let bits = match f.op(i) {
            Op::Int(b) | Op::Float(b) => *b as u64,
            Op::Zero => 0,
            _ => return None,
        };
        Some(match t.bits() {
            64 => bits,
            w => bits & ((1u64 << w) - 1),
        })
    }
}

/// The function's `alloca`s of a constant size: each one's result, bytes and alignment, for the
/// frame to hold (one of a size that varies takes the stack as it runs).
pub struct Allocas;

impl Allocas {
    pub fn of(f: &Func<'_>) -> Vec<(Val, u64, u64)> {
        let mut out = Vec::new();
        for &b in &f.layout {
            for &op in f.insts_of(b) {
                let Op::Alloca { align } = *f.op(op) else { continue };
                let Some(bytes) = f.args(op).first().and_then(|&n| f.def_of(n)).and_then(|d| Constant::bits(f, d, super::Mvt::I64)) else { continue };
                if let Some(r) = f.result(op) {
                    out.push((r, bytes, align.max(1)));
                }
            }
        }
        out
    }
}
