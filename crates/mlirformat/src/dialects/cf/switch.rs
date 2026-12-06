use super::*;
use mlircontext::Signedness;

/// `cf.switch %flag : t, [default: ^bb(%a : u), 0: ^bb2, ..] {attrs}`
///
/// 各分支一行；分支的操作数平铺在 `case_operands`，每个分支几个记在 `case_operand_segments`，
/// 分支的值记在 `case_values`（`dense<[..]> : vector<Nxt>`，没有分支时不存）。
#[mlir::op(
    "cf.switch",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator, NoMemoryEffect)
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

/// 分支值截断到 `ty` 的位宽后的位模式（`ty` 不是整数时按 64 位）
fn truncate(v: i128, ty: &Type<'_>) -> (u128, u32, Signedness) {
    let (w, s) = ty.int_width().unwrap_or((64, Signedness::Signless));
    let mask = if w >= 128 { u128::MAX } else { (1u128 << w) - 1 };
    (v as u128 & mask, w, s)
}

/// 存进 `case_values` 的写法（同 MLIR 的 `dense`）：i1 写 `true` / `false`，无符号类型写无符号值，其余写有符号值
fn stored(v: i128, ty: &Type<'_>) -> String {
    let (bits, w, s) = truncate(v, ty);
    if w == 1 {
        return if bits == 1 { "true" } else { "false" }.to_string();
    }
    if s == Signedness::Unsigned || w >= 128 || bits >> (w - 1) == 0 {
        return bits.to_string();
    }
    (bits as i128 - (1i128 << w)).to_string()
}

/// custom 形式打印的值：位宽内零扩展（同 MLIR 的 `getZExtValue`），如 i32 的 -7 打印成 4294967289
fn shown(stored: &str, ty: &Type<'_>) -> String {
    let v: i128 = match stored {
        "true" => 1,
        "false" => 0,
        s => match s.parse() {
            Ok(v) => v,
            Err(_) => return s.to_string(),
        },
    };
    truncate(v, ty).0.to_string()
}

/// `case_values` 里各个值的存储写法（`dense<42>` 是 `n` 个 42）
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
            let n = if neg { -i128::from(n) } else { i128::from(n) };
            values.push(stored(n, &op.flag_ty));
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
            let v = values.get(i).map_or_else(|| "0".to_string(), |v| shown(v, ssa.value_type(self.flag)));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn int(w: u32, s: Signedness) -> Type<'static> {
        Type::Integer { signedness: s, width: w }
    }

    #[test]
    fn case_value_forms() {
        let (i1, i8, i32, ui8, si8) = (int(1, Signedness::Signless), int(8, Signedness::Signless), int(32, Signedness::Signless), int(8, Signedness::Unsigned), int(8, Signedness::Signed));
        // 存储：i1 是 true/false，无符号存无符号值，其余存有符号值（超出位宽先截断）
        assert_eq!(stored(1, &i1), "true");
        assert_eq!(stored(0, &i1), "false");
        assert_eq!(stored(200, &i8), "-56");
        assert_eq!(stored(-1, &i8), "-1");
        assert_eq!(stored(-1, &ui8), "255");
        assert_eq!(stored(-1, &si8), "-1");
        assert_eq!(stored(-7, &i32), "-7");
        assert_eq!(stored(4294967289, &i32), "-7");
        // 打印：零扩展
        assert_eq!(shown("true", &i1), "1");
        assert_eq!(shown("-56", &i8), "200");
        assert_eq!(shown("-7", &i32), "4294967289");
        assert_eq!(shown("255", &ui8), "255");
        assert_eq!(shown("-1", &si8), "255");
        assert_eq!(shown("5", &i8), "5");
    }
}
