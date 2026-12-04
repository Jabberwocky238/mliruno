use alloc::format;

use alloc::vec::Vec;

use mlirformat::gpu::{BlockDimOp, BlockIdOp, ClusterBlockIdOp, ClusterDimBlocksOp, ClusterDimOp, ClusterIdOp, Func, GlobalIdOp, GridDimOp, LaneIdOp, LaunchOp, NumSubgroupsOp, SubgroupBroadcastOp, SubgroupIdOp, SubgroupSizeOp, ThreadIdOp};
use mlirformat::interfaces::infer_int_range_interface::InferIntRangeInterface;
use mlirformat::interfaces::types::ConstantIntRanges;
use mlirformat::Trait;
use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::side_effect_interfaces::ConditionallySpeculatable;
use mlirformat::interfaces::types::Speculatability;
use mlirformat::interfaces::Implementations;
use mlirformat::{Attribute, Op};

use crate::{asm_result_names_only, int_range_from_known, Body, BodyCx, Dialect, DialectInliner, InlineAll, OpId, Ranges, ValueId};

pub struct GpuDialect;

impl Dialect for GpuDialect {
    fn namespace(&self) -> &str {
        "gpu"
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, BlockDimOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, BlockIdOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ClusterBlockIdOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ClusterDimOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ClusterDimBlocksOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ClusterIdOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, GlobalIdOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, GridDimOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ThreadIdOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, SubgroupBroadcastOp: ConditionallySpeculatable, InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, BlockDimOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, BlockIdOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, ClusterBlockIdOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, ClusterDimOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, ClusterDimBlocksOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, ClusterIdOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, GlobalIdOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, GridDimOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, ThreadIdOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, LaneIdOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, SubgroupIdOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, NumSubgroupsOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, SubgroupSizeOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, LaunchOp: InferIntRangeInterface);
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: false, regions: false })
    }
}

/// Names the result of an index op `gpu.<op> <dim>` `<op>_<dim>` (`thread_id_x`)
fn dim_name(o: &dyn Op<'_>, dimension: &Attribute<'_>, result: ValueId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
    let dim = format!("{dimension}");
    let dim = dim.trim_end_matches('>').rsplit([' ', '<']).next().unwrap_or_default();
    let name = o.name();
    let op = name.strip_prefix("gpu.").unwrap_or(&name);
    set_name_fn(result, &format!("{op}_{dim}"));
}

macro_rules! dim_ops {
    ($($op:ident),+) => {$(
        impl<'a> OpAsmOpInterface<'a, BodyCx> for $op<'a> {
            fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
                dim_name(self, &self.dimension, b[op].results[0], set_name_fn);
            }

            asm_result_names_only!();
        }
    )+};
}

dim_ops!(BlockDimOp, BlockIdOp, ClusterBlockIdOp, ClusterDimOp, ClusterDimBlocksOp, ClusterIdOp, GlobalIdOp, GridDimOp, ThreadIdOp);

impl<'a> ConditionallySpeculatable<'a, BodyCx> for SubgroupBroadcastOp<'a> {
    fn get_speculatability(&self, _: &Body<'a>, _: OpId) -> Speculatability {
        let specific_lane = matches!(&self.broadcast_type, Attribute::Extended { ext, .. } if ext.body.as_deref().is_some_and(|s| s.contains("specific_lane")));
        if specific_lane { Speculatability::Speculatable } else { Speculatability::NotSpeculatable }
    }
}

/// The bounds GPU's InferIntRangeInterfaceImpls.cpp knows: every known GPU's grids and blocks are
/// below 2^32 along each dimension, its clusters at most 16 blocks, its subgroups at most 128
/// lanes
struct Launch;

/// Which of a launch's sizes (`LaunchDims`)
#[derive(Clone, Copy)]
enum Dims {
    Block,
    Grid,
    Cluster,
}

impl Launch {
    const MAX_DIM: u64 = u32::MAX as u64;
    const MAX_CLUSTER_DIM: u64 = 16;
    const MAX_SUBGROUP_SIZE: u64 = 128;

    /// 0, 1 or 2 of `#gpu<dim x>`, `y` or `z`
    fn dim(a: &Attribute<'_>) -> usize {
        let s = format!("{a}");
        match s.trim_end_matches('>').chars().last() {
            Some('y') => 1,
            Some('z') => 2,
            _ => 0,
        }
    }

