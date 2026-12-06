use super::*;

#[mlir::op(
    "arith.muli",
    asm_names = names,
    format = "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)",
    results(result),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, NoMemoryEffect, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable)
)]
pub struct MulI {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(name = "overflowFlags", dialect = "arith.overflow", default = "<none>")]
    pub overflow_flags: Option<Attribute<'static>>,
    pub result: Type<'static>,
}

/// MLIR 的 `MulIOp::getAsmResultNames`：`index` 上常量乘 `vector.vscale`（按名字认，不依赖 vector 方言）
/// 时结果叫 `%c<常量>_vscale`
fn names(op: &MulI, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
    if !matches!(op.result, Type::Index) {
        return vec![None];
    }
    let constant = |v: ValueId| {
        let c = ssa.get::<Constant>(ssa.defining_op(v)?)?;
        match c.value {
            Attribute::Int { lit, .. } => lit.trim().parse::<i64>().ok(),
            _ => None,
        }
    };
    let vscale = |v: ValueId| ssa.defining_op(v).is_some_and(|d| ssa.name(d) == "vector.vscale");
    let base = match (constant(op.lhs), constant(op.rhs)) {
        (Some(c), _) if vscale(op.rhs) => Some(c),
        (_, Some(c)) if vscale(op.lhs) => Some(c),
        _ => None,
    };
    vec![base.map(|c| format!("c{c}_vscale"))]
}
