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
pub struct DenseOpId(pub u32);

/// An SSA value of an `Index`: an op's result or a block's argument
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DenseValueId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DenseBlockId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DenseRegionId(pub u32);

pub struct DenseOp<'o, 'a> {
    pub op: &'o Operation<'a>,
    pub name: &'o str,
    pub operands: Vec<DenseValueId>,
    pub results: Vec<DenseValueId>,
    pub successors: Vec<DenseBlockId>,
    pub regions: Vec<DenseRegionId>,
    pub parent: Option<DenseBlockId>,
    attrs: Vec<NamedAttr<'a>>,
}

impl<'a> DenseOp<'_, 'a> {
    /// A property or attribute
    pub fn get(&self, name: &str) -> Option<&Attribute<'a>> {
        self.attrs.iter().find(|a| a.name == name).map(|a| a.value.as_ref().unwrap_or(&Attribute::Unit))
    }

    /// Properties and attributes together, by name
    pub fn all_attrs(&self) -> Vec<NamedAttr<'a>> {
        self.attrs.clone()
    }
}

pub struct DenseValue<'a> {
    pub ty: Type<'a>,
    /// A block argument's location
    pub loc: Option<Str<'a>>,
}

pub struct DenseBlock {
    pub args: Vec<DenseValueId>,
    pub ops: Vec<DenseOpId>,
    pub parent: Option<DenseRegionId>,
}

pub struct DenseRegion {
    pub blocks: Vec<DenseBlockId>,
    pub parent: DenseOpId,
}

/// A read-only index over an op and the [`Ir`] it points into: every op, value, block and region
/// numbered densely, in walk order.
pub struct Index<'o, 'a> {
    ops: Vec<DenseOp<'o, 'a>>,
    values: Vec<DenseValue<'a>>,
    blocks: Vec<DenseBlock>,
    regions: Vec<DenseRegion>,
    pub root: DenseOpId,
}

/// The dense ids given to the [`Ir`]'s values and blocks
#[derive(Default)]
struct Dense {
    values: BTreeMap<crate::ValueId, DenseValueId>,
    blocks: BTreeMap<crate::BlockId, DenseBlockId>,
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
        let mut index = Index { ops: Vec::new(), values: Vec::new(), blocks: Vec::new(), regions: Vec::new(), root: DenseOpId(0) };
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

    fn value(&mut self, ty: Type<'a>, loc: Option<Str<'a>>) -> DenseValueId {
        self.values.push(DenseValue { ty, loc });
        DenseValueId(self.values.len() as u32 - 1)
    }

    /// Numbers `op`, its results and (depth first) its regions' blocks and ops
    fn declare(&mut self, ir: &'o Ir<'a>, op: &'o Operation<'a>, parent: Option<DenseBlockId>, dense: &mut Dense) -> Result<DenseOpId, Error> {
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
        self.ops.push(DenseOp { op, name: &op.name, operands: Vec::new(), results, successors: Vec::new(), regions: Vec::new(), parent, attrs });
        let id = DenseOpId(self.ops.len() as u32 - 1);
        for r in &op.regions {
            self.regions.push(DenseRegion { blocks: Vec::new(), parent: id });
            let region = DenseRegionId(self.regions.len() as u32 - 1);
            self.ops[id.0 as usize].regions.push(region);
            for b in ir.blocks(*r) {
                let node = ir.node(*b);
                let args = node.args.iter().map(|a| {
                    let v = self.value(a.ty.clone(), a.loc.clone());
                    dense.values.insert(a.value, v);
                    v
                }).collect();
                self.blocks.push(DenseBlock { args, ops: Vec::new(), parent: Some(region) });
                let block = DenseBlockId(self.blocks.len() as u32 - 1);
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

    pub fn block_ops(&self, b: DenseBlockId) -> Vec<DenseOpId> {
        self[b].ops.clone()
    }

    pub fn first_op(&self, b: DenseBlockId) -> Option<DenseOpId> {
        self[b].ops.first().copied()
    }

    pub fn last_op(&self, b: DenseBlockId) -> Option<DenseOpId> {
        self[b].ops.last().copied()
    }

    /// The first block of `op`'s first region
    pub fn top_block(&self, op: DenseOpId) -> DenseBlockId {
        self[self[op].regions[0]].blocks[0]
    }

    pub fn segments(&self, op: DenseOpId, name: &str) -> Option<Vec<usize>> {
        match self[op].get(name)? {
            Attribute::DenseArray { values, .. } => Some(values.iter().map(|v| v.parse().unwrap_or(0)).collect()),
            _ => None,
        }
    }

    /// The operands `op` forwards to its `i`th successor: all of them; with operand segments, the
    /// `i`th group after the groups that go to no successor; for a switch, the default's group
    /// first and then the cases' group cut by `case_operand_segments`
    pub fn successor_operands(&self, op: DenseOpId, i: usize) -> Option<Range<usize>> {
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

impl<'o, 'a> core::ops::Index<DenseOpId> for Index<'o, 'a> {
    type Output = DenseOp<'o, 'a>;

    fn index(&self, i: DenseOpId) -> &DenseOp<'o, 'a> {
        &self.ops[i.0 as usize]
    }
}

impl<'a> core::ops::Index<DenseValueId> for Index<'_, 'a> {
    type Output = DenseValue<'a>;

    fn index(&self, i: DenseValueId) -> &DenseValue<'a> {
        &self.values[i.0 as usize]
    }
}

impl core::ops::Index<DenseBlockId> for Index<'_, '_> {
    type Output = DenseBlock;

    fn index(&self, i: DenseBlockId) -> &DenseBlock {
        &self.blocks[i.0 as usize]
    }
}

impl core::ops::Index<DenseRegionId> for Index<'_, '_> {
    type Output = DenseRegion;

    fn index(&self, i: DenseRegionId) -> &DenseRegion {
        &self.regions[i.0 as usize]
    }
}
