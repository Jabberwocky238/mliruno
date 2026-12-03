use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlirformat::{gpu, Attribute, FunctionType, Type};

use crate::{Body, Mapping, OpData, OpId, RegionId, ValueId};
use mlirformat::{arith, memref};

const ASYNC: (usize, usize) = (0, 1);
const GRID: (usize, usize) = (1, 3);
const BLOCK: (usize, usize) = (4, 3);
const CLUSTER: (usize, usize) = (7, 3);
const SHMEM: (usize, usize) = (10, 1);

impl<'a> Body<'a> {
    fn region_within(&self, mut r: RegionId, of: RegionId) -> bool {
        loop {
            if r == of {
                return true;
            }
            match self[self[r].parent].parent.and_then(|b| self[b].parent) {
                Some(up) => r = up,
                None => return false,
            }
        }
    }

    pub fn used_values_defined_above(&self, region: RegionId) -> Vec<ValueId> {
        let mut out = Vec::new();
        for b in &self[region].blocks {
            for o in &self.block_ops(*b) {
                self.walk_post(*o, &mut |op| {
                    for v in &self[op].operands() {
                        let inside = self.value_block(*v).and_then(|b| self[b].parent).is_some_and(|r| self.region_within(r, region));
                        if !inside && !out.contains(v) {
                            out.push(*v);
                        }
                    }
                });
            }
        }
        out
    }

    /// The operands of `gpu.launch` `launch` in a group: its async dependencies, grid, block or
    /// cluster sizes, or dynamic shared memory size
    fn launch_group(&self, launch: OpId, (first, _): (usize, usize)) -> Vec<ValueId> {
        let l = self[launch].typed::<mlirformat::gpu_hand::LaunchOp>().expect("a gpu.launch");
        match first {
            0 => l.async_dependencies.clone(),
            1 => vec![l.grid_size_x, l.grid_size_y, l.grid_size_z],
            4 => vec![l.block_size_x, l.block_size_y, l.block_size_z],
            7 => [&l.cluster_size_x[..], &l.cluster_size_y, &l.cluster_size_z].concat(),
            _ => l.dynamic_shared_memory_size.clone(),
        }
    }

    fn index_computation(&self, op: OpId) -> bool {
        self.constant_value(op).is_some() || (self[op].is::<memref::DimOp>() || self[op].is::<arith::Select>() || self[op].is::<arith::CmpI>())
    }

    fn beneficiary(&self, op: OpId, deps: &[ValueId], sunk: &mut Vec<OpId>, available: &mut Vec<ValueId>) -> bool {
        if sunk.contains(&op) {
            return true;
        }
        if !self.index_computation(op) {
            return false;
        }
        for v in self[op].operands() {
            if available.contains(&v) {
                continue;
            }
            let ok = self.def_op(v).is_some_and(|d| self.beneficiary(d, deps, sunk, available));
            if !ok && !deps.contains(&v) {
                return false;
            }
        }
        sunk.push(op);
        available.extend(self[op].results.iter().copied());
        true
    }

    pub(crate) fn sink_into_launch(&mut self, launch: OpId) {
        let region = self[launch].regions()[0];
        let candidates = self.used_values_defined_above(region);
        let (mut sunk, mut available) = (Vec::new(), Vec::new());
        for v in &candidates {
            if let Some(d) = self.def_op(*v) {
                self.beneficiary(d, &candidates, &mut sunk, &mut available);
            }
        }
        let entry = self[region].blocks[0];
        let first = self.first_op(entry);
        let mut map = Mapping::default();
        for op in sunk {
            let c = self.clone_op(op, &mut map);
            match first {
                Some(f) => self.insert_before(c, f),
                None => self.insert(c, entry, None),
            }
            for (from, to) in self[op].results.clone().into_iter().zip(self[c].results.clone()) {
                for u in self[from].uses.clone() {
                    if self[u.op].parent.and_then(|b| self[b].parent).is_some_and(|r| self.region_within(r, region)) {
                        self.set_operand(u.op, u.index as usize, to);
                    }
                }
            }
        }
    }

