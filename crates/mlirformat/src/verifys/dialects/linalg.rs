//! linalg 方言要看上下文的约束，写在 op 的 `verify(..)` 里（SPEC 6.4）；上游 `LinalgOps.cpp`。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, OpId, RegionId, ShapedKind, StaticSingleAssignment, Ty, ValueId};

use crate::{ContextConstraint, Printer, Shaped};
use crate::dialects::linalg::{Generic, NamedParts};
use crate::traits::LoopMaps;

/// 不实现 LinalgOp 接口的 linalg op（其余 linalg op——generic、map / reduce 等、具名 op——都是）
const NOT_LINALG_OPS: [&str; 8] = ["index", "yield", "softmax", "pack", "unpack", "winograd_filter_transform", "winograd_input_transform", "winograd_output_transform"];

/// `op` 是实现 LinalgOp 接口的 linalg op
fn is_linalg_op(ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
    ssa.op(op).name().strip_prefix("linalg.").is_some_and(|n| !NOT_LINALG_OPS.contains(&n))
}

/// `linalg.index`：父 op 实现 LinalgOp，维号小于它的循环数（`IndexOp::verify`）。循环数只对 `linalg.generic` 查（取 `iterator_types` 的个数）
pub struct LinalgIndex;

impl ContextConstraint<(&Attr,)> for LinalgIndex {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (dim,): (&Attr,)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let Some(parent) = ssa.op(op).parent_op().filter(|&p| is_linalg_op(ssa, p)) else {
            return Err(String::from("expected parent op with LinalgOp interface"));
        };
        let Some(g) = ssa.op(parent).get::<Generic>() else { return Ok(()) };
        let loops = match itn.attr_data(g.iterator_types) {
            AttrData::Array(xs) => xs.len() as i64,
            _ => return Ok(()),
        };
        match itn.attr_data(*dim).as_i64() {
            Some(d) if d >= loops => Err(format!("expected dim ({d}) to be lower than the number of loops ({loops}) of the enclosing LinalgOp")),
            _ => Ok(()),
        }
    }
}

/// `linalg.yield`：父 op 实现 LinalgOp，产出个数与类型同它的输出（最后一组操作数）的元素类型（`YieldOp::verify` / `verifyYield`）
pub struct LinalgYield;

impl ContextConstraint<(&Vec<ValueId>,)> for LinalgYield {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (values,): (&Vec<ValueId>,)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let Some(parent) = ssa.op(op).parent_op() else { return Ok(()) };
        let p = ssa.op(parent);
        if p.regions().len() != 1 || ssa.region(p.regions()[0]).blocks().is_empty() {
            return Err(String::from("expected single non-empty parent region"));
        }
        if !is_linalg_op(ssa, parent) {
            return Err(String::from("expected parent op with LinalgOp interface"));
        }
        // 目标风格的 op：最后一组操作数是输出（outs / init）
        let groups = p.data().group_sizes(mlircontext::Part::Operands).to_vec();
        let n_out = groups.last().copied().unwrap_or(0) as usize;
        let operands = p.operands();
        let outs = &operands[operands.len() - n_out..];
        if values.len() != outs.len() {
            return Err(format!("expected number of yield values ({}) to match the number of inits / outs operands of the enclosing LinalgOp ({})", values.len(), outs.len()));
        }
        for (i, (v, o)) in values.iter().zip(outs).enumerate() {
            let ot = ssa.value(*o).ty();
            let elem = match Shaped::of(ot, itn) {
                Some(s) if s.kind == ShapedKind::MemRef || (s.kind == ShapedKind::Tensor && s.shape.is_some()) => Shaped::elem_of(ot, itn),
                _ => ot,
            };
            let vt = ssa.value(*v).ty();
            if vt != elem {
                return Err(format!("type of yield operand {} ('{vt}') doesn't match the element type of the enclosing linalg.generic op ('{elem}')", i + 1, vt = Printer::type_text(itn, vt), elem = Printer::type_text(itn, elem)));
            }
        }
        Ok(())
    }
}

/// 操作数（`ins` 再 `outs`）、region：纯张量或纯缓冲、有秩、一个块、块参数与操作数元素类型一一对应
pub struct StructuredOp;

impl ContextConstraint<(&Vec<ValueId>, &Vec<ValueId>, &RegionId)> for StructuredOp {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (ins, outs, region): (&Vec<ValueId>, &Vec<ValueId>, &RegionId)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let operands: Vec<ValueId> = ins.iter().chain(outs).copied().collect();
        let tys: Vec<Ty> = operands.iter().map(|&v| ssa.value(v).ty()).collect();
        let tensor = tys.iter().any(|&t| LoopMaps::kind(itn, t) == Some(ShapedKind::Tensor));
        let memref = tys.iter().any(|&t| LoopMaps::kind(itn, t) == Some(ShapedKind::MemRef));
        if tensor && memref {
            return Err(String::from("expected to have pure tensor or buffer semantics"));
        }
        for (k, &t) in tys.iter().enumerate() {
            match Shaped::of(t, itn) {
                Some(s) if s.kind == ShapedKind::Tensor && s.shape.is_none() => return Err(format!("operand #{k} must be a ranked tensor, but got '{}'", Printer::type_text(itn, t))),
                Some(s) if s.kind == ShapedKind::MemRef && s.shape.is_none() => return Err(format!("operand #{k} must be a ranked memref, but got '{}'", Printer::type_text(itn, t))),
                _ => {}
            }
        }
        let blocks = ssa.region(*region).blocks();
        let [block] = blocks else { return Err(String::from("expects to have 1 region with 1 block")) };
        let args = ssa.block(*block).args();
        if args.len() != operands.len() {
            return Err(String::from("expected as many non-induction variable region arguments as the number of input/output operands"));
        }
        for (k, (&t, &a)) in tys.iter().zip(args).enumerate() {
            let elem = match Shaped::of(t, itn) {
                Some(s) if s.kind != ShapedKind::Vector => s.elem,
                _ => t,
            };
            let at = ssa.value(a).ty();
            if at != elem {
                return Err(format!("expected type of bb argument #{k} ({at}) to match element or self type of the corresponding operand ({elem})", at = Printer::type_text(itn, at), elem = Printer::type_text(itn, elem)));
            }
        }
        Ok(())
    }
}

/// 卷积 / 池化一类：maps 由步长、膨胀代入后记在 `linalg.memoized_indexing_maps` 属性里（读入时填上）
pub struct MemoMaps;

impl ContextConstraint<(&Vec<ValueId>, &Vec<ValueId>)> for MemoMaps {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (ins, outs): (&Vec<ValueId>, &Vec<ValueId>)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let Some(maps) = ssa.op(op).data().attr(itn, "linalg.memoized_indexing_maps").and_then(|a| NamedParts::maps_of(itn, a)) else { return Ok(()) };
        let operands: Vec<Ty> = ins.iter().chain(outs).map(|&v| ssa.value(v).ty()).collect();
        LoopMaps::check_maps(itn, &operands, &maps)
    }
}
