use super::*;

use mlircontext::{Attr, AttrData, OpId, TypeTrait};

use super::common::{position_attr, position_of};
use crate::ConstQuery;

/// `llvm.getelementptr flags? %base[idx, ..] attr-dict : (operand-types) -> res, elem-type`。
/// 手写：上游格式里有 `custom<GEPIndices>`。常量下标写数，动态下标写值（`rawConstantIndices` 里记 `i32::MIN`）。
#[mlir::op(
    "llvm.getelementptr",
    traits(Pure, LLVM_ScalarOrVectorOf<LLVM_AnyPointer>(base), LLVM_ScalarOrVectorOf<AnySignlessInteger>(dynamic_indices), LLVM_ScalarOrVectorOf<LLVM_AnyPointer>(res), Gep(dynamic_indices, raw_constant_indices, elem_type, no_wrap_flags), DenseI32ArrayAttr(raw_constant_indices), TypeAttr(elem_type))
)]
pub struct GEPOp {
    pub base: ValueId,
    #[name = "dynamicIndices"]
    pub dynamic_indices: Vec<ValueId>,
    #[name = "rawConstantIndices"]
    #[attr(dense = "i32")]
    pub raw_constant_indices: Attr,
    pub elem_type: Attr,
    #[name = "noWrapFlags"]
    #[attr(int = "i32", default = "0")]
    pub no_wrap_flags: Option<Attr>,
    pub res: Ty,
}

/// `rawConstantIndices` 里表示"这一位是动态下标"的值
const DYNAMIC_INDEX: i64 = i32::MIN as i64;

/// noWrapFlags 的位：inbounds_flag、nusw、nuw；`inbounds` = inbounds_flag | nusw
const GEP_FLAGS: [&str; 3] = ["inbounds_flag", "nusw", "nuw"];

/// `inbounds|nuw` 形式的位枚举（同 MLIR `printBitEnumPrimaryGroups`：先写组 `inbounds`，再写剩下的位）
fn gep_flags_text(bits: i64) -> String {
    let mut words = Vec::new();
    let mut rest = bits;
    if rest & 3 == 3 {
        words.push("inbounds");
        rest &= !3;
    }
    for (i, w) in GEP_FLAGS.iter().enumerate() {
        if rest & (1 << i) != 0 {
            words.push(w);
        }
    }
    words.join("|")
}

impl GEPOp {
    /// 相对基址的字节偏移（上游 `gepToByteOffset`）：下标是常量（动态下标是常量也算，按它自己的位宽取值）时算得出，
    /// 负下标照算；溢出、字段下标越界、类型不认识为 `None`
    pub fn byte_offset(&self, ssa: &StaticSingleAssignment<'_>, l: &dyn DataLayout) -> Option<i64> {
        Self::offset(ssa, self.elem_type, self.raw_constant_indices, &self.dynamic_indices, l)
    }

    /// 同 [`Self::byte_offset`]，由 op 给出：直接读要用的几项，不转整个结构体；不是 `getelementptr` 为 `None`
    pub fn byte_offset_of(ssa: &StaticSingleAssignment<'_>, op: OpId, l: &dyn DataLayout) -> Option<i64> {
        Self::offset(ssa, Self::elem_type_of(ssa, op)?, Self::raw_constant_indices_of(ssa, op)?, Self::dynamic_indices_of(ssa, op)?, l)
    }

