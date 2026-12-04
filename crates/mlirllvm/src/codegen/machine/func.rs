//! A legalized function as instruction selection reads it: where each value is defined and read,
//! and where each instruction is (its block and its place there).

use alloc::vec;
use alloc::vec::Vec;
use core::ops::Deref;

use smallvec::SmallVec;

use crate::codegen::lir::{BlockId, Function, Inst, InstId, Op, Val};

pub struct Func<'f> {
    f: &'f Function,
    def: Vec<Option<InstId>>,
    users: Vec<SmallVec<[(InstId, u32); 2]>>,
    at: Vec<Option<(BlockId, u32)>>,
}

impl<'f> Deref for Func<'f> {
    type Target = Function;

    fn deref(&self) -> &Function {
        self.f
    }
}

impl<'f> Func<'f> {
    pub fn new(f: &'f Function) -> Self {
        let mut def = vec![None; f.values.len()];
        let mut users: Vec<SmallVec<[(InstId, u32); 2]>> = vec![SmallVec::new(); f.values.len()];
        let mut at = vec![None; f.insts.len()];
        for &b in &f.layout {
            for (k, &i) in f.blk(b).insts.iter().enumerate() {
                at[i.0 as usize] = Some((b, k as u32));
                let inst = f.inst(i);
                for &r in &inst.results {
                    def[r.0 as usize] = Some(i);
                }
                for (n, &a) in inst.args.iter().enumerate() {
                    users[a.0 as usize].push((i, n as u32));
                }
            }
        }
        Func { f, def, users, at }
    }

    pub fn function(&self) -> &'f Function {
        self.f
    }

    /// The instruction whose result `v` is (a block parameter has none).
    pub fn def_of(&self, v: Val) -> Option<InstId> {
        self.def[v.0 as usize]
    }

    /// Each read of `v`: the instruction and which of its operands.
    pub fn users(&self, v: Val) -> &[(InstId, u32)] {
        &self.users[v.0 as usize]
    }

    /// The one read of `v`, if it is read once.
    pub fn single_use(&self, v: Val) -> Option<(InstId, u32)> {
        match self.users(v) {
            [u] => Some(*u),
            _ => None,
        }
    }

    /// The block of `i` and its place there.
    pub fn at(&self, i: InstId) -> Option<(BlockId, usize)> {
        self.at[i.0 as usize].map(|(b, k)| (b, k as usize))
    }

    pub fn op(&self, i: InstId) -> &'f Op {
        &self.f.inst(i).op
    }

    pub fn args(&self, i: InstId) -> &'f [Val] {
        &self.f.inst(i).args
    }

    /// The first result of `i`.
    pub fn result(&self, i: InstId) -> Option<Val> {
        self.f.inst(i).results.first().copied()
    }

    /// The instruction that defines `v` and what it is.
    pub fn def_inst(&self, v: Val) -> Option<(InstId, &'f Inst)> {
        self.def_of(v).map(|i| (i, self.f.inst(i)))
    }

    /// The instructions of `b` in order.
    pub fn insts_of(&self, b: BlockId) -> &'f [InstId] {
        &self.f.blk(b).insts
    }
}
