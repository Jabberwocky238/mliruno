//! A dense, read-only numbering of an op and what it holds, for writers that encode by place (a
//! bytecode's value numbers, a SPIR-V id per value): its own ids, `0..count`, apart from the
//! [`Ir`](crate::Ir)'s.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::vec::Vec;
use core::ops::Range;

use crate::{Attribute, Error, Ir, NamedAttr, Operation, Str, Type};

/// An op of an `Index`, by its place in the walk
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OpId(pub u32);

/// An SSA value of an `Index`: an op's result or a block's argument
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ValueId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegionId(pub u32);

pub struct OpNode<'o, 'a> {
    pub op: &'o Operation<'a>,
    pub name: &'o str,
    pub operands: Vec<ValueId>,
    pub results: Vec<ValueId>,
    pub successors: Vec<BlockId>,
    pub regions: Vec<RegionId>,
    pub parent: Option<BlockId>,
    attrs: Vec<NamedAttr<'a>>,
}

impl<'a> OpNode<'_, 'a> {
    /// A property or attribute
    pub fn get(&self, name: &str) -> Option<&Attribute<'a>> {
        self.attrs.iter().find(|a| a.name == name).map(|a| a.value.as_ref().unwrap_or(&Attribute::Unit))
    }

    /// Properties and attributes together, by name
    pub fn all_attrs(&self) -> Vec<NamedAttr<'a>> {
        self.attrs.clone()
    }
}

pub struct ValueNode<'a> {
    pub ty: Type<'a>,
    /// A block argument's location
    pub loc: Option<Str<'a>>,
}

pub struct BlockEntry {
    pub args: Vec<ValueId>,
    pub ops: Vec<OpId>,
    pub parent: Option<RegionId>,
}

pub struct RegionNode {
    pub blocks: Vec<BlockId>,
    pub parent: OpId,
}

/// A read-only index over an op and the [`Ir`] it points into: every op, value, block and region
/// numbered densely, in walk order.
pub struct Index<'o, 'a> {
    ops: Vec<OpNode<'o, 'a>>,
    values: Vec<ValueNode<'a>>,
    blocks: Vec<BlockEntry>,
    regions: Vec<RegionNode>,
    pub root: OpId,
}

/// The dense ids given to the [`Ir`]'s values and blocks
#[derive(Default)]
struct Dense {
    values: BTreeMap<crate::ValueId, ValueId>,
    blocks: BTreeMap<crate::BlockId, BlockId>,
}

impl<'o, 'a> Index<'o, 'a> {
    const SEGMENTS: &'static str = "operandSegmentSizes";
    /// A switch's case operands, case by case, after its default's (`spirv.Switch`, `cf.switch`)
    const CASE_SEGMENTS: &'static str = "case_operand_segments";

    /// The index of `root`, an op whose regions are `ir`'s
    pub fn new(ir: &'o Ir<'a>, root: &'o Operation<'a>) -> Result<Self, Error> {
        if let Some(e) = ir.problems.first() {
            return Err(e.clone());
        }
        let mut index = Index { ops: Vec::new(), values: Vec::new(), blocks: Vec::new(), regions: Vec::new(), root: OpId(0) };
        let mut dense = Dense::default();
        index.root = index.declare(ir, root, None, &mut dense)?;
        for k in 0..index.ops.len() {
            let o = index.ops[k].op;
            let value = |v: &crate::ValueId| dense.values.get(v).copied().ok_or_else(|| Error(format!("{}: use of undefined value {}", o.name, ir.names.print(*v))));
            let block = |b: &crate::BlockId| dense.blocks.get(b).copied().ok_or_else(|| Error(format!("{}: reference to a block of no region", o.name)));
            index.ops[k].operands = o.operands.iter().map(value).collect::<Result<_, _>>()?;
            index.ops[k].successors = o.successors.iter().map(block).collect::<Result<_, _>>()?;
        }
        Ok(index)
    }

    fn value(&mut self, ty: Type<'a>, loc: Option<Str<'a>>) -> ValueId {
        self.values.push(ValueNode { ty, loc });
        ValueId(self.values.len() as u32 - 1)
    }

