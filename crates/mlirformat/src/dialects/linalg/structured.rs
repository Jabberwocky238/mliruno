//! linalg 结构化 op 的公共校验（上游 `verifyStructuredOpInterface` 与 `IndexingMapOpInterface::verifyImpl`），
//! `#[mlir::linalg_named]` 给每个命名 op 生成 `traits(StructuredOp(..), StructuredMaps(..))`。报错同上游（不带 op 名，由宏加）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AffineBin as Bin, AffineExpr, AffineMap, Attribute, Context, Dim, OpId, RegionId, ShapedKind, Type, ValueId};

use super::NamedParts;
use crate::{Constraint, SsaCfg};

fn kind(ty: &Type<'_>) -> Option<ShapedKind> {
    ty.shaped().map(|s| s.kind)
}

/// 操作数（`ins` 再 `outs`）、region：纯张量或纯缓冲、有秩、一个块、块参数与操作数元素类型一一对应
pub struct StructuredOp;

impl Constraint<(&Vec<ValueId>, &Vec<ValueId>, &RegionId)> for StructuredOp {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (ins, outs, region): (&Vec<ValueId>, &Vec<ValueId>, &RegionId)) -> Result<(), String> {
        let operands: Vec<ValueId> = ins.iter().chain(outs).copied().collect();
        let tys: Vec<&Type<'_>> = operands.iter().map(|&v| ssa.value(v).ty()).collect();
        let tensor = tys.iter().any(|t| kind(t) == Some(ShapedKind::Tensor));
        let memref = tys.iter().any(|t| kind(t) == Some(ShapedKind::MemRef));
        if tensor && memref {
            return Err(String::from("expected to have pure tensor or buffer semantics"));
        }
        for (k, t) in tys.iter().enumerate() {
            match t.shaped() {
                Some(s) if s.kind == ShapedKind::Tensor && s.shape.is_none() => return Err(format!("operand #{k} must be a ranked tensor, but got '{t}'")),
                Some(s) if s.kind == ShapedKind::MemRef && s.shape.is_none() => return Err(format!("operand #{k} must be a ranked memref, but got '{t}'")),
                _ => {}
            }
        }
        let blocks = ssa.region(*region).blocks();
        let [block] = blocks else { return Err(String::from("expects to have 1 region with 1 block")) };
        let args = ssa.block(*block).args();
        if args.len() != operands.len() {
            return Err(String::from("expected as many non-induction variable region arguments as the number of input/output operands"));
        }
        for (k, (t, &a)) in tys.iter().zip(args).enumerate() {
            let elem = match t.shaped() {
                Some(s) if s.kind != ShapedKind::Vector => &*s.elem,
                _ => *t,
            };
            let at = ssa.value(a).ty();
            if at != elem {
                return Err(format!("expected type of bb argument #{k} ({at}) to match element or self type of the corresponding operand ({elem})"));
            }
        }
        Ok(())
    }
}

/// 操作数的秩（非 shaped 为 0）
fn rank(ty: &Type<'_>) -> usize {
    ty.shape().map_or(0, <[_]>::len)
}

/// 写了（或缺省填上）的 `indexing_maps`：个数等于操作数个数、没有符号、维数一致、结果个数等于操作数的秩
pub struct StructuredMaps;

impl Constraint<(&Vec<ValueId>, &Vec<ValueId>, &Option<Attribute<'static>>)> for StructuredMaps {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (ins, outs, maps): (&Vec<ValueId>, &Vec<ValueId>, &Option<Attribute<'static>>)) -> Result<(), String> {
        let Some(maps) = maps.as_ref().and_then(NamedParts::maps_of) else { return Ok(()) };
        let operands: Vec<ValueId> = ins.iter().chain(outs).copied().collect();
        check_maps(ssa, &operands, &maps)
    }
}

/// 上游 `IndexingMapOpInterface::verifyImpl` 与循环维数一致的部分
pub fn check_maps(ssa: &SsaCfg<'_>, operands: &[ValueId], maps: &[AffineMap]) -> Result<(), String> {
    if maps.len() != operands.len() {
        return Err(format!("expected the number of indexing_map ({}) to be equal to the number of input/output operands ({})", maps.len(), operands.len()));
    }
    for (k, (m, &v)) in maps.iter().zip(operands).enumerate() {
        if m.syms != 0 {
            return Err(format!("unexpected symbols in indexing_map #{k}"));
        }
        let r = rank(ssa.value(v).ty());
        if m.results.len() != r {
            return Err(format!("expected operand #{k} rank ({r}) to match the result rank of indexing_map ({})", m.results.len()));
        }
    }
    let loops = maps.first().map_or(0, |m| m.dims);
    for (k, m) in maps.iter().enumerate() {
        if m.dims != loops {
            return Err(format!("expected indexing_map #{k} to have {loops} dim(s) to match the number of loops"));
        }
    }
    loop_ranges(ssa, operands, maps, loops)
}

