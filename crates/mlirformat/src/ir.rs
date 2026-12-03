//! What an op's ids point at: the blocks of each region, the arguments and ops of each block, and
//! the names its values and blocks are written with
//!
//! The parser builds an [`Ir`] as it reads (a segment for each run it reads apart) and the printer
//! reads one through [`Source`], which an IR elsewhere (mlirpass's body) gives as well.

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::ops::Range;

use crate::{BlockArg, BlockId, Error, Head, Id, IdVec, Name, NameTable, Operation, RegionId, Str, ValueId};

/// The index bit of an id that stands for a name not yet looked up (a use read before the names
/// of its scopes are all known)
const REF: u32 = 1 << 31;

/// Where a name read but not yet looked up is kept: its segment, its place there
#[derive(Debug, Clone, Copy)]
pub(crate) struct RefAt(u32, u32);

impl Id for RefAt {
    fn seg(self) -> u32 {
        self.0
    }

    fn index(self) -> u32 {
        self.1
    }
}

/// A block: its arguments and its ops
#[derive(Debug, Clone, Default)]
pub struct BlockNode<'a> {
    pub args: Vec<BlockArg<'a>>,
    pub ops: Vec<Operation<'a>>,
}

/// The blocks and regions ops point at by id, and the names of their values and blocks
#[derive(Debug, Clone)]
pub struct Ir<'a> {
    regions: IdVec<RegionId, Vec<BlockId>>,
    blocks: IdVec<BlockId, BlockNode<'a>>,
    /// How many values each segment has made
    values: Vec<u32>,
    pub names: NameTable<'a, ValueId, BlockId>,
    /// What the names in it got wrong, in the order MLIR finds it: a value or block used but not
    /// defined, a name defined twice, result names that do not match the result types
    pub problems: Vec<Error>,
    value_refs: IdVec<RefAt, (Str<'a>, Option<u32>)>,
    block_refs: IdVec<RefAt, Str<'a>>,
    /// The regions whose entry arguments may shadow outer names
    shadowing: Vec<RegionId>,
}

impl Default for Ir<'_> {
    fn default() -> Self {
        Self {
            regions: IdVec::new(Vec::new()),
            blocks: IdVec::new(BlockNode { args: Vec::new(), ops: Vec::new() }),
            values: Vec::new(),
            names: NameTable::default(),
            problems: Vec::new(),
            value_refs: IdVec::new((Str::Borrowed(""), None)),
            block_refs: IdVec::new(Str::Borrowed("")),
            shadowing: Vec::new(),
        }
    }
}

impl<'a> Ir<'a> {
    /// A new value of segment `seg`
    pub fn value(&mut self, seg: u32) -> ValueId {
        let s = seg as usize;
        if self.values.len() <= s {
            self.values.resize(s + 1, 0);
        }
        self.values[s] += 1;
        ValueId::at(seg, self.values[s] - 1)
    }

    /// A new region of segment `seg`, without blocks
    pub fn region(&mut self, seg: u32) -> RegionId {
        RegionId::at(seg, self.regions.push(seg, Vec::new()))
    }

    /// Adds block `b` at the end of region `r` (a block of `r`'s segment)
    pub fn block(&mut self, r: RegionId, b: BlockNode<'a>) -> BlockId {
        let id = BlockId::at(r.seg(), self.blocks.push(r.seg(), b));
        self.regions.get_mut(r).push(id);
        id
    }

    /// Puts region `r` with `blocks` at the id it already has (an IR built elsewhere, its ids kept)
    pub fn put_region(&mut self, r: RegionId, blocks: Vec<BlockId>) {
        self.regions.set(r, blocks);
    }

    /// Puts block `b` at the id it already has (an IR built elsewhere, its ids kept)
    pub fn put_block(&mut self, b: BlockId, node: BlockNode<'a>) {
        self.blocks.set(b, node);
    }

    /// Makes segment `seg` count at least `n` values, so that [`value`](Self::value) gives none of
    /// the ids below `n` again
    pub fn reserve_values(&mut self, seg: u32, n: u32) {
        let s = seg as usize;
        if self.values.len() <= s {
            self.values.resize(s + 1, 0);
        }
        self.values[s] = self.values[s].max(n);
    }

    /// The blocks of `r`, in order
    #[inline]
    pub fn blocks(&self, r: RegionId) -> &[BlockId] {
        self.regions.get(r)
    }

