use super::*;

use mlircontext::Str;

/// `memref.transpose %in (d0, d1) -> (d1, d0) {attrs} : memref<..> to memref<..>`
///
/// 置换写成裸的 affine map（不带 `affine_map<..>`）。
#[mlir::op(
    "memref.transpose",
    asm_name = "transpose",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TransposePermutation(in_, permutation))
)]
pub struct TransposeOp {
    #[name = "in"]
    pub in_: ValueId,
    pub permutation: Attribute<'static>,
    pub result: Ty,
}

impl<'a> IRParse<'a> for TransposeOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = TransposeOp { in_: p.value(ssa)?, ..Default::default() };
        let mut map = String::from(p.group_text()?);
        p.ws();
        if p.peek() == Some(b'[') {
            map.push_str(p.group_text()?);
        }
        p.expect("->")?;
        map.push_str(" -> ");
        map.push_str(p.group_text()?);
        let raw = Attribute::Builtin { name: Str::from("affine_map"), body: Str::from(format!("<{map}>")), ty: None };
        // 同 MLIR：读成 affine map，维度改名 d0..（`(i, j) -> (j, i)` 打印为 `(d0, d1) -> (d1, d0)`）
        op.permutation = mlircontext::AffineMap::try_from(&raw).map_or(raw, |m| (&m).into());
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let in_ty = p.ty()?.into_static();
        p.expect_lit("to")?;
        op.result = ssa.interners().legacy_ty(&p.ty()?);
        p.typed(ssa, op.in_, in_ty);
        Ok(op)
    }
}

impl IRPrint for TransposeOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let map = match &self.permutation {
            Attribute::Builtin { body, .. } => body.trim_start_matches('<').trim_end_matches('>').to_string(),
            a => format!("{a}"),
        };
        let mut out = format!(" {} {map}", p.value(self.in_));
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out.push_str(&format!(" : {} to {}", ssa.value(self.in_).ty(), ssa.interners().legacy_type(self.result)));
        out
    }
}

impl TransposeOp {
    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
