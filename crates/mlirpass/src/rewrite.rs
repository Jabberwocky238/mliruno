use alloc::vec;
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use mlirformat::{Type, Attribute};
use mlirformat::Op;

use crate::{Mapping, Body, BlockId, OpData, OpId, RegionId, ValueId, Fold, Folded};
use mlirformat::Trait;
use mlirformat::{scf, scf_hand};

pub trait Listener<'a> {
    fn inserted(&mut self, _body: &Body<'a>, _op: OpId) {}
    fn moved(&mut self, body: &Body<'a>, op: OpId) {
        self.inserted(body, op)
    }
    fn modified(&mut self, _body: &Body<'a>, _op: OpId) {}
    fn replaced(&mut self, _body: &Body<'a>, _op: OpId, _with: &[ValueId]) {}
    fn erased(&mut self, _body: &Body<'a>, _op: OpId) {}
    fn block_erased(&mut self, _body: &Body<'a>, _block: BlockId) {}
    fn record_replacement(&mut self, _body: &Body<'a>, _op: OpId, _with: &[ValueId]) -> bool {
        false
    }
}

pub struct Quiet;

impl Listener<'_> for Quiet {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InsertPoint {
    pub block: BlockId,
    pub before: Option<OpId>,
}

pub struct Rewriter<'r, 'a, L: Listener<'a> + ?Sized = dyn Listener<'a> + 'r> {
    pub body: &'r mut Body<'a>,
    pub listener: &'r mut L,
    pub ip: Option<InsertPoint>,
    pub loc: Option<mlirformat::Str<'a>>,
}

impl<'r, 'a> Rewriter<'r, 'a> {
    pub fn new(body: &'r mut Body<'a>, listener: &'r mut dyn Listener<'a>) -> Self {
        Self { body, listener, ip: None, loc: None }
    }
}

impl<'r, 'a, L: Listener<'a>> Rewriter<'r, 'a, L> {
    pub fn typed(body: &'r mut Body<'a>, listener: &'r mut L) -> Self {
        Self { body, listener, ip: None, loc: None }
    }
}

impl<'r, 'a, L: Listener<'a> + ?Sized> Rewriter<'r, 'a, L> {
    pub fn fuse_locs(&mut self, ops: &[OpId]) {
        let owned: Vec<Option<mlirformat::Str<'a>>> = ops.iter().map(|o| self.body[*o].loc()).collect();
        let locs: Vec<Option<&str>> = owned.iter().map(|l| l.as_deref()).collect();
        self.loc = Some(fused_loc(&locs).into());
    }

    pub fn with_body(&mut self, data: OpData<'a>, types: &[Type<'a>], blocks: &[Vec<Type<'a>>], fill: &mut dyn FnMut(&mut Self, usize, &[ValueId])) -> OpId {
        let op = self.body.create(data, types);
        let mut made = Vec::new();
        for args in blocks {
            let r = self.body.add_region(op);
            let a: Vec<_> = args.iter().map(|t| (t.clone(), None)).collect();
            made.push(self.body.add_block(r, &a));
        }
        let saved = self.ip;
        for (k, blk) in made.into_iter().enumerate() {
            self.set_end(blk);
            let args = self.body[blk].args.clone();
            fill(self, k, &args);
        }
        self.ip = saved;
        self.insert(op)
    }

    pub fn build_for(&mut self, lb: ValueId, ub: ValueId, step: ValueId, inits: &[ValueId], body: &mut dyn FnMut(&mut Self, ValueId, &[ValueId]) -> Vec<ValueId>) -> OpId {
        let types = self.body.types(inits);
        let mut ops = vec![lb, ub, step];
        ops.extend(inits);
        let mut args = vec![Type::Index];
        args.extend(types.clone());
        self.with_body(OpData::build("scf.for").operands(&ops), &types, &[args], &mut |rw, _, a| {
            let y = body(rw, a[0], &a[1..]);
            rw.gen_op::<scf::YieldOp>(&y, &[]);
        })
    }

    pub fn build_if_then(&mut self, cond: ValueId, then: &mut dyn FnMut(&mut Self)) -> OpId {
        let op = self.body.gen_op::<scf_hand::If>(&[cond], &[]);
        let r = self.body.add_region(op);
        self.body.add_region(op);
        let blk = self.body.add_block(r, &[]);
        let saved = self.ip;
        self.set_end(blk);
        then(self);
        self.emit(scf::YieldOp::new(alloc::vec![], alloc::vec![]));
        self.ip = saved;
        self.insert(op)
    }

    pub fn build_if(&mut self, cond: ValueId, types: &[Type<'a>], then: &mut dyn FnMut(&mut Self) -> Option<ValueId>, other: &mut dyn FnMut(&mut Self) -> Option<ValueId>) -> OpId {
        self.with_body(OpData::build("scf.if").operands(&[cond]), types, &[Vec::new(), Vec::new()], &mut |rw, k, _| {
            let v = if k == 0 { then(rw) } else { other(rw) };
            rw.gen_op::<scf::YieldOp>(&v.into_iter().collect::<Vec<_>>(), &[]);
        })
    }

    pub fn set_before(&mut self, op: OpId) {
        self.ip = Some(InsertPoint { block: self.body[op].parent.expect("op is not placed"), before: Some(op) });
    }

    pub fn set_after(&mut self, op: OpId) {
        let block = self.body[op].parent.expect("op is not placed");
        let next = self.body.next_op(op);
        self.ip = Some(InsertPoint { block, before: next });
    }

    pub fn set_start(&mut self, block: BlockId) {
        self.ip = Some(InsertPoint { block, before: self.body.first_op(block) });
    }

    pub fn set_end(&mut self, block: BlockId) {
        self.ip = Some(InsertPoint { block, before: None });
    }

    pub fn insert(&mut self, op: OpId) -> OpId {
        let ip = self.ip.expect("no insertion point");
        self.stamp(op);
        match ip.before {
            Some(b) => self.body.insert_before(op, b),
            None => self.body.insert(op, ip.block, None),
        }
        self.listener.inserted(self.body, op);
        op
    }

    pub fn create(&mut self, data: OpData<'a>, types: &[Type<'a>]) -> OpId {
        let op = self.create_here(data, types);
        self.insert(op)
    }

    fn create_here(&mut self, data: OpData<'a>, types: &[Type<'a>]) -> OpId {
        match self.ip {
            Some(ip) => self.body.create_for(ip.block, data, types),
            None => self.body.create(data, types),
        }
    }

    /// Puts at the insertion point the op struct `T` of `operands` and result types `types`, as
    /// ODS's generic builder makes it (new, empty regions)
    pub fn gen_op<T: Op<'a>>(&mut self, operands: &[ValueId], types: &[Type<'a>]) -> OpId {
        self.gen_with::<T>(operands, &[], types, Vec::new())
    }

    /// [`Rewriter::gen_op`] with successors and attributes
    pub fn gen_with<T: Op<'a>>(&mut self, operands: &[ValueId], successors: &[BlockId], types: &[Type<'a>], attrs: Vec<mlirformat::NamedAttr<'a>>) -> OpId {
        let op = self.body.generic_box::<T>(operands, successors, types.to_vec(), attrs);
        self.emit_box(op)
    }

    /// The first result of [`Rewriter::gen_op`] of one result type `ty`
    pub fn gen1<T: Op<'a>>(&mut self, operands: &[ValueId], ty: Type<'a>) -> ValueId {
        let o = self.gen_op::<T>(operands, &[ty]);
        self.body[o].results[0]
    }

    /// [`Rewriter::gen_op`] with attributes `attrs` (ODS's generic builder's attribute list)
    pub fn gen_attrs<T: Op<'a>>(&mut self, operands: &[ValueId], types: &[Type<'a>], attrs: Vec<mlirformat::NamedAttr<'a>>) -> OpId {
        self.gen_with::<T>(operands, &[], types, attrs)
    }

    /// The first result of [`Rewriter::gen_attrs`] of one result type `ty`
    pub fn gen1_attrs<T: Op<'a>>(&mut self, operands: &[ValueId], ty: Type<'a>, attrs: Vec<mlirformat::NamedAttr<'a>>) -> ValueId {
        let o = self.gen_attrs::<T>(operands, &[ty], attrs);
        self.body[o].results[0]
    }

    /// [`Rewriter::gen_attrs`], or what it folds to
    pub fn gen_or_fold_attrs<T: Op<'a>>(&mut self, operands: &[ValueId], types: &[Type<'a>], attrs: Vec<mlirformat::NamedAttr<'a>>) -> Vec<ValueId> {
        let op = self.body.generic_box::<T>(operands, &[], types.to_vec(), attrs);
        self.emit_boxed_or_fold(op)
    }

    /// [`Rewriter::gen_attrs`] before `op`, `op` replaced by its results
    pub fn replace_gen_attrs<T: Op<'a>>(&mut self, op: OpId, operands: &[ValueId], types: &[Type<'a>], attrs: Vec<mlirformat::NamedAttr<'a>>) -> OpId {
        self.set_before(op);
        let new = self.gen_attrs::<T>(operands, types, attrs);
        let results = self.body[new].results.clone();
        self.replace_op(op, &results);
        new
    }

    /// [`Rewriter::gen_op`], or what it folds to
    pub fn gen_or_fold<T: Op<'a>>(&mut self, operands: &[ValueId], types: &[Type<'a>]) -> Vec<ValueId> {
        let op = self.body.generic_box::<T>(operands, &[], types.to_vec(), Vec::new());
        self.emit_boxed_or_fold(op)
    }

    /// [`Rewriter::gen_op`] before `op`, `op` replaced by its results
    pub fn replace_gen<T: Op<'a>>(&mut self, op: OpId, operands: &[ValueId], types: &[Type<'a>]) -> OpId {
        self.set_before(op);
        let new = self.gen_op::<T>(operands, types);
        let results = self.body[new].results.clone();
        self.replace_op(op, &results);
        new
    }

    /// Puts the op struct `op` at the insertion point
    pub fn emit<O: Op<'a>>(&mut self, op: O) -> OpId {
        self.emit_box(alloc::boxed::Box::new(op))
    }

    /// Puts `op` at the insertion point
    pub fn emit_box(&mut self, op: alloc::boxed::Box<dyn Op<'a> + 'a>) -> OpId {
        let id = self.place_new(op);
        self.insert(id)
    }

    fn place_new(&mut self, op: alloc::boxed::Box<dyn Op<'a> + 'a>) -> OpId {
        match self.ip {
            Some(ip) => self.body.create_op_for(ip.block, op),
            None => self.body.create_op(op),
        }
    }

    /// Puts the op struct `op` at the insertion point, or what it folds to
    pub fn emit_or_fold<O: Op<'a>>(&mut self, op: O) -> Vec<ValueId> {
        self.emit_boxed_or_fold(alloc::boxed::Box::new(op))
    }

    /// [`emit_or_fold`](Self::emit_or_fold) of an op struct chosen at run time
    pub fn emit_boxed_or_fold(&mut self, op: alloc::boxed::Box<dyn Op<'a> + 'a>) -> Vec<ValueId> {
        let id = self.place_new(op);
        self.fold_in(id)
    }


    pub fn create_or_fold(&mut self, data: OpData<'a>, types: &[Type<'a>]) -> Vec<ValueId> {
        let op = self.create_here(data, types);
        self.fold_in(op)
    }

    fn fold_in(&mut self, op: OpId) -> Vec<ValueId> {
        let ip = self.ip.expect("no insertion point");
        self.stamp(op);
        match ip.before {
            Some(b) => self.body.insert_before(op, b),
            None => self.body.insert(op, ip.block, None),
        }
        let constant = self.body.has(op, mlirformat::Trait::ConstantLike);
        if !constant && let crate::Fold::Results(folded) = self.body.fold(op) {
            let name = alloc::string::String::from(&*self.body[op].name());
            let mut out = Vec::new();
            let mut constants = Vec::new();
            let mut ok = true;
            for (f, r) in folded.into_iter().zip(self.body[op].results.clone()) {
                match f {
                    crate::Folded::Value(v) => out.push(v),
                    crate::Folded::Attr(a) => {
                        let ty = self.body[r].ty.clone();
                        match self.body.materialize(&name, &a, &ty) {
                            Some(d) => {
                                let loc = self.body[op].loc();
                                let c = self.body.create_op(d);
                                self.body[c].set_loc(loc);
                                out.push(self.body[c].results[0]);
                                constants.push(c);
                            }
                            None => ok = false,
                        }
                    }
                }
            }
            if ok && !out.is_empty() {
                for c in constants {
                    self.body.insert_before(c, op);
                    self.listener.inserted(self.body, c);
                }
                self.body.erase(op);
                return out;
            }
        }
        self.listener.inserted(self.body, op);
        self.body[op].results.clone().to_vec()
    }

    fn stamp(&mut self, op: OpId) {
        if self.loc.is_none() {
            return;
        }
        let mut bare = Vec::new();
        self.body.walk(op, &mut |o| bare.push(o));
        for o in bare {
            if self.body[o].loc().is_none() {
                self.body[o].loc().clone_from(&self.loc);
            }
        }
    }

    pub fn create_with(&mut self, data: OpData<'a>, types: &[Type<'a>], regions: impl FnOnce(&mut Body<'a>, OpId)) -> OpId {
        let op = self.create_here(data, types);
        regions(self.body, op);
        self.insert(op)
    }

    /// Changes op `op` as its struct `T` (see [`Body::update`]), telling the listener
    pub fn update<T: mlirformat::Op<'a>>(&mut self, op: OpId, f: impl FnOnce(&mut T)) -> bool {
        let changed = self.body.update(op, f);
        if changed {
            self.listener.modified(self.body, op);
        }
        changed
    }

    pub fn modify(&mut self, op: OpId, f: impl FnOnce(&mut Body<'a>)) {
        f(self.body);
        self.listener.modified(self.body, op);
    }

    pub fn replace_all_uses(&mut self, from: ValueId, to: ValueId) {
        for u in self.body[from].uses.clone().into_iter().rev() {
            self.modify(u.op, |b| b.set_operand(u.op, u.index as usize, to));
        }
    }

    pub fn replace_uses_if(&mut self, from: ValueId, to: ValueId, mut pick: impl FnMut(&Body<'a>, crate::Use) -> bool) {
        for u in self.body[from].uses.clone().into_iter().rev() {
            if pick(self.body, u) {
                self.modify(u.op, |b| b.set_operand(u.op, u.index as usize, to));
            }
        }
    }

    pub fn replace_op_uses(&mut self, op: OpId, with: &[ValueId]) {
        self.listener.replaced(self.body, op, with);
        for (r, w) in self.body[op].results.clone().into_iter().zip(with) {
            self.replace_all_uses(r, *w);
        }
    }

    pub fn replace_op(&mut self, op: OpId, with: &[ValueId]) {
        if self.listener.record_replacement(self.body, op, with) {
            if self.ip.is_some_and(|ip| ip.before == Some(op)) {
                self.set_after(op);
            }
            return;
        }
        self.replace_op_uses(op, with);
        self.erase_op(op);
    }

    pub fn replace_with(&mut self, op: OpId, data: OpData<'a>, types: &[Type<'a>]) -> OpId {
        self.set_before(op);
        let new = self.create(data, types);
        let results = self.body[new].results.clone();
        self.replace_op(op, &results);
        new
    }

    /// Replaces `op` with the op struct `with`
    pub fn replace_by<O: Op<'a>>(&mut self, op: OpId, with: O) -> OpId {
        self.set_before(op);
        let new = self.emit(with);
        let results = self.body[new].results.clone();
        self.replace_op(op, &results);
        new
    }

    pub fn erase_op(&mut self, op: OpId) {
        if self.ip.is_some_and(|ip| ip.before == Some(op)) {
            self.set_after(op);
        }
        if self.listener.record_replacement(self.body, op, &[]) {
            return;
        }
        self.erase_tree(op);
    }

    fn erase_tree(&mut self, op: OpId) {
        for r in self.body[op].regions().into_iter().rev() {
            while let Some(&front) = self.body[r].blocks.first() {
                let order = self.body.post_order(front);
                for b in &order {
                    for o in self.body.block_ops(*b).into_iter().rev() {
                        self.erase_tree(o);
                    }
                }
                for b in order {
                    self.erase_block(b);
                }
            }
        }
        self.listener.erased(self.body, op);
        self.body.drop_result_uses(op);
        self.body.erase(op);
    }

    pub fn erase_block(&mut self, block: BlockId) {
        for o in self.body.block_ops(block).into_iter().rev() {
            self.body.drop_result_uses(o);
            self.erase_op(o);
        }
        for a in self.body[block].args.clone() {
            self.body.drop_value_uses(a);
        }
        self.listener.block_erased(self.body, block);
        self.body.remove_block(block);
    }

    pub fn move_before(&mut self, op: OpId, block: BlockId, before: Option<OpId>) {
        self.body.detach(op);
        match before {
            Some(b) => self.body.insert_before(op, b),
            None => self.body.insert(op, block, None),
        }
        self.listener.moved(self.body, op);
    }

    pub fn inline_body_before(&mut self, b: BlockId, before: OpId) {
        let parent = self.body[before].parent.expect("placed");
        let ends: Vec<OpId> = self.body.ops(b).filter(|o| (self.body[*o].is::<scf::YieldOp>() || self.body[*o].is::<scf::ConditionOp>())).collect();
        self.inline_block_before(b, parent, Some(before), &[]);
        for e in ends {
            self.erase_op(e);
        }
    }

    pub fn inline_block_before(&mut self, source: BlockId, dest: BlockId, before: Option<OpId>, args: &[ValueId]) {
        for (a, v) in self.body[source].args.clone().into_iter().zip(args) {
            self.replace_all_uses(a, *v);
        }
        for o in self.body.splice(source, None, dest, before) {
            self.listener.moved(self.body, o);
        }
        if self.ip.is_some_and(|ip| ip.block == source) {
            self.ip = Some(InsertPoint { block: dest, before });
        }
        self.erase_block(source);
    }

    pub fn merge_blocks(&mut self, source: BlockId, dest: BlockId, args: &[ValueId]) {
        self.inline_block_before(source, dest, None, args);
    }

    pub fn inline_region_before(&mut self, region: RegionId, into: RegionId, before: Option<BlockId>) {
        let blocks = core::mem::take(&mut self.body[region].blocks);
        let at = before.map_or(self.body[into].blocks.len(), |b| self.body[into].blocks.iter().position(|x| *x == b).expect("block not in region"));
        for (i, b) in blocks.iter().enumerate() {
            self.body[*b].parent = Some(into);
            self.body.region_insert(into, at + i, *b);
        }
    }

    pub fn notify_inserted(&mut self, op: OpId) {
        self.listener.inserted(self.body, op);
    }

    pub fn split_block(&mut self, block: BlockId, at: OpId) -> BlockId {
        let region = self.body[block].parent.expect("block not in a region");
        let new = self.body.add_block(region, &[]);
        let pos = self.body[region].blocks.iter().position(|b| *b == block).expect("block not in region");
        self.body[region].blocks.pop();
        self.body[region].blocks.insert(pos + 1, new);
        for o in self.body.splice(block, Some(at), new, None) {
            self.listener.moved(self.body, o);
        }
        new
    }

    pub fn create_block(&mut self, region: RegionId, types: &[Type<'a>]) -> BlockId {
        let args: Vec<_> = types.iter().map(|t| (t.clone(), None)).collect();
        let b = self.body.add_block(region, &args);
        self.set_end(b);
        b
    }

    pub fn touched(&mut self, op: OpId) {
        self.listener.modified(self.body, op);
    }
}

