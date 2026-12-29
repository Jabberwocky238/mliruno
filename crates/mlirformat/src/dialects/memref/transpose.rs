use super::*;

use mlircontext::{Attr, AttrData, AttrTrait};

use crate::{AffineMap, Body};

/// `memref.transpose %in (d0, d1) -> (d1, d0) {attrs} : memref<..> to memref<..>`
///
/// 置换写成裸的 affine map（不带 `affine_map<..>`）。
#[mlir::op(
    "memref.transpose",
    asm_name = "transpose",
    traits(Pure, TransposePermutation(in_, permutation))
)]
pub struct TransposeOp {
    #[name = "in"]
    pub in_: ValueId,
    pub permutation: Attr,
    pub result: Ty,
}

impl<'a> IRParse<'a> for TransposeOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = TransposeOp { in_: p.value(ssa)?, ..Default::default() };
        let mut map = String::from(p.group_text()?);
        p.ws();
        if p.peek() == Some(b'[') {
            map.push_str(p.group_text()?);
        }
        p.expect("->")?;
        map.push_str(" -> ");
        map.push_str(p.group_text()?);
        let itn = ssa.cfg().interners();
        let raw = Body::builtin_attr(itn, "affine_map", &format!("<{map}>"), None);
        // 同 MLIR：读成 affine map，维度改名 d0..（`(i, j) -> (j, i)` 打印为 `(d0, d1) -> (d1, d0)`）
        op.permutation = AffineMap::of(raw, itn).map_or(raw, |m| m.attr(itn));
        op.attrs = p.opt_dict()?;
        p.expect(":")?;
        let in_ty = p.ty()?;
        p.expect_lit("to")?;
        op.result = p.ty()?;
        p.typed(ssa, op.in_, in_ty);
        Ok(op)
    }
}

impl IRPrint for TransposeOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let map = match itn.attr_data(self.permutation) {
            AttrData::Builtin { body, .. } => itn.sym_str(*body).trim_start_matches('<').trim_end_matches('>').to_string(),
            _ => Printer::attr_text(itn, self.permutation),
        };
        let mut out = format!(" {} {map}", p.value(self.in_));
        out.push_str(&p.attr_dict(itn, &self.attrs, &[]));
        out.push_str(&format!(" : {} to {}", Printer::type_text(itn, ssa.value(self.in_).ty()), Printer::type_text(itn, self.result)));
        out
    }
}

impl TransposeOp {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
