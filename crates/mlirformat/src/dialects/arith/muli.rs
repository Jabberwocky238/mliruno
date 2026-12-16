use super::*;

#[mlir::op(
    "arith.muli",
    asm_names = names,
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable, NonZeroSignlessIntegerOrIndexLike(lhs, rhs, result), Elementwise)
)]
pub struct MulI {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[name = "overflowFlags"]
    #[attr(dialect = "arith.overflow", default = "<none>")]
    pub overflow_flags: OverflowFlags,
    pub result: Type<'static>,
}

/// MLIR 的 `MulIOp::getAsmResultNames`：`index` 上常量乘 `vector.vscale`（按名字认，不依赖 vector 方言）
/// 时结果叫 `%c<常量>_vscale`
fn names(op: &MulI, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
    if !matches!(op.result, Type::Index) {
        return vec![None];
    }
    let constant = |v: ValueId| {
        let c = ssa.op(ssa.value(v).defining_op()?).get::<Constant>()?;
        match &c.value {
            a @ Attribute::Int { .. } => a.as_i64(),
            _ => None,
        }
    };
    let vscale = |v: ValueId| ssa.value(v).defining_op().is_some_and(|d| ssa.op(d).is::<crate::dialects::vector::VectorScaleOp>());
    let base = match (constant(op.lhs), constant(op.rhs)) {
        (Some(c), _) if vscale(op.rhs) => Some(c),
        (_, Some(c)) if vscale(op.lhs) => Some(c),
        _ => None,
    };
    vec![base.map(|c| format!("c{c}_vscale"))]
}