pub trait Pattern: Send + Sync {
    fn name(&self) -> &str;

    fn root(&self) -> Option<&str>;

    fn benefit(&self) -> u16 {
        1
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool;
}

type Place = ((core::cmp::Reverse<u16>, bool), u32);

#[derive(Default)]
pub struct PatternSet {
    by_root: BTreeMap<String, Vec<(Place, Box<dyn Pattern>)>>,
    any: Vec<(Place, Box<dyn Pattern>)>,
    added: u32,
}

impl PatternSet {
    pub fn add(&mut self, p: impl Pattern + 'static) -> &mut Self {
        self.add_boxed(Box::new(p))
    }

    pub fn add_boxed(&mut self, p: Box<dyn Pattern>) -> &mut Self {
        let place = ((core::cmp::Reverse(p.benefit()), p.root().is_none()), self.added);
        self.added += 1;
        let list = match p.root() {
            Some(r) => self.by_root.entry(String::from(r)).or_default(),
            None => &mut self.any,
        };
        let at = list.partition_point(|q| q.0 <= place);
        list.insert(at, (place, p));
        self
    }

    pub fn retain(&mut self, keep: impl Fn(&dyn Pattern) -> bool) {
        self.any.retain(|p| keep(p.1.as_ref()));
        self.by_root.retain(|_, list| {
            list.retain(|p| keep(p.1.as_ref()));
            !list.is_empty()
        });
    }