    fn constant_dims(&self, vals: &[ValueId]) -> Option<Attribute<'a>> {
        let ints = vals.iter().map(|v| self.int_constant(*v).filter(|i| (0..=i128::from(u32::MAX)).contains(i)).map(|i| i as u32 as i32)).collect::<Option<Vec<_>>>()?;
        (ints.len() == 3).then(|| Attribute::dense_i32(&ints))
    }

    fn index_ops(&mut self, block: crate::BlockId, cluster: bool) -> Vec<ValueId> {
        let mut kinds = vec!["gpu.block_id", "gpu.thread_id", "gpu.grid_dim", "gpu.block_dim"];
        if cluster {
            kinds.extend(["gpu.cluster_id", "gpu.cluster_dim"]);
        }
        let mut out = Vec::new();
        for (i, k) in kinds.iter().flat_map(|k| ["x", "y", "z"].map(|d| (*k, d))).enumerate() {
            let o = self.create(OpData::build(k.0).with("dimension", Attribute::dialect_with("gpu", format_args!("dim {}", k.1))), &[Type::Index]);
            self.insert(o, block, Some(i));
            out.push(self[o].results[0]);
        }
        out
    }

    pub(crate) fn outline_kernel(&mut self, launch: OpId, name: &str) -> (OpId, Vec<ValueId>) {
        let region = self[launch].regions()[0];
        let operands = self.used_values_defined_above(region);
        let cluster = !self.launch_group(launch, CLUSTER).is_empty();
        let entry = self[region].blocks[0];
        let args = self[entry].args.clone();
        let fixed = if cluster { 18 } else { 12 };
        let workgroup = self[launch].get("workgroup_attributions").and_then(|a| mlirformat::Const::try_from(&a).ok()?.as_int()).map_or(0, |i| i.signed() as usize);
        let attributions = &args[fixed..];
        let inputs = self.types(&operands);
        let mut data = OpData::build("gpu.func").with("function_type", Attribute::Type(Type::Function(alloc::boxed::Box::new(FunctionType { inputs: inputs.clone(), results: Vec::new() }))));
        if let Some(b) = self.constant_dims(&self.launch_group(launch, BLOCK)) {
            data.set("known_block_size", b);
        }
        if let Some(g) = self.constant_dims(&self.launch_group(launch, GRID)) {
            data.set("known_grid_size", g);
        }
        if cluster && let Some(c) = self.constant_dims(&self.launch_group(launch, CLUSTER)) {
            data.set("known_cluster_size", c);
        }
        data.set("kernel", Attribute::Unit);
        data.set("sym_name", Attribute::str(name));
        data.set("workgroup_attributions", Attribute::i64(workgroup as i64));
        data.loc = self[launch].loc();
        let func = self.create(data, &[]);
        let body = self.add_region(func);
        let block_args: Vec<_> = inputs.into_iter().chain(self.types(attributions)).map(|t| (t, None)).collect();
        let fentry = self.add_block(body, &block_args);
        let mut map = Mapping::default();
        for (a, v) in args.iter().zip(self.index_ops(fentry, cluster)) {
            map.map(*a, v);
        }
        let fargs = self[fentry].args.clone();
        for (a, f) in attributions.iter().zip(&fargs[operands.len()..]) {
            map.map(*a, *f);
        }
        for (v, f) in operands.iter().zip(&fargs) {
            map.map(*v, *f);
        }
        let cloned = self.clone_region_into(region, body, None, &mut map);
        for b in &cloned {
            let Some(t) = self.last_op(*b) else { continue };
            if self[t].is::<gpu::TerminatorOp>() {
                let mut ret = OpData::build("gpu.return");
                ret.loc = self[t].loc();
                let r = self.create(ret, &[]);
                self.insert_before(r, t);
                self.erase(t);
            }
        }
        let centry = cloned[0];
        self.splice(centry, None, fentry, None);
        self[body].blocks.retain(|b| *b != centry);
        (func, operands)
    }

    pub fn unique_symbol(&self, table: OpId, name: &str, taken: Option<OpId>) -> String {
        if self.lookup(table, name).is_none_or(|o| Some(o) == taken) {
            return String::from(name);
        }
        (0..).map(|i| format!("{name}_{i}")).find(|n| self.lookup(table, n).is_none()).expect("a free name")
    }

    pub(crate) fn launch_func(&mut self, launch: OpId, module: &str, func: &str, operands: &[ValueId]) {
        let g = |i| self.launch_group(launch, i);
        let groups = [g(ASYNC), g(GRID), g(BLOCK), g(CLUSTER), g(SHMEM)];
        let mut ops = Vec::new();
        let mut sizes = vec![groups[0].len()];
        ops.extend(groups[0].iter().copied());
        for grp in &groups[1..4] {
            for v in grp.iter().copied().map(Some).chain(core::iter::repeat(None)).take(3) {
                sizes.push(usize::from(v.is_some()));
                ops.extend(v);
            }
        }
        sizes.push(groups[4].len());
        ops.extend(groups[4].iter().copied());
        sizes.extend([operands.len(), 0]);
        ops.extend(operands.iter().copied());
        let seg: Vec<i32> = sizes.iter().map(|n| *n as i32).collect();
        let mut data = OpData::build("gpu.launch_func").operands(&ops).with("kernel", Attribute::SymbolRef(vec![String::from(module).into(), String::from(func).into()])).with("operandSegmentSizes", Attribute::dense_i32(&seg));
        data.loc = self[launch].loc();
        if self[launch].get("cooperative").is_some() {
            data.set("cooperative", Attribute::Unit);
        }
        let types = self.types(&self[launch].results);
        let lf = self.create(data, &types);
        self.insert_before(lf, launch);
        for (a, b) in self[launch].results.clone().into_iter().zip(self[lf].results.clone()) {
            self.replace_all_uses(a, b);
        }
        self.erase(launch);
    }
}
