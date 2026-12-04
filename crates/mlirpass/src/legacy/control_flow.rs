//! Control flow between blocks and between regions, through `BranchOpInterface`,
//! `RegionBranchOpInterface` and `RegionBranchTerminatorOpInterface`.

use alloc::vec;
use alloc::vec::Vec;
use core::ops::Range;

use mlirformat::Attribute;

use mlirformat::interfaces::types::{Operand, Point, Succ, SuccessorOperands};
use mlirformat::interfaces::control_flow_interfaces::{BranchOpInterface, RegionBranchOpInterface, RegionBranchTerminatorOpInterface};
use crate::BodyCx;
use crate::{BlockId, Body, OpId, ValueId};

/// The operand indices of group `g` of op struct `o`
pub fn group_range(o: &dyn mlirformat::Op<'_>, g: usize) -> Range<usize> {
    let parts = o.parts();
    let start = parts.operands.iter().take(g).map(|x| x.len()).sum();
    start..start + parts.operands.get(g).map_or(0, |x| x.len())
}

/// What branch `op` passes its successor from operand group `g` (`BranchOpInterface`'s
/// `getSuccessorOperands` for an op whose successors each take one group)
pub fn group_successor<'a>(o: &dyn mlirformat::Op<'_>, g: usize) -> SuccessorOperands<'a> {
    SuccessorOperands { produced: 0, operands: group_range(o, g), group: g, split: None }
}

/// What a switch passes case `k`: the `k`th slice of operand group `g`, the slices' sizes held
/// in attribute `split` (`segments`)
pub fn case_successor<'a>(o: &dyn mlirformat::Op<'_>, g: usize, segments: &mlirformat::Attribute<'_>, split: &'static str, k: usize) -> SuccessorOperands<'a> {
    let parts: Vec<usize> = segments.dense_values().unwrap_or_default().into_iter().map(|n: i64| n as usize).collect();
    let start = group_range(o, g).start + parts.iter().take(k).sum::<usize>();
    let len = parts.get(k).copied().unwrap_or(0);
    SuccessorOperands { produced: 0, operands: start..start + len, group: g, split: Some((mlirformat::Str::Borrowed(split), k)) }
}

/// The argument of a successor of branch `op` that operand `operand` goes to
/// (`getSuccessorBlockArgument`)
pub fn successor_block_argument<'a, T: BranchOpInterface<'a, BodyCx> + ?Sized>(t: &T, b: &Body<'a>, op: OpId, operand: u32) -> Option<ValueId> {
    let operand = operand as usize;
    b[op].successors().iter().enumerate().find_map(|(i, blk)| {
        let s = t.get_successor_operands(b, op, i as u32);
        s.operands.contains(&operand).then(|| b[*blk].args.get(s.produced + operand - s.operands.start).copied()).flatten()
    })
}

impl<'a> Body<'a> {
    /// Whether `op` is a branch: its struct implements `BranchOpInterface`
    pub fn is_branch(&self, op: OpId) -> bool {
        self.implements::<dyn BranchOpInterface<'static, BodyCx>>(op)
    }

    /// What branch `op` passes its `i`th successor
    pub fn successor_operands_of(&self, op: OpId, i: usize) -> Option<SuccessorOperands<'a>> {
        Some(self.iface::<dyn BranchOpInterface<'static, BodyCx>>(op)?.get_successor_operands(self, op, i as u32))
    }

    /// The operands branch `op` forwards to its `i`th successor
    pub fn successor_operands(&self, op: OpId, i: usize) -> Option<Range<usize>> {
        self.successor_operands_of(op, i).map(|s| s.operands)
    }

    /// How many of the `i`th successor's arguments branch `op` makes itself, and the operands it
    /// forwards to the rest
    pub fn successor_layout(&self, op: OpId, i: usize) -> Option<(usize, Range<usize>)> {
        self.successor_operands_of(op, i).map(|s| (s.produced, s.operands))
    }