    pub fn for_op<'s>(&'s self, name: &str) -> impl Iterator<Item = &'s dyn Pattern> {
        let (mut own, mut any) = (self.by_root.get(name).map_or(&[][..], |l| &l[..]), &self.any[..]);
        core::iter::from_fn(move || {
            let take_own = match (own.first(), any.first()) {
                (Some(a), Some(b)) => a.0 < b.0,
                (Some(_), None) => true,
                (None, Some(_)) => false,
                (None, None) => return None,
            };
            let list = if take_own { &mut own } else { &mut any };
            let (first, rest) = list.split_first()?;
            *list = rest;
            Some(first.1.as_ref())
        })
    }

    pub fn is_empty(&self) -> bool {
        self.any.is_empty() && self.by_root.is_empty()
    }
}

impl Body<'_> {
    pub fn post_order(&self, entry: BlockId) -> Vec<BlockId> {
        let mut out = Vec::new();
        let mut seen = alloc::collections::BTreeSet::from([entry]);
        let mut stack = alloc::vec![(entry, 0usize)];
        while let Some((b, i)) = stack.pop() {
            match self.successors(b).get(i) {
                Some(s) => {
                    stack.push((b, i + 1));
                    if seen.insert(*s) {
                        stack.push((*s, 0));
                    }
                }
                None => out.push(b),
            }
        }
        out
    }

    pub fn drop_value_uses(&mut self, v: ValueId) {
        for u in core::mem::take(&mut self[v].uses) {
            let _ = u;
        }
    }

    pub fn drop_result_uses(&mut self, op: OpId) {
        for r in self[op].results.clone() {
            self.drop_value_uses(r);
        }
    }

    pub fn remove_block(&mut self, block: BlockId) {
        if let Some(r) = self[block].parent.take() {
            self[r].blocks.retain(|b| *b != block);
        }
    }

    pub fn region_insert(&mut self, region: RegionId, at: usize, block: BlockId) {
        self[region].blocks.insert(at, block);
    }
}

