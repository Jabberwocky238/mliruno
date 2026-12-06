use super::*;

/// `cf.switch %flag : t, [default: ^bb(%a : u), 0: ^bb2, ..] {attrs}`
///
/// 各分支一行；分支的操作数平铺在 `case_operands`，每个分支几个记在 `case_operand_segments`，
/// 分支的值记在 `case_values`（`dense<[..]> : vector<Nxt>`，没有分支时不存）。
#[mlir::op(
    "cf.switch",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator)
)]
pub struct Switch {
    #[slot(flag_ty)]
    pub flag: ValueId,
    #[slot(default_types, name = "defaultOperands")]
    pub default_operands: Vec<ValueId>,
    #[slot(case_types, name = "caseOperands")]
    pub case_operands: Vec<ValueId>,
    #[successor(name = "defaultDestination")]
    pub default_destination: BlockId,
    #[successor(name = "caseDestinations")]
    pub case_destinations: Vec<BlockId>,
    pub case_values: Option<Attribute<'static>>,
    pub case_operand_segments: Attribute<'static>,
    pub flag_ty: Type<'static>,
    pub default_types: Vec<Type<'static>>,
    pub case_types: Vec<Type<'static>>,
}

/// `^bb1` 或 `^bb1(%a, %b : t, u)`
fn successor<'a>(p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>) -> Result<(BlockId, Vec<ValueId>, Vec<Type<'static>>), ParseError> {
    let b = p.successor(ssa)?;
    if !p.eat("(") {
        return Ok((b, Vec::new(), Vec::new()));
    }
    let vs = p.values(ssa)?;
    p.expect(":")?;
    let ts: Vec<Type<'static>> = p.types()?.into_iter().map(IntoStatic::into_static).collect();
    p.expect(")")?;
    if vs.len() != ts.len() {
        return p.err("as many types as operands");
    }
    for (v, t) in vs.iter().zip(&ts) {
        p.typed(ssa, *v, t.clone());
    }
    Ok((b, vs, ts))
}

fn print_successor(p: &Printer<'_>, ssa: &SsaCfg<'_>, b: BlockId, vs: &[ValueId]) -> String {
    if vs.is_empty() {
        return p.label(b);
    }
    let ts: Vec<Type<'_>> = vs.iter().map(|v| ssa.value_type(*v).clone()).collect();
    format!("{}({} : {})", p.label(b), p.values(vs), crate::join_types(&ts))
}

/// `case_values` 的各个值（`dense<42>` 是 `n` 个 42）
fn case_values(a: Option<&Attribute<'_>>, n: usize) -> Vec<String> {
    let Some(Attribute::Builtin { body, .. }) = a else { return Vec::new() };
    let inner = body.trim_start_matches('<').trim_end_matches('>').trim();
    match inner.strip_prefix('[') {
        Some(list) => list.trim_end_matches(']').split(',').map(|v| v.trim().to_string()).collect(),
        None => vec![inner.to_string(); n],
    }
}

impl<'a> IRParse<'a> for Switch {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = Switch::default();
        op.flag = p.value(ssa)?;
        p.expect(":")?;
        op.flag_ty = p.ty()?.into_static();
        p.typed(ssa, op.flag, op.flag_ty.clone());
        p.expect(",")?;
        p.expect("[")?;
        p.expect_lit("default")?;
        p.expect(":")?;
        (op.default_destination, op.default_operands, op.default_types) = successor(p, ssa)?;
        let (mut values, mut segments) = (Vec::new(), Vec::new());
        while p.eat(",") {
            let neg = p.eat("-");
            let n: u64 = p.number()?;
            values.push(if neg { format!("-{n}") } else { format!("{n}") });
            p.expect(":")?;
            let (b, vs, ts) = successor(p, ssa)?;
            op.case_destinations.push(b);
            segments.push(vs.len());
            op.case_operands.extend(vs);
            op.case_types.extend(ts);
        }
        p.expect("]")?;
        op.case_operand_segments = crate::segment_sizes("case_operand_segments", &segments).value.expect("array");
        if !values.is_empty() {
            let body = if values.iter().all(|v| *v == values[0]) { format!("<{}>", values[0]) } else { format!("<[{}]>", values.join(", ")) };
            let ty = crate::text::parse_type(&format!("vector<{}x{}>", values.len(), op.flag_ty))?;
            op.case_values = Some(Attribute::Builtin { name: "dense".into(), body: body.into(), ty: Some(ty) });
        }
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(op)
    }
}

impl IRPrint for Switch {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {} : {}, [", p.value(self.flag), ssa.value_type(self.flag));
        out.push_str(&p.newline(2));
        out.push_str(&format!("default: {}", print_successor(p, ssa, self.default_destination, &self.default_operands)));
        let sizes = self.case_operand_segments.dense_values().unwrap_or_default();
        let values = case_values(self.case_values.as_ref(), self.case_destinations.len());
        let mut at = 0;
        for (i, b) in self.case_destinations.iter().enumerate() {
            let n = sizes.get(i).copied().unwrap_or(0) as usize;
            out.push(',');
            out.push_str(&p.newline(2));
            let v = values.get(i).map_or("0", String::as_str);
            out.push_str(&format!("{v}: {}", print_successor(p, ssa, *b, &self.case_operands[at..at + n])));
            at += n;
        }
        // 没有分支时 `]` 紧跟 default（同 MLIR）
        if self.case_values.is_some() {
            out.push_str(&p.newline(0));
        }
        out.push(']');
        out.push_str(&p.attr_dict(&self.attrs, &["operandSegmentSizes"]));
        out
    }
}
