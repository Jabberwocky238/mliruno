use super::*;

use mlircontext::{Dim, Shaped, ShapedKind, Str};

/// `vector.shuffle %v1, %v2 [i, ..] {attrs} : vector<..>, vector<..>`
///
/// 结果类型照 MLIR 的 `ShuffleOp::inferReturnTypes`：首维是 mask 的长度（至少 1），其余维同 `%v1`。
#[mlir::op(
    "vector.shuffle",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ShuffleMask(v1, v2, mask, vector))
)]
pub struct Shuffle {
    pub v1: ValueId,
    pub v2: ValueId,
    #[attr(dense = "i64")]
    pub mask: Attribute<'static>,
    pub vector: Ty,
}

/// 结果类型：首维为 mask 长度（至少 1），后接 `v1` 除首维外的各维（0 维时没有）
fn result_type(v1: &Type<'_>, n: usize) -> Option<Type<'static>> {
    let s = v1.shaped()?;
    let mut shape = vec![Dim::Static(n.max(1) as i64)];
    shape.extend(s.shape.as_deref().unwrap_or(&[]).iter().skip(1).cloned());
    Some(Type::Shaped(Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(shape), elem: Box::new((*s.elem).clone().into_static()), extras: Vec::new() })))
}

impl<'a> IRParse<'a> for Shuffle {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = Shuffle { v1: p.value(ssa)?, ..Default::default() };
        p.expect(",")?;
        op.v2 = p.value(ssa)?;
        p.expect("[")?;
        let values = p.list("]", |p| {
            let neg = p.eat("-");
            let n: u64 = p.number()?;
            Ok(if neg { (n as i64).wrapping_neg() } else { n as i64 })
        })?;
        let n = values.len();
        op.mask = Attribute::DenseArray { ty: Type::int(64), values: values.into_boxed_slice() };
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let v1_ty = p.ty()?.into_static();
        p.expect(",")?;
        let v2_ty = p.ty()?.into_static();
        let Some(t) = result_type(&v1_ty, n) else { return p.err("expected vector type") };
        op.vector = ssa.interners().legacy_ty(&t);
        p.typed(ssa, op.v1, v1_ty.clone());
        p.typed(ssa, op.v2, v2_ty.clone());
        Ok(op)
    }
}

impl IRPrint for Shuffle {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mask: Vec<String> = match &self.mask {
            Attribute::DenseArray { values, .. } => values.iter().map(|v| format!("{v}")).collect(),
            _ => Vec::new(),
        };
        let mut out = format!(" {}, {} [{}]", p.value(self.v1), p.value(self.v2), mask.join(", "));
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out.push_str(&format!(" : {}, {}", ssa.value(self.v1).ty(), ssa.value(self.v2).ty()));
        out
    }
}