    fn offset(ssa: &StaticSingleAssignment<'_>, elem: Attr, raw: Attr, dynamic: &[ValueId], l: &dyn DataLayout) -> Option<i64> {
        let ctx = ssa.ctx();
        let AttrData::Type(elem) = ctx.attr_data(elem) else { return None };
        let AttrData::DenseArray { values, .. } = ctx.attr_data(raw) else { return None };
        let (mut cur, mut off, mut dynamic) = (*elem, 0i64, dynamic.iter());
        for (i, &v) in values.iter().enumerate() {
            let k = if v == DYNAMIC_INDEX { ssa.const_int(*dynamic.next()?)?.as_i64()? } else { v };
            let step = if i > 0 && let Some(s) = LlvmStruct::of(cur, ctx) {
                let i = usize::try_from(k).ok()?;
                let at = *s.layout(ctx, l)?.offsets.get(i)?;
                cur = *s.fields?.get(i)?;
                i64::try_from(at).ok()?
            } else {
                // 第一个下标跨整个元素类型，之后进到数组里
                if i > 0 {
                    cur = LlvmArray::of(cur, ctx)?.elem;
                }
                k.checked_mul(i64::try_from(l.size_of(ctx, cur)?).ok()?)?
            };
            off = off.checked_add(step)?;
        }
        Some(off)
    }
}

impl<'a> IRParse<'a> for GEPOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut bits = 0i64;
        p.ws();
        if p.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
            loop {
                bits |= match p.ident()? {
                    "none" => 0,
                    "inbounds" => 3,
                    w => match GEP_FLAGS.iter().position(|f| *f == w) {
                        Some(i) => 1 << i,
                        None => return p.err(alloc::format!("unknown GEP flag '{w}'")),
                    },
                };
                if !p.eat("|") {
                    break;
                }
            }
        }
        let base = p.value(ssa)?;
        p.expect("[")?;
        let mut dynamic_indices = Vec::new();
        let raw = p.list("]", |p| {
            p.ws();
            if p.peek() == Some(b'%') {
                dynamic_indices.push(p.value(ssa)?);
                return Ok(DYNAMIC_INDEX);
            }
            let neg = p.eat("-");
            let n: i64 = p.number()?;
            Ok(if neg { -n } else { n })
        })?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let f = p.fn_ty()?;
        let (ins, outs) = (&f.0, &f.1);
        if ins.len() != 1 + dynamic_indices.len() || outs.len() != 1 {
            return p.err("operand and result count does not match the function type");
        }
        p.typed(ssa, base, ins[0]);
        for (v, t) in dynamic_indices.iter().zip(&ins[1..]) {
            p.typed(ssa, *v, *t);
        }
        let res = outs[0];
        p.expect(",")?;
        let elem = p.ty()?;
        let mut op = GEPOp {
            base,
            dynamic_indices,
            raw_constant_indices: position_attr(ssa.ctx(), &raw, 32),
            elem_type: ssa.ctx().attr(AttrData::Type(elem)),
            no_wrap_flags: Some(crate::Const::int_attr(ssa.ctx(), bits, Ty::I32)),
            res,
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(ssa.ctx(), attrs) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for GEPOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let bits = self.no_wrap_flags.and_then(|a| ssa.ctx().attr_data(a).as_i64()).unwrap_or(0);
        let flags = gep_flags_text(bits);
        let mut dynamic = self.dynamic_indices.iter();
        let indices: Vec<String> = position_of(ssa.ctx(), self.raw_constant_indices)
            .iter()
            .map(|&i| if i == DYNAMIC_INDEX { dynamic.next().map_or_else(String::new, |v| p.value(*v)) } else { alloc::format!("{i}") })
            .collect();
        let ins: Vec<Ty> = core::iter::once(self.base).chain(self.dynamic_indices.iter().copied()).map(|v| ssa.value(v).ty()).collect();
        let elem = Printer::attr(ssa.ctx(), self.elem_type);
        alloc::format!(
            " {}{}{}[{}]{} : {}, {elem}",
            flags,
            if flags.is_empty() { "" } else { " " },
            p.value(self.base),
            indices.join(", "),
            p.attr_dict(ssa.ctx(), &self.__attrs_with_props(ssa.ctx(), &["elem_type", "noWrapFlags", "rawConstantIndices"]), &[]),
            crate::Printer::signature(ssa.ctx(), &ins, &[self.res]),
        )
    }
}
