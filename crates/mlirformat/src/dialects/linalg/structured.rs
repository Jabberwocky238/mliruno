//! linalg 结构化 op 的公共校验（上游 `verifyStructuredOpInterface` 与 `IndexingMapOpInterface::verifyImpl`），
//! `#[mlir::linalg_named]` 给每个命名 op 生成 `traits(StructuredOp(..), StructuredMaps(..))`。报错同上游（不带 op 名，由宏加）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AffineMap, Attribute, Context, OpId, RegionId, ShapedKind, Type, ValueId};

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
    Ok(())
}