    fn bound(a: &Option<Attribute<'_>>) -> Option<u64> {
        let a = a.as_ref()?;
        mlirformat::Const::try_from(a).ok()?.as_int().map(|i| i.unsigned() as u64)
    }

    /// The `dim`th of an `array<i32: ...>`
    fn nth(a: Option<&Attribute<'_>>, dim: usize) -> Option<u64> {
        match a? {
            Attribute::DenseArray { values, .. } => values.get(dim)?.parse::<i64>().ok().map(|v| v as u64),
            _ => None,
        }
    }

    /// The size `dims` of `dim` an op is in, where known (`getKnownLaunchDim`): a constant of
    /// the `gpu.launch` it is in, the known size of its `gpu.func`, the `gpu.known_*_size` of its
    /// function
    fn known(b: &Body<'_>, op: OpId, dims: Dims, dim: usize) -> Option<u64> {
        let ancestors = || core::iter::successors(b.parent_op(op), |p| b.parent_op(*p));
        if let Some(l) = ancestors().find_map(|p| b[p].typed::<LaunchOp>()) {
            let sizes: [Option<ValueId>; 3] = match dims {
                Dims::Block => [Some(l.block_size_x), Some(l.block_size_y), Some(l.block_size_z)],
                Dims::Grid => [Some(l.grid_size_x), Some(l.grid_size_y), Some(l.grid_size_z)],
                Dims::Cluster => [l.cluster_size_x.first().copied(), l.cluster_size_y.first().copied(), l.cluster_size_z.first().copied()],
            };
            if let Some(c) = sizes[dim].and_then(|v| b.const_int(v)) {
                return Some(c.unsigned() as u64);
            }
        }
        if let Some(f) = ancestors().find_map(|p| b[p].typed::<Func>()) {
            let known = match dims {
                Dims::Block => &f.known_block_size,
                Dims::Grid => &f.known_grid_size,
                Dims::Cluster => &f.known_cluster_size,
            };
            if let Some(k) = Self::nth(known.as_ref(), dim) {
                return Some(k);
            }
        }
        let func = ancestors().find(|p| b.has(*p, Trait::FunctionOpInterface))?;
        let name = match dims {
            Dims::Block => "gpu.known_block_size",
            Dims::Grid => "gpu.known_grid_size",
            Dims::Cluster => "gpu.known_cluster_size",
        };
        let attrs = b.discardable(func);
        Self::nth(attrs.iter().find(|a| a.name == name).and_then(|a| a.value.as_ref()), dim)
    }

    /// `[1, max]`, the size known where it is
    fn size(b: &Body<'_>, op: OpId, dims: Dims, dim: usize, upper: &Option<Attribute<'_>>, max: u64) -> ConstantIntRanges {
        if let Some(k) = Self::known(b, op, dims, dim) {
            return Ranges::index(k, k);
        }
        Ranges::index(1, Self::bound(upper).unwrap_or(max))
    }

    /// `[0, max - 1]`, `max` the size known where it is
    fn id(b: &Body<'_>, op: OpId, dims: Dims, dim: usize, upper: &Option<Attribute<'_>>, max: u64) -> ConstantIntRanges {
        let max = Self::bound(upper).or_else(|| Self::known(b, op, dims, dim)).unwrap_or(max);
        Ranges::index(0, max.wrapping_sub(1))
    }
}

macro_rules! launch_ranges {
    ($($op:ident => |$s:ident, $b:ident, $o:ident| $range:expr;)+) => {$(
        impl<'a> InferIntRangeInterface<'a, BodyCx> for $op<'a> {
            fn infer_result_ranges(&self, $b: &Body<'a>, $o: OpId, _: &[ConstantIntRanges], set: &mut dyn FnMut(ValueId, ConstantIntRanges)) {
                let $s = self;
                set($b[$o].results[0], $range);
            }

            int_range_from_known!();
        }
    )+};
}