    /// The value branch `op` passes the `i`th successor's argument `arg`: `Some(None)` when it
    /// makes the value itself
    pub fn successor_arg_value(&self, op: OpId, i: usize, arg: usize) -> Option<Option<ValueId>> {
        let (produced, range) = self.successor_layout(op, i)?;
        Some(arg.checked_sub(produced).and_then(|j| range.clone().nth(j)).map(|k| self[op].operands()[k]))
    }

    pub fn forwards_to_successors(&self, op: OpId) -> bool {
        self.is_branch(op)
    }

    pub fn erase_successor_args(&mut self, op: OpId, i: usize, args: &[usize]) {
        let produced = self.successor_layout(op, i).map_or(0, |(p, _)| p);
        let dead: Vec<usize> = args.iter().filter_map(|a| a.checked_sub(produced)).collect();
        self.erase_successor_operands(op, i, &dead);
    }

    pub fn append_successor_operands(&mut self, op: OpId, i: usize, values: &[ValueId]) {
        let Some(s) = self.successor_operands_of(op, i) else { return };
        let mut operands = self[op].operands();
        operands.insert_many(s.operands.end, values.iter().copied());
        self.resize_successor(op, &s, operands, values.len() as isize);
    }

    pub fn erase_successor_operand(&mut self, op: OpId, i: usize, j: usize) {
        self.erase_successor_operands(op, i, &[j]);
    }

    pub fn erase_successor_operands(&mut self, op: OpId, i: usize, dead: &[usize]) {
        if dead.is_empty() {
            return;
        }
        let Some(s) = self.successor_operands_of(op, i) else { return };
        let range = s.operands.clone();
        let operands: crate::Ids<ValueId> = self[op].operands().iter().enumerate().filter(|(at, _)| !(range.contains(at) && dead.binary_search(&(at - range.start)).is_ok())).map(|(_, v)| *v).collect();
        self.resize_successor(op, &s, operands, -(dead.len() as isize));
    }

    /// Gives `op` the operands `operands`, the successor operands `s` resized `by`
    fn resize_successor(&mut self, op: OpId, s: &SuccessorOperands<'a>, operands: crate::Ids<ValueId>, by: isize) {
        if let Some((split, k)) = &s.split
            && let Some(mut parts) = self[op].get(split).as_ref().and_then(mlirformat::Attribute::dense_values)
        {
            parts[*k] = (parts[*k] + by as i64).max(0);
            self[op].set(split, mlirformat::Attribute::dense_i32(&parts.iter().map(|p| *p as usize).collect::<Vec<_>>()));
        }
        let mut sizes: Vec<usize> = self[op].op.parts().operands.iter().map(|g| g.len()).collect();
        sizes[s.group] = sizes[s.group].saturating_add_signed(by);
        let new = self.regrouped(op, &operands, Some(&sizes)).unwrap_or_else(|g| panic!("`{}`: successor operands not resized", g.name));
        self.reset_op(op, new);
    }
}

/// The terminators that end the blocks of region `r`
pub fn region_terminators(b: &Body<'_>, r: mlirformat::RegionId) -> Vec<OpId> {
    b[r].blocks.iter().filter_map(|blk| b.last_op(*blk)).filter(|t| b.is_region_terminator(*t)).collect()
}

/// The points of region branch op `op` that pass control to `succ`
pub fn predecessors_of<'a, T: RegionBranchOpInterface<'a, BodyCx> + ?Sized>(t: &T, b: &Body<'a>, op: OpId, succ: Succ) -> Vec<Point> {
    let mut points = vec![Point::Parent];
    for r in b[op].regions() {
        points.extend(region_terminators(b, r).into_iter().map(Point::Terminator));
    }
    points.into_iter().filter(|p| t.get_successor_regions(b, op, *p).contains(&succ)).collect()
}

