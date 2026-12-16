use super::*;

use super::common::{position_attr, position_of};

/// `llvm.getelementptr flags? %base[idx, ..] attr-dict : (operand-types) -> res, elem-type`。
/// 手写：上游格式里有 `custom<GEPIndices>`。常量下标写数，动态下标写值（`rawConstantIndices` 里记 `i32::MIN`）。
#[mlir::op(
    "llvm.getelementptr",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, LLVM_ScalarOrVectorOf<LLVM_AnyPointer>(base), LLVM_ScalarOrVectorOf<AnySignlessInteger>(dynamic_indices), LLVM_ScalarOrVectorOf<LLVM_AnyPointer>(res), Gep(dynamic_indices, raw_constant_indices, elem_type, no_wrap_flags), DenseI32ArrayAttr(raw_constant_indices), TypeAttr(elem_type))
)]
pub struct GEPOp {
    pub base: ValueId,
    #[name = "dynamicIndices"]
    pub dynamic_indices: Vec<ValueId>,
    #[name = "rawConstantIndices"]
    #[attr(dense = "i32")]
    pub raw_constant_indices: Attribute<'static>,
    pub elem_type: Attribute<'static>,
    #[name = "noWrapFlags"]
    #[attr(int = "i32", default = "0")]
    pub no_wrap_flags: Option<Attribute<'static>>,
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

impl<'a> IRParse<'a> for GEPOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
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
        let attrs: Vec<NamedAttr<'_>> = p.opt_dict()?;
        p.expect(":")?;
        let f = p.fn_ty()?;
        let (ins, outs) = (&f.inputs, &f.results);
        if ins.len() != 1 + dynamic_indices.len() || outs.len() != 1 {
            return p.err("operand and result count does not match the function type");
        }
        p.typed(ssa, base, ins[0].clone().into_static());
        for (v, t) in dynamic_indices.iter().zip(&ins[1..]) {
            p.typed(ssa, *v, t.clone().into_static());
        }
        let res = ssa.interners().legacy_ty(&outs[0]);
        p.expect(",")?;
        let elem = p.ty()?.into_static();
        let mut op = GEPOp {
            base,
            dynamic_indices,
            raw_constant_indices: position_attr(&raw, 32),
            elem_type: Attribute::Type(elem),
            no_wrap_flags: Some(Attribute::of_int(i128::from(bits), Type::int(32))),
            res,
            ..Default::default()
        };
        if let Err(e) = op.__absorb_attrs(attrs) {
            return p.err(e);
        }
        Ok(op)
    }
}

impl IRPrint for GEPOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let bits = match &self.no_wrap_flags {
            Some(a @ Attribute::Int { .. }) => a.as_i64().and_then(|v| v.try_into().ok()).unwrap_or(0),
            _ => 0,
        };
        let flags = gep_flags_text(bits);
        let mut dynamic = self.dynamic_indices.iter();
        let indices: Vec<String> = position_of(&self.raw_constant_indices)
            .into_iter()
            .map(|i| if i == DYNAMIC_INDEX { dynamic.next().map_or_else(String::new, |v| p.value(*v)) } else { alloc::format!("{i}") })
            .collect();
        let ins: Vec<Type<'_>> = core::iter::once(self.base).chain(self.dynamic_indices.iter().copied()).map(|v| ssa.value(v).ty().clone()).collect();
        let elem = match &self.elem_type {
            Attribute::Type(t) => alloc::format!("{t}"),
            a => alloc::format!("{a}"),
        };
        alloc::format!(
            " {}{}{}[{}]{} : {}, {elem}",
            flags,
            if flags.is_empty() { "" } else { " " },
            p.value(self.base),
            indices.join(", "),
            p.attr_dict(&self.__attrs_with_props(&["elem_type", "noWrapFlags", "rawConstantIndices"]), &[]),
            Signature(&ins, core::slice::from_ref(ssa.interners().legacy_type(self.res))),
        )
    }
}