pub trait Build<'a>: Sized {
    fn body(&self) -> &Body<'a>;
    fn make(&mut self, data: OpData<'a>, types: &[Type<'a>]) -> OpId;
    fn replace(&mut self, op: OpId, values: &[ValueId]);
    fn remove(&mut self, op: OpId);
    fn before(&mut self, op: OpId);

    fn make1(&mut self, data: OpData<'a>, ty: Type<'a>) -> ValueId {
        let o = self.make(data, &[ty]);
        self.body()[o].results[0]
    }

    /// Puts the op struct `op` at the insertion point
    fn make_op(&mut self, op: Box<dyn Op<'a> + 'a>) -> OpId;

    fn body_mut(&mut self) -> &mut Body<'a>;

    /// Puts at the insertion point the op struct `T` of `operands` and result types `types`, as
    /// ODS's generic builder makes it
    fn gen_op<T: Op<'a>>(&mut self, operands: &[ValueId], types: &[Type<'a>]) -> OpId
    {
        let op = self.body_mut().generic_box::<T>(operands, &[], types.to_vec(), Vec::new());
        self.make_op(op)
    }

    /// [`Build::gen_op`] with attributes `attrs`
    fn gen_attrs<T: Op<'a>>(&mut self, operands: &[ValueId], types: &[Type<'a>], attrs: Vec<mlirformat::NamedAttr<'a>>) -> OpId {
        let op = self.body_mut().generic_box::<T>(operands, &[], types.to_vec(), attrs);
        self.make_op(op)
    }

    /// The first result of [`Build::gen_attrs`] of one result type `ty`
    fn gen1_attrs<T: Op<'a>>(&mut self, operands: &[ValueId], ty: Type<'a>, attrs: Vec<mlirformat::NamedAttr<'a>>) -> ValueId {
        let o = self.gen_attrs::<T>(operands, &[ty], attrs);
        self.body()[o].results[0]
    }

    /// The first result of [`Build::gen_op`] of one result type `ty`
    fn gen1<T: Op<'a>>(&mut self, operands: &[ValueId], ty: Type<'a>) -> ValueId
    {
        let o = self.gen_op::<T>(operands, &[ty]);
        self.body()[o].results[0]
    }

    /// Puts the op struct `op` at the insertion point; its first result
    fn put<O: Op<'a>>(&mut self, op: O) -> ValueId
    {
        let o = self.make_op(Box::new(op));
        self.body()[o].results[0]
    }
}

