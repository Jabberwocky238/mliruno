//! shard 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `ShardOps.cpp`。报错同上游。

#![allow(non_camel_case_types)]

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, Context, Ty, TypeTrait};

use crate::{Const, Constraint, Printer, Shaped};
use crate::dialects::shard::ShardingType;

/// `Grid(shape)`：秩为正，各维非负或动态（`GridOp::verify`）
pub struct Grid;

impl Constraint<(&Attr,)> for Grid {
    fn check(ctx: &Context, (shape,): (&Attr,)) -> Result<(), crate::VerifyMsg> {
        let dims = Const::ints_of(ctx, *shape).unwrap_or_default();
        if dims.is_empty() {
            return Err(String::from("rank of grid is expected to be a positive integer").into());
        }
        if dims.iter().any(|&d| d < 0 && d != Shaped::DYNAMIC) {
            return Err(String::from("dimension size of a grid is expected to be non-negative or dynamic").into());
        }
        Ok(())
    }
}

/// `Sharding(split_axes, static_halo_sizes, static_sharded_dims_offsets)`（`ShardingOp::verify`）：轴号非负且不重复；
/// halo 与分片偏移互斥；给了 halo 时个数是非空切分组数的两倍
pub struct Sharding;

impl Sharding {
    /// `split_axes`（`[[0], [1, 2], []]`）的各组轴号；读不出时为 `None`
    pub(crate) fn split_axes(ctx: &Context, a: Attr) -> Option<Vec<Vec<i64>>> {
        let s = Printer::attr_text(ctx, a).replace(' ', "");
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
}

impl Constraint<(&Attr, &Option<Attr>, &Option<Attr>)> for Sharding {
    fn check(ctx: &Context, (axes, halo, offsets): (&Attr, &Option<Attr>, &Option<Attr>)) -> Result<(), crate::VerifyMsg> {
        let Some(groups) = Sharding::split_axes(ctx, *axes) else { return Ok(()) };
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
        let len = |x: &Option<Attr>| x.and_then(|a| Const::ints_of(ctx, a)).map_or(0, |v| v.len());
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
    fn holds(ctx: &Context, ty: Ty) -> bool {
        ShardingType::of(ty, ctx).is_some()
    }

    fn summary() -> String {
        String::from("sharding definition")
    }
}

/// `update_halo`：结果与 destination 同类型（上游 `TypesMatchWith<"result has same type as destination", ..>`）
pub struct SameAsDestination;

impl crate::TypesMatchWith for SameAsDestination {
    const SUMMARY: &'static str = "result has same type as destination";

    fn transform(_: &Context, from: Ty) -> Option<Ty> {
        Some(from)
    }
}