    /// Numbers `op`, its results and (depth first) its regions' blocks and ops
    fn declare(&mut self, ir: &'o Ir<'a>, op: &'o Operation<'a>, parent: Option<BlockId>, dense: &mut Dense) -> Result<OpId, Error> {
        if op.results.len() != op.ty.results.len() {
            return Err(Error(format!("{}: {} results, {} result types", op.name, op.results.len(), op.ty.results.len())));
        }
        let mut results = Vec::with_capacity(op.results.len());
        for (r, t) in op.results.iter().zip(&op.ty.results) {
            let v = self.value(t.clone(), None);
            dense.values.insert(*r, v);
            results.push(v);
        }
        let mut attrs: Vec<NamedAttr<'a>> = match &op.properties {
            Some(Attribute::Dict(p)) => p.clone(),
            _ => Vec::new(),
        };
        attrs.extend(op.attributes.iter().cloned());
        attrs.sort_by(|a, b| a.name.cmp(&b.name));
        self.ops.push(OpNode { op, name: &op.name, operands: Vec::new(), results, successors: Vec::new(), regions: Vec::new(), parent, attrs });
        let id = OpId(self.ops.len() as u32 - 1);
        for r in &op.regions {
            self.regions.push(RegionNode { blocks: Vec::new(), parent: id });
            let region = RegionId(self.regions.len() as u32 - 1);
            self.ops[id.0 as usize].regions.push(region);
            for b in ir.blocks(*r) {
                let node = ir.node(*b);
                let args = node.args.iter().map(|a| {
                    let v = self.value(a.ty.clone(), a.loc.clone());
                    dense.values.insert(a.value, v);
                    v
                }).collect();
                self.blocks.push(BlockEntry { args, ops: Vec::new(), parent: Some(region) });
                let block = BlockId(self.blocks.len() as u32 - 1);
                dense.blocks.insert(*b, block);
                self.regions[region.0 as usize].blocks.push(block);
                for o in &node.ops {
                    let at = self.declare(ir, o, Some(block), dense)?;
                    self.blocks[block.0 as usize].ops.push(at);
                }
            }
        }
        Ok(id)
    }

    /// How many ops, values, blocks and regions there are; each id is below its count
    pub fn counts(&self) -> (usize, usize, usize, usize) {
        (self.ops.len(), self.values.len(), self.blocks.len(), self.regions.len())
    }

    pub fn block_ops(&self, b: BlockId) -> Vec<OpId> {
        self[b].ops.clone()
    }

    pub fn first_op(&self, b: BlockId) -> Option<OpId> {
        self[b].ops.first().copied()
    }

    pub fn last_op(&self, b: BlockId) -> Option<OpId> {
        self[b].ops.last().copied()
    }

    /// The first block of `op`'s first region
    pub fn top_block(&self, op: OpId) -> BlockId {
        self[self[op].regions[0]].blocks[0]
    }

    pub fn segments(&self, op: OpId, name: &str) -> Option<Vec<usize>> {
        match self[op].get(name)? {
            Attribute::DenseArray { values, .. } => Some(values.iter().map(|v| v.parse().unwrap_or(0)).collect()),
            _ => None,
        }
    }

    /// The operands `op` forwards to its `i`th successor: all of them; with operand segments, the
    /// `i`th group after the groups that go to no successor; for a switch, the default's group
    /// first and then the cases' group cut by `case_operand_segments`
    pub fn successor_operands(&self, op: OpId, i: usize) -> Option<Range<usize>> {
        let n = self[op].successors.len();
        if let (Some(sizes), Some(cases)) = (self.segments(op, Self::SEGMENTS), self.segments(op, Self::CASE_SEGMENTS)) {
            let [lead @ .., default, all] = &sizes[..] else { return None };
            let (default, all) = (*default, *all);
            let start: usize = lead.iter().sum();
            if i == 0 {
                return Some(start..start + default);
            }
            let first = start + default + cases[..i - 1].iter().sum::<usize>();
            let len = *cases.get(i - 1)?;
            return (cases.iter().sum::<usize>() == all).then_some(first..first + len);
        }
        match self.segments(op, Self::SEGMENTS) {
            None => (n == 1 && i == 0).then(|| 0..self[op].operands.len()),
            Some(sizes) => {
                let g = sizes.len().checked_sub(n)? + i;
                let start: usize = sizes[..g].iter().sum();
                Some(start..start + *sizes.get(g)?)
            }
        }
    }
}

impl<'o, 'a> core::ops::Index<OpId> for Index<'o, 'a> {
    type Output = OpNode<'o, 'a>;

    fn index(&self, i: OpId) -> &OpNode<'o, 'a> {
        &self.ops[i.0 as usize]
    }
}

impl<'a> core::ops::Index<ValueId> for Index<'_, 'a> {
    type Output = ValueNode<'a>;

    fn index(&self, i: ValueId) -> &ValueNode<'a> {
        &self.values[i.0 as usize]
    }
}

impl core::ops::Index<BlockId> for Index<'_, '_> {
    type Output = BlockEntry;

    fn index(&self, i: BlockId) -> &BlockEntry {
        &self.blocks[i.0 as usize]
    }
}

impl core::ops::Index<RegionId> for Index<'_, '_> {
    type Output = RegionNode;

    fn index(&self, i: RegionId) -> &RegionNode {
        &self.regions[i.0 as usize]
    }
}