/// The ODS default bodies of `RegionBranchOpInterface`'s methods besides
/// `get_entry_successor_operands`, `get_successor_regions` and `get_successor_inputs`
/// (`but_entry`: and besides `get_entry_successor_regions`; `but_bounds`: besides
/// `get_region_invocation_bounds`; `but_entry_bounds`: besides both)
#[macro_export]
macro_rules! region_branch_defaults {
    () => {
        fn get_entry_successor_regions(&self, b: &$crate::Body<'a>, op: mlirformat::OpId, _: &[Option<mlirformat::Attribute<'a>>]) -> Vec<mlirformat::interfaces::types::Succ> {
            self.get_successor_regions(b, op, mlirformat::interfaces::types::Point::Parent)
        }

        $crate::region_branch_defaults!(but_entry);
    };
    (but_bounds) => {
        fn get_entry_successor_regions(&self, b: &$crate::Body<'a>, op: mlirformat::OpId, _: &[Option<mlirformat::Attribute<'a>>]) -> Vec<mlirformat::interfaces::types::Succ> {
            self.get_successor_regions(b, op, mlirformat::interfaces::types::Point::Parent)
        }

        $crate::region_branch_defaults!(but_entry_bounds);
    };
    (but_entry) => {
        fn get_region_invocation_bounds(&self, b: &$crate::Body<'a>, op: mlirformat::OpId, _: &[Option<mlirformat::Attribute<'a>>]) -> Vec<mlirformat::interfaces::types::InvocationBounds> {
            b[op].regions().iter().map(|_| mlirformat::interfaces::types::InvocationBounds { lower: 0, upper: None }).collect()
        }

        $crate::region_branch_defaults!(but_entry_bounds);
    };
    (but_entry_bounds) => {

        fn get_successor_regions_with_region(&self, b: &$crate::Body<'a>, op: mlirformat::OpId, region: mlirformat::RegionId) -> Vec<mlirformat::interfaces::types::Succ> {
            let mut out = Vec::new();
            for t in $crate::region_terminators(b, region) {
                for s in self.get_successor_regions(b, op, mlirformat::interfaces::types::Point::Terminator(t)) {
                    if !out.contains(&s) {
                        out.push(s);
                    }
                }
            }
            out
        }

        fn get_predecessors(&self, b: &$crate::Body<'a>, op: mlirformat::OpId, successor: mlirformat::interfaces::types::Succ) -> Vec<mlirformat::interfaces::types::Point> {
            $crate::predecessors_of(self, b, op, successor)
        }

        fn get_predecessor_values(&self, b: &$crate::Body<'a>, op: mlirformat::OpId, successor: mlirformat::interfaces::types::Succ, index: i32) -> Vec<mlirformat::ValueId> {
            let index = index as usize;
            let mut out = Vec::new();
            for p in self.get_predecessors(b, op, successor) {
                let values = match p {
                    mlirformat::interfaces::types::Point::Parent => self.get_entry_successor_operands(b, op, successor),
                    mlirformat::interfaces::types::Point::Terminator(_) => b.forwarded(op, p, successor).into_iter().map(|(o, i)| b[o].operands()[i]).collect(),
                };
                out.extend(values.get(index).copied());
            }
            out
        }

        fn are_types_compatible(&self, _: &$crate::Body<'a>, _: mlirformat::OpId, lhs: mlirformat::Type<'a>, rhs: mlirformat::Type<'a>) -> bool {
            lhs == rhs
        }
    };
}


/// The ODS default body of `RegionBranchTerminatorOpInterface::get_successor_regions`: what the
/// parent region branch op says of this terminator
#[macro_export]
macro_rules! region_terminator_defaults {
    () => {
        fn get_successor_regions(&self, b: &$crate::Body<'a>, op: mlirformat::OpId, _: &[Option<mlirformat::Attribute<'a>>]) -> Vec<mlirformat::interfaces::types::Succ> {
            let Some(parent) = b.parent_op(op) else { return Vec::new() };
            b.region_successors(parent, mlirformat::interfaces::types::Point::Terminator(op)).into_iter().map(|(s, _)| s).collect()
        }
    };
}


