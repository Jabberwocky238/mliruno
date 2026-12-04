use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::gpu_hand;

use mlirformat::{gpu, Attribute, FunctionType, Type};

use crate::{Body, Mapping, OpId, RegionId, ValueId};
use mlirformat::{arith, memref};

/// A group of a `gpu.launch`'s sizes
#[derive(Clone, Copy)]
enum Sizes {
    Grid,
    Block,
    Cluster,
}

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

    /// The sizes of `gpu.launch` `launch` in a group
    fn launch_group(&self, launch: OpId, group: Sizes) -> Vec<ValueId> {
        let l = self[launch].typed::<mlirformat::gpu_hand::LaunchOp>().expect("a gpu.launch");
        match group {
            Sizes::Grid => vec![l.grid_size_x, l.grid_size_y, l.grid_size_z],
            Sizes::Block => vec![l.block_size_x, l.block_size_y, l.block_size_z],
            Sizes::Cluster => [&l.cluster_size_x[..], &l.cluster_size_y, &l.cluster_size_z].concat(),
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
        type Make<'a> = fn(Attribute<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>;
        let mut kinds: Vec<Make<'a>> = vec![
            |d| alloc::boxed::Box::new(gpu::BlockIdOp { dimension: d, result: Type::Index, ..Default::default() }),
            |d| alloc::boxed::Box::new(gpu::ThreadIdOp { dimension: d, result: Type::Index, ..Default::default() }),
            |d| alloc::boxed::Box::new(gpu::GridDimOp { dimension: d, result: Type::Index, ..Default::default() }),
            |d| alloc::boxed::Box::new(gpu::BlockDimOp { dimension: d, result: Type::Index, ..Default::default() }),
        ];
        if cluster {
            kinds.push(|d| alloc::boxed::Box::new(gpu::ClusterIdOp { dimension: d, result: Type::Index, ..Default::default() }));
            kinds.push(|d| alloc::boxed::Box::new(gpu::ClusterDimOp { dimension: d, result: Type::Index, ..Default::default() }));
        }
        let mut out = Vec::new();
        for (i, (make, d)) in kinds.iter().flat_map(|k| ["x", "y", "z"].map(|d| (*k, d))).enumerate() {
            let o = self.create_op(make(Attribute::dialect_with("gpu", format_args!("dim {d}"))));
            self.insert(o, block, Some(i));
            out.push(self[o].results[0]);
        }
        out
    }

    pub(crate) fn outline_kernel(&mut self, launch: OpId, name: &str) -> (OpId, Vec<ValueId>) {
        let region = self[launch].regions()[0];
        let operands = self.used_values_defined_above(region);
        let cluster = !self.launch_group(launch, Sizes::Cluster).is_empty();
        let entry = self[region].blocks[0];
        let args = self[entry].args.clone();
        let fixed = if cluster { 18 } else { 12 };
        let workgroup = self[launch].get("workgroup_attributions").and_then(|a| mlirformat::Const::try_from(&a).ok()?.as_int()).map_or(0, |i| i.signed() as usize);
        let attributions = &args[fixed..];
        let inputs = self.types(&operands);
        let function_type = Type::Function(alloc::boxed::Box::new(FunctionType { inputs: inputs.clone(), results: Vec::new() }));
        let known_block = self.constant_dims(&self.launch_group(launch, Sizes::Block));
        let known_grid = self.constant_dims(&self.launch_group(launch, Sizes::Grid));
        let known_cluster = if cluster { self.constant_dims(&self.launch_group(launch, Sizes::Cluster)) } else { None };
        let body = self.new_region();
        let func = self.emit(gpu_hand::Func { function_type, known_block_size: known_block, known_grid_size: known_grid, known_cluster_size: known_cluster, workgroup_attributions: Some(Attribute::i64(workgroup as i64)), kernel: true, body, ..Default::default() });
        self[func].set("sym_name", Attribute::str(name));
        let loc = self[launch].loc();
        self[func].set_loc(loc);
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
                let loc = self[t].loc();
                let r = self.emit(gpu::ReturnOp { ..Default::default() });
                self[r].set_loc(loc);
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
        let l = self[launch].typed::<gpu_hand::LaunchOp>().expect("a gpu.launch").clone();
        let kernel = Attribute::SymbolRef(vec![String::from(module).into(), String::from(func).into()]);
        let tys = |v: &[ValueId]| alloc::vec![l.index_ty.clone(); v.len()];
        let (cx, cy, cz) = (tys(&l.cluster_size_x), tys(&l.cluster_size_y), tys(&l.cluster_size_z));
        let ot = self.types(operands);
        let launch_func = gpu_hand::LaunchFunc { async_dependencies: l.async_dependencies.clone(), grid_size_x: l.grid_size_x, grid_size_y: l.grid_size_y, grid_size_z: l.grid_size_z, block_size_x: l.block_size_x, block_size_y: l.block_size_y, block_size_z: l.block_size_z, cluster_size_x: l.cluster_size_x.clone(), cluster_size_y: l.cluster_size_y.clone(), cluster_size_z: l.cluster_size_z.clone(), dynamic_shared_memory_size: l.dynamic_shared_memory_size.clone(), kernel_operands: operands.to_vec(), kernel, cooperative: l.cooperative, async_dependencies_ty: l.async_dependencies_ty.clone(), grid_size_x_ty: l.index_ty.clone(), cluster_size_x_ty: cx, cluster_size_y_ty: cy, cluster_size_z_ty: cz, dynamic_shared_memory_size_ty: l.i32_ty.clone(), kernel_operands_ty: ot, async_token: l.async_token.clone(), ..Default::default() };
        let loc = self[launch].loc();
        let lf = self.emit(launch_func);
        self[lf].set_loc(loc);
        self.insert_before(lf, launch);
        for (a, b) in self[launch].results.clone().into_iter().zip(self[lf].results.clone()) {
            self.replace_all_uses(a, b);
        }
        self.erase(launch);
    }
}