/// 操作数的静态形状（非 shaped 为空；动态维为 `Dim::DYNAMIC`）
fn shape(ty: &Type<'_>) -> Vec<i64> {
    ty.dims().unwrap_or_default()
}

/// 循环维取值 `vals` 下表达式的值
fn eval(e: &AffineExpr, vals: &[i64]) -> Option<i64> {
    Some(match e {
        AffineExpr::Dim(d) => *vals.get(usize::try_from(*d).ok()?)?,
        AffineExpr::Const(c) => *c,
        AffineExpr::Sym(_) => return None,
        AffineExpr::Bin(op, a, b) => {
            let (a, b) = (eval(a, vals)?, eval(b, vals)?);
            match op {
                Bin::Add => a.checked_add(b)?,
                Bin::Mul => a.checked_mul(b)?,
                Bin::Mod => a.checked_rem_euclid(b)?,
                Bin::FloorDiv => a.checked_div_euclid(b)?,
                Bin::CeilDiv => -((-a).checked_div_euclid(b)?),
            }
        }
    })
}

/// 上游 `IndexingMapOpInterface::verifyImpl` 的形状一致：各循环维的范围取第一个恰为该维的结果所在的形状大小
/// （`getShapesToLoopsMap`，取不全即不可逆，此时不查），再按 maps 推出每个操作数各维的范围与它的形状比对
fn loop_ranges(ssa: &SsaCfg<'_>, operands: &[ValueId], maps: &[AffineMap], loops: u32) -> Result<(), String> {
    let shapes: Vec<Vec<i64>> = operands.iter().map(|&v| shape(ssa.value(v).ty())).collect();
    let mut end: Vec<Option<i64>> = (0..loops).map(|_| None).collect();
    for (m, sh) in maps.iter().zip(&shapes) {
        for (r, &size) in m.results.iter().zip(sh) {
            if let AffineExpr::Dim(d) = r {
                if let Some(slot) = end.get_mut(usize::try_from(*d).unwrap_or(usize::MAX)) {
                    slot.get_or_insert(size);
                }
            }
        }
    }
    let Some(end) = end.into_iter().collect::<Option<Vec<i64>>>() else { return Ok(()) };
    if end.contains(&Dim::DYNAMIC) {
        return Ok(());
    }
    let last: Vec<i64> = end.iter().map(|n| n - 1).collect();
    let first = alloc::vec![0i64; last.len()];
    for (k, (m, sh)) in maps.iter().zip(&shapes).enumerate() {
        for (dim, (r, &size)) in m.results.iter().zip(sh).enumerate() {
            if size == Dim::DYNAMIC || size == 0 {
                continue;
            }
            let (Some(a), Some(b)) = (eval(r, &first), eval(r, &last)) else { continue };
            if a.min(b) < 0 {
                return Err(format!("unexpected result less than 0 at expression #{dim} in {m}"));
            }
            let inferred = a.max(b) + 1;
            if matches!(r, AffineExpr::Dim(_)) {
                if inferred != size {
                    return Err(format!("inferred input/output operand #{k} has shape's dimension #{dim} to be {inferred}, but found {size}"));
                }
            } else if inferred > size {
                return Err(format!("inferred input/output operand #{k} has shape's dimension #{dim} to be greater than or equal to {inferred}, but found {size}"));
            }
        }
    }
    Ok(())
}

/// 卷积 / 池化一类：maps 由步长、膨胀代入后记在 `linalg.memoized_indexing_maps` 属性里（读入时填上）
pub struct MemoMaps;

impl Constraint<(&Vec<ValueId>, &Vec<ValueId>)> for MemoMaps {
    fn check(_: &Context, ssa: &SsaCfg<'_>, op: OpId, (ins, outs): (&Vec<ValueId>, &Vec<ValueId>)) -> Result<(), String> {
        let Some(maps) = ssa.op(op).data().attr("linalg.memoized_indexing_maps").and_then(|a| a.value.as_ref()).and_then(NamedParts::maps_of) else { return Ok(()) };
        let operands: Vec<ValueId> = ins.iter().chain(outs).copied().collect();
        check_maps(ssa, &operands, &maps)
    }
}

/// 逐元素命名 op（秩多态）：标量操作数的 map 没有结果，其余是输出秩的恒等 map
pub struct ElementwiseMaps;

impl Constraint<(&Vec<ValueId>, &Vec<ValueId>)> for ElementwiseMaps {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (ins, outs): (&Vec<ValueId>, &Vec<ValueId>)) -> Result<(), String> {
        let operands: Vec<ValueId> = ins.iter().chain(outs).copied().collect();
        let Some(&out) = outs.first() else { return Ok(()) };
        let r = u32::try_from(rank(ssa.value(out).ty())).unwrap_or(0);
        let maps: Vec<AffineMap> = operands
            .iter()
            .map(|&v| {
                let results = if ssa.value(v).ty().shaped().is_some() { (0..r).map(AffineExpr::Dim).collect() } else { Vec::new() };
                AffineMap { dims: r, syms: 0, results }
            })
            .collect();
        check_maps(ssa, &operands, &maps)
    }
}
