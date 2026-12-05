//! What linalg's structured ops share for `IndexingMapOpInterface`: their indexing maps (the
//! named ops' from OpDSL as `_maps.rs` holds them, their symbols bound to the op's `strides` /
//! `dilations`; the rank-polymorphic ones identities; an explicit `indexing_maps` where the op
//! takes one) and what upstream derives from them

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{AffineExpr, AffineMap, Attribute, Dim, OpId, SSA};

use crate::Operand;

fn prop<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    crate::Registry::prop(ssa.op(op), name)
}

/// The maps of an `indexing_maps` array attribute
pub(super) fn maps_of(a: &Attribute<'_>) -> Option<Vec<AffineMap>> {
    let Attribute::Array(ms) = a else { return None };
    ms.iter().map(|m| AffineMap::try_from(m).ok()).collect()
}

/// The rank of `op`'s first init (its last operand group's first operand)
fn init_rank<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> u32 {
    let groups = ssa.group_sizes(op, mlircontext::Part::Operands).len();
    let inits = ssa.group_range(op, mlircontext::Part::Operands, groups.saturating_sub(1));
    ssa.operands(op).get(inits.start).and_then(|v| ssa.value_type(*v).dims()).map_or(0, |d| d.len() as u32)
}

/// The maps OpDSL gives the named op `name`, its symbols bound to the op's `strides` and
/// `dilations` (1 where it gives none), simplified; `None` for an op `_maps.rs` does not hold
pub(super) fn memoized<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Vec<AffineMap>> {
    let (_, maps, binds) = super::_maps::MEMOIZED.iter().find(|(n, ..)| *n == name)?;
    let value = |attr: &str, k: usize| -> i64 { prop(ssa, op, attr).as_ref().and_then(Attribute::dense_values).and_then(|v| v.get(k).copied()).unwrap_or(1) };
    let syms: Vec<AffineExpr> = binds.iter().enumerate().map(|(k, b)| b.map_or(AffineExpr::Sym(k as u32), |(a, i)| AffineExpr::Const(value(a, i)))).collect();
    maps.iter()
        .map(|m| {
            let m = AffineMap::parse(m)?;
            Some(AffineMap { dims: m.dims, syms: 0, results: m.results.iter().map(|e| e.replace(&[], &syms).simplify(m.dims, 0)).collect() })
        })
        .collect()
}

/// The maps of a rank-polymorphic op (elementwise): the identity of the init's rank for each
/// shaped operand, the empty map for a scalar
pub(super) fn rank_polymorphic<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId) -> Vec<AffineMap> {
    let rank = init_rank(ssa, op);
    let id = AffineMap::identity(rank);
    ssa.operands(op).iter().map(|v| if ssa.value_type(*v).dims().is_none_or(|d| d.is_empty()) { AffineMap { dims: rank, syms: 0, results: Vec::new() } } else { id.clone() }).collect()
}

/// The op's `indexing_maps` property when it has one, else `default`
pub(super) fn explicit_or<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, default: impl FnOnce() -> Vec<AffineMap>) -> Vec<AffineMap> {
    prop(ssa, op, "indexing_maps").as_ref().and_then(maps_of).unwrap_or_else(default)
}

/// `(d0, .., dn) -> (results)` of `dims` dims
pub(super) fn map(dims: u32, results: &[u32]) -> AffineMap {
    AffineMap { dims, syms: 0, results: results.iter().map(|d| AffineExpr::Dim(*d)).collect() }
}

/// The maps of `linalg.reduce`: its inputs the identity, its inits without the reduced dims
pub(super) fn reduce_maps<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<AffineMap> {
    let inits = ssa.results(op).len();
    let n = ssa.operands(op).len();
    let rank = ssa.operands(op).first().and_then(|v| ssa.value_type(*v).dims()).map_or(0, |d| d.len() as u32);
    let reduced = prop(ssa, op, "dimensions").as_ref().and_then(Attribute::dense_values).unwrap_or_default();
    let kept: Vec<u32> = (0..rank).filter(|d| !reduced.contains(&i64::from(*d))).collect();
    (0..n).map(|i| if i < n - inits { AffineMap::identity(rank) } else { map(rank, &kept) }).collect()
}

