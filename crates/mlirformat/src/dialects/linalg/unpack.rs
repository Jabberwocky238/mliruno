use super::*;

/// `linalg.unpack %src [outer_dims_perm = [..]] inner_dims_pos = [..] inner_tiles = [..] into %dest {attrs} : t -> u`
///
/// mlir-opt 23 给 unpack 带一个 4 组的可丢弃属性 `operandSegmentSizes = array<i32: 1, 1, 0, N>`（第 3 组是 pack 才有的 padding）：
/// 通用格式里总带着，custom 形式不打印；读入时补上。

#[mlir::op(
    "linalg.unpack",
    asm_name = "unpack",
    traits(ConditionallySpeculatable, Reads(source), Writes(dest), DenseI64ArrayAttr(outer_dims_perm, inner_dims_pos, static_inner_tiles), TensorOrMemRef<AnyType>(source, dest), Index(inner_tiles), AnyRankedTensor(result), UnPack(source, dest, inner_tiles, outer_dims_perm, inner_dims_pos, static_inner_tiles, result))
)]
pub struct UnPackOp {
    pub source: ValueId,
    pub dest: ValueId,
    #[dtype(is = index)]
    pub inner_tiles: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub outer_dims_perm: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub inner_dims_pos: Attribute<'static>,
    #[attr(dense = "i64")]
    pub static_inner_tiles: Attribute<'static>,
    #[dtype(tensor = dest)]
    pub result: Vec<Type<'static>>,
}

/// `[1, 0]` 读成 `array<i64: 1, 0>`
fn dense(p: &mut Cursor<'_, '_>) -> Result<Attribute<'static>, ParseError> {
    p.expect("[")?;
    let values = p.list("]", |p| {
        let neg = p.eat("-");
        let n: u64 = p.number()?;
        Ok(Str::from(if neg { format!("-{n}") } else { format!("{n}") }))
    })?;
    Ok(Attribute::DenseArray { ty: Type::int(64), values: values.into() })
}

fn dense_text(a: &Attribute<'_>) -> String {
    match a {
        Attribute::DenseArray { values, .. } => format!("[{}]", values.iter().map(|v| String::from(&**v)).collect::<Vec<_>>().join(", ")),
        a => format!("{a}"),
    }
}

impl<'a> IRParse<'a> for UnPackOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = UnPackOp::default();
        op.source = p.value(ssa)?;
        if p.eat_kw("outer_dims_perm") {
            p.expect("=")?;
            op.outer_dims_perm = Some(dense(p)?);
        }
        p.expect_lit("inner_dims_pos")?;
        p.expect("=")?;
        op.inner_dims_pos = dense(p)?;
        p.expect_lit("inner_tiles")?;
        p.expect("=")?;
        (op.inner_tiles, op.static_inner_tiles) = p.index_list(ssa, "[", "]")?;
        p.expect_lit("into")?;
        op.dest = p.value(ssa)?;
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let source_ty = p.ty()?.into_static();
        p.expect("->")?;
        let dest_ty = p.ty()?.into_static();
        p.typed(ssa, op.source, source_ty);
        p.typed(ssa, op.dest, dest_ty.clone());
        for v in &op.inner_tiles {
            p.typed(ssa, *v, Type::Index);
        }
        op.result = dest_ty.as_tensor().cloned().map(mlircontext::IntoStatic::into_static).into_iter().collect();
        if !op.attrs.iter().any(|a| &*a.name == "operandSegmentSizes") {
            op.attrs.push(mlircontext::NamedAttr::of("operandSegmentSizes", mlircontext::Attribute::dense_i32(&[1, 1, 0, op.inner_tiles.len()])));
            op.attrs.sort_by(|a, b| a.name.cmp(&b.name));
        }
        Ok(op)
    }
}

impl IRPrint for UnPackOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {}", p.value(self.source));
        if let Some(perm) = &self.outer_dims_perm {
            out.push_str(&format!(" outer_dims_perm = {}", dense_text(perm)));
        }
        out.push_str(&format!(" inner_dims_pos = {}", dense_text(&self.inner_dims_pos)));
        out.push_str(&format!(" inner_tiles = {}", p.index_list(&self.inner_tiles, &self.static_inner_tiles, "[", "]")));
        out.push_str(&format!(" into {}", p.value(self.dest)));
        out.push_str(&p.attr_dict(&self.attrs, &["operandSegmentSizes"]));
        out.push_str(&format!(" : {} -> {}", ssa.value(self.source).ty(), ssa.value(self.dest).ty()));
        out
    }
}

impl UnPackOp {
    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
