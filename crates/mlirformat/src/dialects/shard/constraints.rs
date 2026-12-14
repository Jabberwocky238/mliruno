//! shard 方言自己的结构约束（`ShardOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4）。报错同上游。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, Dim, OpId};

use crate::{Constraint, SsaCfg};

/// `Grid(shape)`：秩为正，各维非负或动态（`GridOp::verify`）
pub struct Grid;

impl Constraint<(&Attribute<'static>,)> for Grid {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (shape,): (&Attribute<'static>,)) -> Result<(), crate::VerifyMsg> {
        let dims = shape.dense_values().unwrap_or_default();
        if dims.is_empty() {
            return Err(String::from("rank of grid is expected to be a positive integer").into());
        }
        if dims.iter().any(|&d| d < 0 && d != Dim::DYNAMIC) {
            return Err(String::from("dimension size of a grid is expected to be non-negative or dynamic").into());
        }
        Ok(())
    }
}

/// `split_axes`（`[[0], [1, 2], []]`）的各组轴号；读不出时为 `None`
fn split_axes(a: &Attribute<'_>) -> Option<Vec<Vec<i64>>> {
    let s = alloc::format!("{a}").replace(' ', "");
    let inner = s.strip_prefix('[')?.strip_suffix(']')?;
    let mut groups = Vec::new();
    let mut rest = inner;
    while !rest.is_empty() {
        let body = rest.strip_prefix('[')?;
        let end = body.find(']')?;
        let g = &body[..end];
        groups.push(if g.is_empty() { Vec::new() } else { g.split(',').map(|x| x.parse().ok()).collect::<Option<Vec<i64>>>()? });
        rest = body[end + 1..].strip_prefix(',').unwrap_or(&body[end + 1..]);
    }
    Some(groups)
}

/// `Sharding(split_axes, static_halo_sizes, static_sharded_dims_offsets)`（`ShardingOp::verify`）：轴号非负且不重复；
/// halo 与分片偏移互斥；给了 halo 时个数是非空切分组数的两倍
pub struct Sharding;

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>, &Option<Attribute<'static>>)> for Sharding {
    fn check(
        _: &Context,
        _: &SsaCfg<'_>,
        _: OpId,
        (axes, halo, offsets): (&Attribute<'static>, &Option<Attribute<'static>>, &Option<Attribute<'static>>),
    ) -> Result<(), crate::VerifyMsg> {
        let Some(groups) = split_axes(axes) else { return Ok(()) };
        let mut seen = Vec::new();
        for &a in groups.iter().flatten() {
            if a < 0 {
                return Err(crate::VerifyMsg::plain("grid axis is expected to be non-negative"));
            }
            if seen.contains(&a) {
                return Err(crate::VerifyMsg::plain("grid axis duplicated"));
            }
            seen.push(a);
        }
        let len = |x: &Option<Attribute<'static>>| x.as_ref().and_then(Attribute::dense_values).map_or(0, |v| v.len());
        let (halo, offsets) = (len(halo), len(offsets));
        if halo != 0 && offsets != 0 {
            return Err(String::from("halo sizes and shard offsets are mutually exclusive").into());
        }
        if halo != 0 && halo != 2 * groups.iter().filter(|g| !g.is_empty()).count() {
            return Err(crate::VerifyMsg::plain("halo sizes must be specified for all split axes."));
        }
        Ok(())
    }
}

/// `Shard_Sharding`：`!shard.sharding`
#[allow(non_camel_case_types)]
pub struct Shard_Sharding;

impl crate::TypeConstraint for Shard_Sharding {
    fn holds(ty: &mlircontext::Type<'_>) -> bool {
        matches!(ty, mlircontext::Type::Extended(e) if &*e.name == "shard.sharding")
    }

    fn summary() -> String {
        String::from("sharding definition")
    }
}

/// `AnyNon0RankedTensor`：秩大于 0 的有秩张量
pub struct AnyNon0RankedTensor;

impl crate::TypeConstraint for AnyNon0RankedTensor {
    fn holds(ty: &mlircontext::Type<'_>) -> bool {
        use mlircontext::ShapedType as _;
        mlircontext::TensorType::try_from(ty).ok().and_then(|t| t.rank()).is_some_and(|r| r > 0)
    }

    fn summary() -> String {
        String::from("non-0-ranked.tensor of any non-token type values")
    }
}

/// `AnyNon0RankedMemRef`：秩大于 0 的有秩 memref
pub struct AnyNon0RankedMemRef;

impl crate::TypeConstraint for AnyNon0RankedMemRef {
    fn holds(ty: &mlircontext::Type<'_>) -> bool {
        use mlircontext::ShapedType as _;
        mlircontext::MemRefType::try_from(ty).ok().and_then(|m| m.rank()).is_some_and(|r| r > 0)
    }

    fn summary() -> String {
        String::from("non-0-ranked.memref of any non-token type values")
    }
}

/// `update_halo`：结果与 destination 同类型（上游 `TypesMatchWith<"result has same type as destination", ..>`）
pub struct SameAsDestination;

impl crate::TypesMatchWith for SameAsDestination {
    const SUMMARY: &'static str = "result has same type as destination";

    fn transform(from: &mlircontext::Type<'_>) -> Option<mlircontext::Type<'static>> {
        Some(mlircontext::IntoStatic::into_static(from.clone()))
    }
}