launch_ranges! {
    BlockDimOp => |s, b, o| Launch::size(b, o, Dims::Block, Launch::dim(&s.dimension), &s.upper_bound, Launch::MAX_DIM);
    GridDimOp => |s, b, o| Launch::size(b, o, Dims::Grid, Launch::dim(&s.dimension), &s.upper_bound, Launch::MAX_DIM);
    ClusterDimBlocksOp => |s, b, o| Launch::size(b, o, Dims::Cluster, Launch::dim(&s.dimension), &s.upper_bound, Launch::MAX_CLUSTER_DIM);
    ClusterDimOp => |s, _b, _o| Ranges::index(1, Launch::bound(&s.upper_bound).unwrap_or(Launch::MAX_DIM));
    ThreadIdOp => |s, b, o| Launch::id(b, o, Dims::Block, Launch::dim(&s.dimension), &s.upper_bound, Launch::MAX_DIM);
    BlockIdOp => |s, b, o| Launch::id(b, o, Dims::Grid, Launch::dim(&s.dimension), &s.upper_bound, Launch::MAX_DIM);
    ClusterBlockIdOp => |s, b, o| Launch::id(b, o, Dims::Cluster, Launch::dim(&s.dimension), &s.upper_bound, Launch::MAX_CLUSTER_DIM);
    ClusterIdOp => |s, _b, _o| Ranges::index(0, Launch::bound(&s.upper_bound).unwrap_or(Launch::MAX_DIM).wrapping_sub(1));
    LaneIdOp => |s, _b, _o| Ranges::index(0, Launch::bound(&s.upper_bound).unwrap_or(Launch::MAX_SUBGROUP_SIZE).wrapping_sub(1));
    SubgroupIdOp => |s, _b, _o| Ranges::index(0, Launch::bound(&s.upper_bound).unwrap_or(Launch::MAX_DIM).wrapping_sub(1));
    NumSubgroupsOp => |s, _b, _o| Ranges::index(1, Launch::bound(&s.upper_bound).unwrap_or(Launch::MAX_DIM));
    SubgroupSizeOp => |s, _b, _o| Ranges::index(1, Launch::bound(&s.upper_bound).unwrap_or(Launch::MAX_SUBGROUP_SIZE));
    GlobalIdOp => |s, b, o| match Launch::bound(&s.upper_bound) {
        Some(u) => Ranges::index(0, u.wrapping_sub(1)),
        None => {
            let dim = Launch::dim(&s.dimension);
            let block = Launch::known(b, o, Dims::Block, dim).unwrap_or(Launch::MAX_DIM);
            let grid = Launch::known(b, o, Dims::Grid, dim).unwrap_or(Launch::MAX_DIM);
            Ranges::index(0, block.wrapping_mul(grid).wrapping_sub(1))
        }
    };
}

/// `gpu.subgroup_broadcast`: what it broadcasts
impl<'a> InferIntRangeInterface<'a, BodyCx> for SubgroupBroadcastOp<'a> {
    fn infer_result_ranges(&self, b: &Body<'a>, op: OpId, args: &[ConstantIntRanges], set: &mut dyn FnMut(ValueId, ConstantIntRanges)) {
        if let Some(r) = args.first() {
            set(b[op].results[0], r.clone());
        }
    }

    int_range_from_known!();
}

/// `gpu.launch`: each size of its body's what it is launched with, at least 1 and below 2^32,
/// each id below it
impl<'a> InferIntRangeInterface<'a, BodyCx> for LaunchOp<'a> {
    fn infer_result_ranges(&self, b: &Body<'a>, _: OpId, args: &[ConstantIntRanges], set: &mut dyn FnMut(ValueId, ConstantIntRanges)) {
        let Some(&entry) = b[self.body].blocks.first() else { return };
        let block_args: Vec<ValueId> = b[entry].args.to_vec();
        let args = args.get(self.async_dependencies.len()..).unwrap_or_default();
        let mut range = |arg: Option<&ConstantIntRanges>, size: usize, id: usize| {
            let (Some(arg), Some(&size), Some(&id)) = (arg, block_args.get(size), block_args.get(id)) else { return };
            if arg.umin.width != 64 {
                return;
            }
            let dims = Ranges::intersection(arg, &Ranges::index(1, Launch::MAX_DIM));
            let umax = dims.umax.unsigned() as u64;
            set(size, dims);
            set(id, Ranges::index(0, umax.wrapping_sub(1)));
        };
        // the entry's block ids, thread ids, grid sizes, block sizes, then cluster ids and sizes
        for k in 0..3 {
            range(args.get(k), 6 + k, k);
            range(args.get(3 + k), 9 + k, 3 + k);
        }
        if !self.cluster_size_x.is_empty() {
            for k in 0..3 {
                range(args.get(6 + k), 15 + k, 12 + k);
            }
        }
    }

    int_range_from_known!();
}