/// Implements `RegionBranchTerminatorOpInterface` for terminators that forward all their
/// operands to whichever successor
#[macro_export]
macro_rules! forward_all_terminator {
    ($($op:ident),+ $(,)?) => {$(
        impl<'a> mlirformat::interfaces::control_flow_interfaces::RegionBranchTerminatorOpInterface<'a, $crate::BodyCx> for $op<'a> {
            fn get_mutable_successor_operands(&self, b: &$crate::Body<'a>, op: mlirformat::OpId, _: mlirformat::interfaces::types::Succ) -> Vec<mlirformat::interfaces::types::Operand> {
                (0..b[op].operands().len()).map(|i| (op, i)).collect()
            }

            $crate::region_terminator_defaults!();
        }
    )+};
}

impl<'a> Body<'a> {
    /// Whether `op` is a region branch op: its struct implements `RegionBranchOpInterface`
    pub fn is_region_branch(&self, op: OpId) -> bool {
        self.implements::<dyn RegionBranchOpInterface<'static, BodyCx>>(op)
    }

    /// Whether `t` ends a region of a region branch op: its struct implements
    /// `RegionBranchTerminatorOpInterface`
    pub fn is_region_terminator(&self, t: OpId) -> bool {
        self.implements::<dyn RegionBranchTerminatorOpInterface<'static, BodyCx>>(t)
    }

    pub fn region_args(&self, op: OpId, r: usize, skip: usize) -> Vec<ValueId> {
        let region = self[op].regions()[r];
        self[region].blocks.first().map(|b| self[*b].args.iter().skip(skip).copied().collect()).unwrap_or_default()
    }

    /// Each successor `op` may pass control to from `point`, with the values that take what it
    /// passes
    pub fn region_successors(&self, op: OpId, point: Point) -> Vec<(Succ, Vec<ValueId>)> {
        let Some(i) = self.iface::<dyn RegionBranchOpInterface<'static, BodyCx>>(op) else { return Vec::new() };
        i.get_successor_regions(self, op, point).into_iter().map(|s| (s, i.get_successor_inputs(self, op, s))).collect()
    }