    #[inline]
    pub fn node(&self, b: BlockId) -> &BlockNode<'a> {
        self.blocks.get(b)
    }

    #[inline]
    pub fn node_mut(&mut self, b: BlockId) -> &mut BlockNode<'a> {
        self.blocks.get_mut(b)
    }

    /// Takes over what `apart` made in segment `seg`: its regions, blocks, values and names
    pub fn take_seg(&mut self, seg: u32, apart: &mut Self) {
        self.regions.put_row(seg, apart.regions.take_row(seg));
        self.blocks.put_row(seg, apart.blocks.take_row(seg));
        let s = seg as usize;
        if self.values.len() <= s {
            self.values.resize(s + 1, 0);
        }
        self.values[s] = apart.values.get(s).copied().unwrap_or(0);
        self.names.take_seg(seg, &mut apart.names);
        self.shadowing.extend(apart.shadowing.iter().filter(|r| r.seg() == seg));
        apart.shadowing.retain(|r| r.seg() != seg);
    }

    /// Takes over every segment `apart` made
    pub fn absorb(&mut self, apart: &mut Self) {
        self.regions.absorb(&mut apart.regions);
        self.blocks.absorb(&mut apart.blocks);
        if self.values.len() < apart.values.len() {
            self.values.resize(apart.values.len(), 0);
        }
        for (mine, theirs) in self.values.iter_mut().zip(&apart.values) {
            *mine = (*mine).max(*theirs);
        }
        self.names.absorb(&mut apart.names);
        self.problems.append(&mut apart.problems);
        self.value_refs.absorb(&mut apart.value_refs);
        self.block_refs.absorb(&mut apart.block_refs);
        self.shadowing.append(&mut apart.shadowing);
    }

    /// Lets the entry arguments of `r` shadow the names around it
    pub(crate) fn shadow(&mut self, r: RegionId) {
        self.shadowing.push(r);
    }

    /// Whether the entry arguments of `r` may shadow the names around it
    pub(crate) fn shadows(&self, r: RegionId) -> bool {
        self.shadowing.contains(&r)
    }

    /// A use of the value `%name#index`, read in segment `seg`, to look up once the names are known
    pub(crate) fn value_ref(&mut self, seg: u32, name: Str<'a>, index: Option<u32>) -> ValueId {
        ValueId::at(seg, REF | self.value_refs.push(seg, (name, index)))
    }

    /// A use of the block `^name`, read in segment `seg`, to look up once the labels are known
    pub(crate) fn block_ref(&mut self, seg: u32, name: Str<'a>) -> BlockId {
        BlockId::at(seg, REF | self.block_refs.push(seg, name))
    }

    /// A block in no region: one a successor names that no region has
    pub fn lost_block(&mut self, seg: u32) -> BlockId {
        BlockId::at(seg, self.blocks.push(seg, BlockNode::default()))
    }

    /// Looks up the names `ops` and the regions in them use (the ops at the top of a module, read
    /// in segment `seg`), as MLIR scopes them: a region's names are all defined before a use in
    /// it is looked up, from the region out. A name no scope has is a problem and a value (or
    /// block) of its own, written as it was read.
    pub(crate) fn resolve(&mut self, ops: &mut [Operation<'a>]) {
        let mut free = BTreeMap::new();
        let cuts = self.define(ops);
        if let Err(e) = self.names.seal() {
            self.problems.push(e);
        }
        for (op, cut) in ops.iter_mut().zip(cuts) {
            self.resolve_op(op, cut, &mut free);
        }
    }

    /// Defines the names of `ops`' results; for each op, how many values its scope had before
    fn define(&mut self, ops: &[Operation<'a>]) -> Vec<u32> {
        let mut cuts = Vec::with_capacity(ops.len());
        for op in ops {
            cuts.push(self.names.mark());
            let Some(&first) = op.results.first() else { continue };
            let starts = self.names.packs_of(first).to_vec();
            for (k, s) in starts.iter().enumerate() {
                let end = starts.get(k + 1).map_or(op.results.len(), |e| *e as usize);
                if let Some((name, _)) = self.names.read_name(op.results[*s as usize]) {
                    self.names.define(name, &op.results[*s as usize..end]);
                }
            }
        }
        cuts
    }

    fn resolve_op(&mut self, op: &mut Operation<'a>, cut: u32, free: &mut BTreeMap<(Str<'a>, Option<u32>), ValueId>) {
        for v in &mut op.operands {
            *v = self.resolved(*v, free);
        }
        for b in &mut op.successors {
            *b = self.resolved_block(*b);
        }
        for r in op.regions.clone() {
            self.resolve_region(r, cut, free);
        }
    }

    fn resolve_region(&mut self, r: RegionId, cut: u32, free: &mut BTreeMap<(Str<'a>, Option<u32>), ValueId>) {
        self.names.push(cut);
        let blocks = self.blocks(r).to_vec();
        let shadows = match blocks.first() {
            Some(b) if self.shadowing.contains(&r) => self.node(*b).args.len() as u32,
            _ => 0,
        };
        let mut cuts = Vec::with_capacity(blocks.len());
        for b in &blocks {
            if let Some(label) = self.names.read_label(*b) {
                self.names.label(label, *b);
            }
            for k in 0..self.node(*b).args.len() {
                let v = self.node(*b).args[k].value;
                if let Some((name, _)) = self.names.read_name(v) {
                    self.names.define(name, &[v]);
                }
            }
            let ops = core::mem::take(&mut self.node_mut(*b).ops);
            cuts.push(self.define(&ops));
            self.node_mut(*b).ops = ops;
        }
        if let Err(e) = self.names.seal_shadowing(shadows) {
            self.problems.push(e);
        }
        for (b, cs) in blocks.into_iter().zip(cuts) {
            let mut ops = core::mem::take(&mut self.node_mut(b).ops);
            for (op, c) in ops.iter_mut().zip(cs) {
                self.resolve_op(op, c, free);
            }
            self.node_mut(b).ops = ops;
        }
        self.names.pop();
    }

    fn resolved(&mut self, v: ValueId, free: &mut BTreeMap<(Str<'a>, Option<u32>), ValueId>) -> ValueId {
        if v.index() & REF == 0 {
            return v;
        }
        let (name, index) = self.value_refs.get(RefAt(v.seg(), v.index() & !REF)).clone();
        match self.names.value(&name, index) {
            Ok(found) => found,
            Err(e) => {
                self.problems.push(e);
                if let Some(v) = free.get(&(name.clone(), index)) {
                    return *v;
                }
                let new = self.value(v.seg());
                let head = self.names.head(v.seg(), name.clone());
                self.names.name(new, Some(Name { head, index }));
                free.insert((name, index), new);
                new
            }
        }
    }

    fn resolved_block(&mut self, b: BlockId) -> BlockId {
        if b.index() & REF == 0 {
            return b;
        }
        let name = self.block_refs.get(RefAt(b.seg(), b.index() & !REF)).clone();
        match self.names.block(&name) {
            Ok(found) => found,
            Err(e) => {
                self.problems.push(e);
                let lost = self.lost_block(b.seg());
                let head: Head = self.names.head(b.seg(), name);
                self.names.label_as(lost, head);
                lost
            }
        }
    }

    /// The ops of `r` and of the regions in them, outermost first, each with its block
    pub fn walk(&self, r: RegionId, f: &mut dyn FnMut(BlockId, &Operation<'a>)) {
        for b in self.blocks(r) {
            for op in &self.node(*b).ops {
                f(*b, op);
                for inner in &op.regions {
                    self.walk(*inner, f);
                }
            }
        }
    }
}

/// An IR the printer reads: the blocks of a region, the arguments and ops of a block, the names
pub trait Source {
    fn names(&self) -> &NameTable<'_, ValueId, BlockId>;

    fn blocks(&self, r: RegionId) -> Cow<'_, [BlockId]>;

    fn args(&self, b: BlockId) -> Cow<'_, [BlockArg<'_>]>;

    /// How many ops `b` has
    fn len(&self, b: BlockId) -> usize;

    /// The ops of `b` at `range`
    fn ops<'s>(&'s self, b: BlockId, range: Range<usize>) -> Box<dyn Iterator<Item = Cow<'s, Operation<'s>>> + 's>;
}

impl Source for Ir<'_> {
    #[inline]
    fn names(&self) -> &NameTable<'_, ValueId, BlockId> {
        &self.names
    }

    #[inline]
    fn blocks(&self, r: RegionId) -> Cow<'_, [BlockId]> {
        Cow::Borrowed(Ir::blocks(self, r))
    }

    #[inline]
    fn args(&self, b: BlockId) -> Cow<'_, [BlockArg<'_>]> {
        Cow::Borrowed(&self.node(b).args)
    }

    #[inline]
    fn len(&self, b: BlockId) -> usize {
        self.node(b).ops.len()
    }

    fn ops<'s>(&'s self, b: BlockId, range: Range<usize>) -> Box<dyn Iterator<Item = Cow<'s, Operation<'s>>> + 's> {
        Box::new(self.node(b).ops[range].iter().map(Cow::Borrowed))
    }
}

impl crate::IntoStatic for BlockNode<'_> {
    type Static = BlockNode<'static>;

    fn into_static(self) -> BlockNode<'static> {
        BlockNode { args: self.args.into_iter().map(|a| a.into_static()).collect(), ops: self.ops.into_iter().map(|o| o.into_static()).collect() }
    }
}

impl crate::IntoStatic for Ir<'_> {
    type Static = Ir<'static>;

    fn into_static(self) -> Ir<'static> {
        Ir {
            regions: self.regions,
            blocks: self.blocks.map(BlockNode::into_static),
            values: self.values,
            names: self.names.into_static(),
            problems: self.problems,
            value_refs: self.value_refs.map(|(n, k)| (n.into_static(), k)),
            block_refs: self.block_refs.map(crate::IntoStatic::into_static),
            shadowing: self.shadowing,
        }
    }
}