impl<'a> Build<'a> for Rewriter<'_, 'a> {
    fn body(&self) -> &Body<'a> {
        self.body
    }
    fn body_mut(&mut self) -> &mut Body<'a> {
        self.body
    }
    fn make(&mut self, data: OpData<'a>, types: &[Type<'a>]) -> OpId {
        self.create(data, types)
    }
    fn make_op(&mut self, op: Box<dyn Op<'a> + 'a>) -> OpId {
        self.emit_box(op)
    }
    fn replace(&mut self, op: OpId, values: &[ValueId]) {
        self.replace_op(op, values);
    }
    fn remove(&mut self, op: OpId) {
        self.erase_op(op);
    }
    fn before(&mut self, op: OpId) {
        self.set_before(op);
    }
}

impl<'a> Build<'a> for crate::ConversionRewriter<'_, 'a, '_> {
    fn body(&self) -> &Body<'a> {
        self.rw.body
    }
    fn body_mut(&mut self) -> &mut Body<'a> {
        self.rw.body
    }
    fn make(&mut self, data: OpData<'a>, types: &[Type<'a>]) -> OpId {
        self.rw.create(data, types)
    }
    fn make_op(&mut self, op: Box<dyn Op<'a> + 'a>) -> OpId {
        self.rw.emit_box(op)
    }
    fn replace(&mut self, op: OpId, values: &[ValueId]) {
        self.replace_values(op, values);
    }
    fn remove(&mut self, op: OpId) {
        self.erase(op);
    }
    fn before(&mut self, op: OpId) {
        self.rw.set_before(op);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionSimplify {
    Disabled,
    Normal,
    Aggressive,
}

impl core::str::FromStr for RegionSimplify {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        match s {
            "disabled" => Ok(Self::Disabled),
            "normal" => Ok(Self::Normal),
            "aggressive" => Ok(Self::Aggressive),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct GreedyConfig {
    pub top_down: bool,
    pub region_simplify: RegionSimplify,
    pub max_iterations: Option<u64>,
    pub max_rewrites: Option<u64>,
    pub fold: bool,
    pub cse_constants: bool,
}

impl Default for GreedyConfig {
    fn default() -> Self {
        Self { top_down: false, region_simplify: RegionSimplify::Aggressive, max_iterations: Some(10), max_rewrites: None, fold: true, cse_constants: true }
    }
}

use mlirformat::Id as _;

#[derive(Default)]
struct Slots {
    segs: Vec<Vec<u32>>,
}

impl Slots {
    const NONE: u32 = u32::MAX;

    fn get(&self, op: OpId) -> Option<usize> {
        let i = self.segs.get(op.seg() as usize)?.get(op.index() as usize).copied()?;
        (i != Self::NONE).then_some(i as usize)
    }

    fn set(&mut self, op: OpId, at: usize) {
        let s = op.seg() as usize;
        if self.segs.len() <= s {
            self.segs.resize_with(s + 1, Vec::new);
        }
        let seg = &mut self.segs[s];
        let i = op.index() as usize;
        if seg.len() <= i {
            seg.resize(i + 1, Self::NONE);
        }
        seg[i] = u32::try_from(at).unwrap_or(Self::NONE);
    }

    fn take(&mut self, op: OpId) -> Option<usize> {
        let at = self.get(op)?;
        self.segs[op.seg() as usize][op.index() as usize] = Self::NONE;
        Some(at)
    }

    fn clear(&mut self) {
        self.segs.iter_mut().for_each(|s| s.fill(Self::NONE));
    }
}

#[derive(Default)]
struct Worklist {
    list: Vec<Option<OpId>>,
    at: Slots,
}

impl Worklist {
    fn push(&mut self, op: OpId) {
        if self.at.get(op).is_some() {
            return;
        }
        self.at.set(op, self.list.len());
        self.list.push(Some(op));
    }

    fn pop(&mut self) -> Option<OpId> {
        while let Some(slot) = self.list.pop() {
            if let Some(op) = slot {
                self.at.take(op);
                return Some(op);
            }
        }
        None
    }

    fn remove(&mut self, op: OpId) {
        if let Some(i) = self.at.take(op) {
            self.list[i] = None;
        }
    }

    fn reverse(&mut self) {
        self.list.reverse();
        for (i, slot) in self.list.iter().enumerate() {
            if let Some(op) = slot {
                self.at.set(*op, i);
            }
        }
    }

    fn clear(&mut self) {
        self.list.clear();
        self.at.clear();
    }
}

struct Tracker {
    worklist: Worklist,
    scope: RegionId,
}

impl Tracker {
    fn add(&mut self, body: &Body<'_>, op: OpId) {
        let mut chain = Vec::new();
        let mut at = op;
        loop {
            chain.push(at);
            let Some(region) = body[at].parent.and_then(|b| body[b].parent) else { return };
            if region == self.scope {
                chain.into_iter().for_each(|o| self.worklist.push(o));
                return;
            }
            at = body[region].parent;
        }
    }

    fn add_operands(&mut self, body: &Body<'_>, op: OpId) {
        for v in &body[op].operands() {
            let Some(def) = body.def_op(*v) else { continue };
            let mut other = None;
            let mut many = false;
            for u in body[*v].uses.iter().rev() {
                if u.op == op || Some(u.op) == other {
                    continue;
                }
                if other.is_none() {
                    other = Some(u.op);
                    continue;
                }
                many = true;
                break;
            }
            if !many {
                self.add(body, def);
            }
        }
    }
}

impl<'a> Listener<'a> for Tracker {
    fn inserted(&mut self, body: &Body<'a>, op: OpId) {
        self.add(body, op);
    }

    fn modified(&mut self, body: &Body<'a>, op: OpId) {
        self.add(body, op);
    }

    fn erased(&mut self, body: &Body<'a>, op: OpId) {
        self.add_operands(body, op);
        self.worklist.remove(op);
    }
}

#[derive(Default)]
struct Folder<'a> {
    known: Vec<(RegionId, String, Attribute<'a>, Type<'a>, OpId)>,
}

impl<'a> Folder<'a> {
    fn owns(&self, op: OpId) -> bool {
        self.known.iter().any(|k| k.4 == op)
    }

    fn insert(&mut self, rw: &mut Rewriter<'_, 'a>, op: OpId, value: Attribute<'a>) -> bool {
        let block = rw.body[op].parent.expect("placed");
        let prev_owned = |f: &Self, b: &Body<'a>| {
            b.prev_op(op).is_some_and(|p| f.owns(p))
        };
        if self.owns(op) {
            if rw.body.first_op(block) != Some(op) && !prev_owned(self, rw.body) {
                let front = rw.body.first_op(block).expect("an op in the block");
                rw.body.detach(op);
                rw.body.insert_before(op, front);
                rw.body[op].set_loc(Some("unknown".into()));
            }
            return true;
        }
        let region = rw.body.insertion_region(block);
        let dialect: String = rw.body[op].name().split_once('.').map_or(&*rw.body[op].name(), |(ns, _)| ns).into();
        let ty = rw.body[rw.body[op].results[0]].ty.clone();
        if let Some(existing) = self.known.iter().find(|k| k.0 == region && k.1 == dialect && k.2 == value && k.3 == ty).map(|k| k.4) {
            let results = rw.body[existing].results.clone();
            rw.replace_op(op, &results);
            rw.body[existing].set_loc(Some("unknown".into()));
            return false;
        }
        let entry = rw.body[region].blocks[0];
        if block != entry {
            let front = rw.body.first_op(entry);
            rw.body.detach(op);
            match front {
                Some(f) => rw.body.insert_before(op, f),
                None => rw.body.insert(op, entry, None),
            }
            rw.body[op].set_loc(Some("unknown".into()));
        } else if rw.body.first_op(entry) != Some(op) && !prev_owned(self, rw.body) {
            let front = rw.body.first_op(entry).expect("an op in the block");
            rw.body.detach(op);
            rw.body.insert_before(op, front);
        }
        self.known.push((region, dialect, value, ty, op));
        true
    }
}

impl<'a> Body<'a> {
    pub fn insertion_region(&self, mut block: crate::BlockId) -> RegionId {
        loop {
            let region = self[block].parent.expect("block not in a region");
            let parent = self[region].parent;
            if self.might_have(parent, Trait::IsIsolatedFromAbove) || self[parent].parent.is_none() || self[parent].name() == "test.one_region_op" {
                return region;
            }
            block = self[parent].parent.expect("placed");
        }
    }

    pub fn apply_op_patterns_greedily(&mut self, ops: &[OpId], patterns: &PatternSet) {
        let regions = |op: OpId| {
            let mut out = Vec::new();
            let mut at = op;
            while let Some(r) = self[at].parent.and_then(|b| self[b].parent) {
                out.push(r);
                at = self[r].parent;
            }
            out
        };
        let Some(first) = ops.first() else { return };
        let all: Vec<Vec<RegionId>> = ops.iter().map(|o| regions(*o)).collect();
        let Some(scope) = regions(*first).into_iter().find(|r| all.iter().all(|c| c.contains(r))) else { return };
        let mut tracker = Tracker { worklist: Worklist::default(), scope };
        ops.iter().for_each(|o| tracker.worklist.push(*o));
        self.process(&mut tracker, patterns, &GreedyConfig::default());
    }

    pub fn walk_and_apply(&mut self, op: OpId, patterns: &PatternSet) -> bool {
        let mut matched = false;
        let mut ops = Vec::new();
        self.walk_post(op, &mut |o| ops.push(o));
        ops.pop();
        let mut quiet = crate::Quiet;
        for o in ops {
            if self[o].parent.is_none() {
                continue;
            }
            let name = alloc::string::String::from(self[o].name());
            let loc = self[o].loc();
            let mut rw = Rewriter::new(self, &mut quiet);
            rw.loc = loc;
            for p in patterns.for_op(&name) {
                if p.rewrite(&mut rw, o) {
                    matched = true;
                    break;
                }
            }
        }
        matched
    }

    pub fn apply_greedily(&mut self, region: RegionId, patterns: &PatternSet, config: &GreedyConfig) -> bool {
        let mut tracker = Tracker { worklist: Worklist::default(), scope: region };
        let mut iteration = 0u64;
        loop {
            iteration += 1;
            if config.max_iterations.is_some_and(|m| iteration > m) {
                return false;
            }
            tracker.worklist.clear();
            let mut folder = Folder::default();
            self.collect(region, config, &mut tracker, &mut folder);
            if config.top_down {
                tracker.worklist.reverse();
            }
            let mut again = Rewriter::new(self, &mut tracker).erase_unreachable_blocks(&[region]);
            again |= self.process(&mut tracker, patterns, config);
            if config.region_simplify != RegionSimplify::Disabled {
                again |= self.simplify_regions(&[region], config.region_simplify == RegionSimplify::Aggressive);
            }
            if !again {
                return true;
            }
        }
    }

    fn collect(&mut self, region: RegionId, config: &GreedyConfig, tracker: &mut Tracker, folder: &mut Folder<'a>) {
        for b in self[region].blocks.clone() {
            for op in self.block_ops(b) {
                if config.top_down {
                    if !self.duplicate_constant(op, config, tracker, folder) {
                        tracker.add(self, op);
                        self.collect_nested(op, config, tracker, folder);
                    }
                } else {
                    self.collect_nested(op, config, tracker, folder);
                    if !self.duplicate_constant(op, config, tracker, folder) {
                        tracker.add(self, op);
                    }
                }
            }
        }
    }

    fn duplicate_constant(&mut self, op: OpId, config: &GreedyConfig, tracker: &mut Tracker, folder: &mut Folder<'a>) -> bool {
        let Some(value) = config.cse_constants.then(|| self.constant_value(op)).flatten() else { return false };
        !folder.insert(&mut Rewriter::new(self, tracker), op, value)
    }

    fn collect_nested(&mut self, op: OpId, config: &GreedyConfig, tracker: &mut Tracker, folder: &mut Folder<'a>) {
        for r in self[op].regions() {
            self.collect(r, config, tracker, folder);
        }
    }

    fn process(&mut self, tracker: &mut Tracker, patterns: &PatternSet, config: &GreedyConfig) -> bool {
        let mut changed = false;
        let mut rewrites = 0u64;
        while config.max_rewrites.is_none_or(|m| rewrites < m) {
            let Some(op) = tracker.worklist.pop() else { break };
            if self.is_trivially_dead(op) {
                Rewriter::new(self, tracker).erase_op(op);
                changed = true;
                continue;
            }
            if config.fold && !self.has(op, Trait::ConstantLike) {
                match self.fold(op) {
                    Fold::Failed => {}
                    Fold::InPlace => {
                        tracker.add(self, op);
                        changed = true;
                        continue;
                    }
                    Fold::Results(results) => {
                        if self.replace_folded(op, results, tracker) {
                            changed = true;
                            continue;
                        }
                    }
                }
            }
            let name = alloc::string::String::from(self[op].name());
            let loc = self[op].loc();
            let mut rw = Rewriter::new(self, tracker);
            rw.loc = loc;
            for p in patterns.for_op(&name) {
                if p.rewrite(&mut rw, op) {
                    changed = true;
                    rewrites += 1;
                    break;
                }
            }
        }
        changed
    }

    fn replace_folded(&mut self, op: OpId, results: Vec<Folded<'a>>, tracker: &mut Tracker) -> bool {
        let name = alloc::string::String::from(self[op].name());
        let types = self.types(&self[op].results.clone());
        let loc = self[op].loc();
        let mut rw = Rewriter::new(self, tracker);
        rw.set_before(op);
        let mut values = Vec::new();
        let mut made = Vec::new();
        for (r, ty) in results.into_iter().zip(&types) {
            match r {
                Folded::Value(v) => values.push(v),
                Folded::Attr(a) => match rw.body.materialize(&name, &a, ty) {
                    Some(data) => {
                        let c = rw.emit_box(data);
                        rw.body[c].set_loc(loc.clone());
                        made.push(c);
                        values.push(rw.body[c].results[0]);
                    }
                    None => {
                        made.into_iter().for_each(|c| rw.erase_op(c));
                        return false;
                    }
                },
            }
        }
        rw.replace_op(op, &values);
        true
    }
}

impl<'r, 'a, L: crate::Listener<'a> + ?Sized> crate::Rewriter<'r, 'a, L> {
    pub fn clone(&mut self, op: OpId, map: &mut Mapping) -> OpId {
        let c = self.body.clone_op(op, map);
        self.insert(c);
        for nested in self.body.ops_in(c).into_iter().skip(1) {
            self.notify_inserted(nested);
        }
        c
    }

    pub fn clone_region_before(&mut self, from: crate::RegionId, into: crate::RegionId, before: Option<crate::BlockId>, map: &mut Mapping) {
        let made = self.body.clone_region_into(from, into, before, map);
        for b in made {
            for o in self.body.block_ops(b) {
                for nested in self.body.ops_in(o) {
                    self.notify_inserted(nested);
                }
            }
        }
    }

    /// Puts at the insertion point `op` made again with `operands` and result types `types`,
    /// with new, empty regions; `op` stays
    pub fn remake(&mut self, op: OpId, operands: &[ValueId], types: &[Type<'a>]) -> OpId {
        self.remake_cut(op, operands, types, None)
    }

    /// [`Rewriter::remake`], the operands cut in groups as `sizes` says
    pub fn remake_cut(&mut self, op: OpId, operands: &[ValueId], types: &[Type<'a>], sizes: Option<&[usize]>) -> OpId {
        let made = self.body.remade_with(op, operands, types.to_vec(), sizes);
        let n = made.parts().regions.iter().map(|g| g.len()).sum::<usize>() as u32;
        let new = self.emit_box(made);
        self.body[new].given = n;
        new
    }

    pub fn with_extra_results(&mut self, op: OpId, extra: &[Type<'a>]) -> OpId {
        let d = &self.body[op];
        let types: Vec<_> = d.results.iter().map(|r| self.body[*r].ty.clone()).chain(extra.iter().cloned()).collect();
        let old_regions = d.regions();
        let ip = self.ip;
        self.set_before(op);
        let made = self.body.remade(op, types);
        let new = self.emit_box(made);
        self.body[new].given = old_regions.len() as u32;
        self.ip = ip;
        for (i, r) in old_regions.into_iter().enumerate() {
            let into = self.body[new].regions()[i];
            self.inline_region_before(r, into, None);
        }
        let n = self.body[op].results.len();
        let replacements: Vec<ValueId> = self.body[new].results[..n].to_vec();
        self.replace_op(op, &replacements);
        new
    }

    pub fn erase_op_results(&mut self, op: OpId, erase: &[usize]) -> OpId {
        let d = &self.body[op];
        let types: Vec<_> = d.results.iter().enumerate().filter(|(i, _)| !erase.contains(i)).map(|(_, r)| self.body[*r].ty.clone()).collect();
        let old_regions = d.regions();
        self.set_before(op);
        let made = self.body.remade(op, types);
        let new = self.emit_box(made);
        self.body[new].given = old_regions.len() as u32;
        for (i, r) in old_regions.into_iter().enumerate() {
            let into = self.body[new].regions()[i];
            self.inline_region_before(r, into, None);
        }
        let mut next = self.body[new].results.clone().into_iter();
        let replacements: Vec<ValueId> = (0..self.body[op].results.len()).map(|i| if erase.contains(&i) { self.body[op].results[i] } else { next.next().expect("result") }).collect();
        self.replace_op(op, &replacements);
        new
    }
}

pub fn fused_loc(locs: &[Option<&str>]) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut parts: Vec<&str> = Vec::new();
    for l in locs.iter().flatten() {
        let l = l.trim();
        match l.strip_prefix("fused[").and_then(|r| r.strip_suffix(']')) {
            Some(inner) => parts.extend(split_top(inner)),
            None => parts.push(l),
        }
    }
    for p in parts {
        if p != "unknown" && !out.contains(&p) {
            out.push(p);
        }
    }
    match out.as_slice() {
        [] => "unknown".into(),
        [one] => (*one).into(),
        _ => alloc::format!("fused[{}]", out.join(", ")),
    }
}

fn split_top(s: &str) -> Vec<&str> {
    let (mut out, mut depth, mut start, mut quoted, mut escaped) = (Vec::new(), 0i32, 0usize, false, false);
    for (i, c) in s.char_indices() {
        if quoted {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => quoted = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => quoted = true,
            '(' | '[' | '<' | '{' => depth += 1,
            ')' | ']' | '>' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(s[start..].trim());
    out
}