    /// The successors `op` may enter, its operands' constant values being `c`
    pub fn entry_successors(&self, op: OpId, c: &[Option<Attribute<'a>>]) -> Vec<(Succ, Vec<ValueId>)> {
        let Some(i) = self.iface::<dyn RegionBranchOpInterface<'static, BodyCx>>(op) else { return Vec::new() };
        i.get_entry_successor_regions(self, op, c).into_iter().map(|s| (s, i.get_successor_inputs(self, op, s))).collect()
    }

    /// The successors terminator `t` of region branch op `op` may pass control to, its
    /// operands' constant values being `c`
    pub fn terminator_successors(&self, op: OpId, t: OpId, c: &[Option<Attribute<'a>>]) -> Vec<(Succ, Vec<ValueId>)> {
        let (Some(i), Some(term)) = (self.iface::<dyn RegionBranchOpInterface<'static, BodyCx>>(op), self.iface::<dyn RegionBranchTerminatorOpInterface<'static, BodyCx>>(t)) else { return Vec::new() };
        term.get_successor_regions(self, t, c).into_iter().map(|s| (s, i.get_successor_inputs(self, op, s))).collect()
    }

    pub fn region_reachable(&self, op: OpId, from: usize, to: usize) -> bool {
        let regions = &self[op].regions();
        let mut visited = alloc::vec![false; regions.len()];
        visited[from] = true;
        let mut work = Vec::new();
        let enqueue = |r: usize, work: &mut Vec<usize>| {
            for blk in self[regions[r]].blocks.iter() {
                let Some(t) = self.last_op(*blk) else { continue };
                if !self.is_region_terminator(t) {
                    continue;
                }
                work.extend(self.region_successors(op, Point::Terminator(t)).into_iter().filter_map(|(s, _)| if let Succ::Region(i) = s { Some(i) } else { None }));
            }
        };
        enqueue(from, &mut work);
        while let Some(next) = work.pop() {
            if next == to {
                return true;
            }
            if visited[next] {
                continue;
            }
            visited[next] = true;
            enqueue(next, &mut work);
        }
        false
    }

    pub fn repetitive_region(&self, op: OpId, index: usize) -> bool {
        self.is_region_branch(op) && self.region_reachable(op, index, index)
    }

    pub fn mutually_exclusive(&self, a: OpId, b: OpId) -> bool {
        let mut at = self.parent_op(a);
        while let Some(br) = at {
            if !self.is_region_branch(br) {
                at = self.parent_op(br);
                continue;
            }
            if br == b || !self.is_ancestor(br, b) {
                at = self.parent_op(br);
                continue;
            }
            let region_of = |x: OpId| self[br].regions().iter().position(|r| self[*r].blocks.iter().any(|blk| self.ops_of_block_contain(*blk, x)));
            let (Some(ra), Some(rb)) = (region_of(a), region_of(b)) else { return false };
            return ra != rb && !self.region_reachable(br, ra, rb) && !self.region_reachable(br, rb, ra);
        }
        false
    }

    pub fn ops_of_block_contain(&self, block: BlockId, mut x: OpId) -> bool {
        loop {
            if self[x].parent == Some(block) {
                return true;
            }
            match self.parent_op(x) {
                Some(p) => x = p,
                None => return false,
            }
        }
    }

    /// The operands control passes from `point` of region branch op `op` to `succ`
    pub fn forwarded(&self, op: OpId, point: Point, succ: Succ) -> Vec<Operand> {
        match point {
            Point::Parent => match self.iface::<dyn RegionBranchOpInterface<'static, BodyCx>>(op) {
                Some(i) => {
                    let n = self[op].operands().len();
                    let values = i.get_entry_successor_operands(self, op, succ);
                    let start = (0..=n.saturating_sub(values.len())).find(|s| self[op].operands()[*s..].starts_with(&values)).unwrap_or(n);
                    (start..start + values.len()).map(|k| (op, k)).collect()
                }
                None => Vec::new(),
            },
            Point::Terminator(t) => match self.iface::<dyn RegionBranchTerminatorOpInterface<'static, BodyCx>>(t) {
                Some(i) => i.get_mutable_successor_operands(self, t, succ),
                None => Vec::new(),
            },
        }
    }

    pub fn branch_points(&self, op: OpId) -> Vec<Point> {
        let mut out = vec![Point::Parent];
        for r in &self[op].regions() {
            for b in &self[*r].blocks {
                if let Some(t) = self.last_op(*b)
                    && self.is_region_terminator(t)
                {
                    out.push(Point::Terminator(t));
                }
            }
        }
        out
    }

    pub fn operand_inputs(&self, op: OpId) -> Vec<(Operand, Vec<ValueId>)> {
        let mut out: Vec<(Operand, Vec<ValueId>)> = Vec::new();
        for p in self.branch_points(op) {
            for (s, inputs) in self.region_successors(op, p) {
                for (o, i) in self.forwarded(op, p, s).into_iter().zip(inputs) {
                    match out.iter_mut().find(|e| e.0 == o) {
                        Some(e) => e.1.push(i),
                        None => out.push((o, vec![i])),
                    }
                }
            }
        }
        out
    }

    pub fn input_operands(&self, op: OpId) -> Vec<(ValueId, Vec<Operand>)> {
        let mut out: Vec<(ValueId, Vec<Operand>)> = Vec::new();
        for (o, inputs) in self.operand_inputs(op) {
            for i in inputs {
                match out.iter_mut().find(|e| e.0 == i) {
                    Some(e) => e.1.push(o),
                    None => out.push((i, vec![o])),
                }
            }
        }
        out
    }

    pub fn erase_operands(&mut self, op: OpId, which: &[usize]) {
        let kept: crate::Ids<_> = self[op].operands().iter().enumerate().filter(|(i, _)| !which.contains(i)).map(|(_, v)| *v).collect();
        self.set_operands(op, kept);
    }
}