/// What `IndexingMapOpInterface` derives from the maps (upstream's default implementations)
pub(super) struct Indexing<'s, 'a, O> {
    ssa: &'s SSA<'a, O>,
    op: OpId,
    maps: Vec<AffineMap>,
}

impl<'s, 'a, O: crate::Registry<'a>> Indexing<'s, 'a, O> {
    pub(super) fn new(ssa: &'s SSA<'a, O>, op: OpId, maps: Vec<AffineMap>) -> Self {
        Self { ssa, op, maps }
    }

    pub(super) fn attr(&self) -> Attribute<'a> {
        Attribute::Array(self.maps.iter().map(Attribute::from).collect())
    }

    pub(super) fn maps(self) -> Vec<AffineMap> {
        self.maps
    }

    pub(super) fn matching(&self, operand: Operand) -> AffineMap {
        self.maps.get(operand.1).cloned().unwrap_or_else(|| AffineMap::identity(0))
    }

    /// The results of every map, one after another (`getLoopsToShapesMap`)
    pub(super) fn loops_to_shapes(&self) -> AffineMap {
        let dims = self.maps.first().map_or(0, |m| m.dims);
        AffineMap { dims, syms: 0, results: self.maps.iter().flat_map(|m| m.results.iter().cloned()).collect() }
    }

    /// The inverse of `loops_to_shapes` where it is a permutation of dims: each loop the first
    /// shape dim it is (`getShapesToLoopsMap`, `inversePermutation`); the empty map otherwise
    pub(super) fn shapes_to_loops(&self) -> AffineMap {
        let l2s = self.loops_to_shapes();
        let shapes = l2s.results.len() as u32;
        let mut results = vec![None; l2s.dims as usize];
        for (i, e) in l2s.results.iter().enumerate() {
            if let AffineExpr::Dim(d) = e
                && results[*d as usize].is_none()
            {
                results[*d as usize] = Some(AffineExpr::Dim(i as u32));
            }
        }
        match results.into_iter().collect::<Option<Vec<_>>>() {
            Some(results) => AffineMap { dims: shapes, syms: 0, results },
            None => AffineMap { dims: 0, syms: 0, results: Vec::new() },
        }
    }

    pub(super) fn static_operand_shape(&self, operand: Operand) -> Vec<i64> {
        self.ssa.operands(self.op).get(operand.1).and_then(|v| self.ssa.value_type(*v).dims()).unwrap_or_default()
    }

    /// The static size of each loop, from the operands' shapes through `shapes_to_loops`
    pub(super) fn static_loop_ranges(&self) -> Vec<i64> {
        let shapes: Vec<i64> = (0..self.ssa.operands(self.op).len()).flat_map(|i| self.static_operand_shape((self.op, i))).collect();
        self.shapes_to_loops()
            .results
            .iter()
            .map(|e| match e {
                AffineExpr::Dim(i) => shapes.get(*i as usize).copied().unwrap_or(Dim::DYNAMIC),
                _ => Dim::DYNAMIC,
            })
            .collect()
    }
}

/// The maps of `linalg.transpose`: the input by the inverse permutation, the init the identity
pub(super) fn transpose_maps<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<AffineMap> {
    let rank = init_rank(ssa, op);
    let perm = prop(ssa, op, "permutation").as_ref().and_then(Attribute::dense_values).unwrap_or_default();
    let mut inv = vec![0u32; perm.len()];
    for (i, p) in perm.iter().enumerate() {
        if let Some(slot) = inv.get_mut(*p as usize) {
            *slot = i as u32;
        }
    }
    vec![map(rank, &inv), AffineMap::identity(rank)]
}

/// The maps of `linalg.broadcast`: the input without the broadcast dims, the init the identity
pub(super) fn broadcast_maps<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<AffineMap> {
    let rank = init_rank(ssa, op);
    let dims = prop(ssa, op, "dimensions").as_ref().and_then(Attribute::dense_values).unwrap_or_default();
    let kept: Vec<u32> = (0..rank).filter(|d| !dims.contains(&i64::from(*d))).collect();
    vec![map(rank, &kept), AffineMap::identity(rank)]
}
