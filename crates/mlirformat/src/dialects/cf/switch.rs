use super::*;
use mlircontext::{Attr, AttrData, Interners, Signedness, Ty};

use crate::Const;
use crate::shaped::Shaped;

/// `cf.switch %flag : t, [default: ^bb(%a : u), 0: ^bb2, ..] {attrs}`
///
/// 各分支一行；分支的操作数平铺在 `case_operands`，每个分支几个记在 `case_operand_segments`，
/// 分支的值记在 `case_values`（`dense<[..]> : vector<Nxt>`，没有分支时不存）。
#[mlir::op(
    "cf.switch",
    traits(Pure, IsTerminator)
)]
pub struct Switch {
    pub flag: ValueId,
    #[name = "defaultOperands"]
    pub default_operands: Vec<ValueId>,
    #[name = "caseOperands"]
    pub case_operands: Vec<ValueId>,
    #[name = "defaultDestination"]
    pub default_destination: BlockId,
    #[name = "caseDestinations"]
    pub case_destinations: Vec<BlockId>,
    pub case_values: Option<Attr>,
    pub case_operand_segments: Attr,
}

/// 分支值截断到 `ty` 的位宽后的位模式（`ty` 不是整数时按 64 位）
fn truncate(itn: &Interners, v: i128, ty: Ty) -> (u128, u32, Signedness) {
    let (w, s) = Shaped::int_width_of(ty, itn).unwrap_or((64, Signedness::Signless));
    let mask = if w >= 128 { u128::MAX } else { (1u128 << w) - 1 };
    (v as u128 & mask, w, s)
}

/// 存进 `case_values` 的写法（同 MLIR 的 `dense`）：i1 写 `true` / `false`，无符号类型写无符号值，其余写有符号值
fn stored(itn: &Interners, v: i128, ty: Ty) -> String {
    let (bits, w, s) = truncate(itn, v, ty);
    if w == 1 {
        return if bits == 1 { "true" } else { "false" }.to_string();
    }
    if s == Signedness::Unsigned || w >= 128 || bits >> (w - 1) == 0 {
        return bits.to_string();
    }
    (bits as i128 - (1i128 << w)).to_string()
}

/// custom 形式打印的值：位宽内零扩展（同 MLIR 的 `getZExtValue`），如 i32 的 -7 打印成 4294967289
fn shown(itn: &Interners, stored: &str, ty: Ty) -> String {
    let v: i128 = match stored {
        "true" => 1,
        "false" => 0,
        s => match s.parse() {
            Ok(v) => v,
            Err(_) => return s.to_string(),
        },
    };
    truncate(itn, v, ty).0.to_string()
}

/// `case_values` 里各个值的存储写法（`dense<42>` 是 `n` 个 42）
fn case_values(itn: &Interners, a: Option<Attr>, n: usize) -> Vec<String> {
    let Some(AttrData::Builtin { body, .. }) = a.map(|a| itn.attr_data(a)) else { return Vec::new() };
    let inner = itn.sym_str(*body).trim_start_matches('<').trim_end_matches('>').trim();
    match inner.strip_prefix('[') {
        Some(list) => list.trim_end_matches(']').split(',').map(|v| v.trim().to_string()).collect(),
        None => vec![inner.to_string(); n],
    }
}

impl<'a> IRParse<'a> for Switch {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = Switch::default();
        op.flag = p.value(ssa)?;
        p.expect(":")?;
        let flag_ty = p.ty()?;
        p.typed(ssa, op.flag, flag_ty);
        p.expect(",")?;
        p.expect("[")?;
        p.expect_lit("default")?;
        p.expect(":")?;
        (op.default_destination, op.default_operands) = p.successor_typed_args(ssa)?;
        let (mut values, mut segments) = (Vec::new(), Vec::new());
        while p.eat(",") {
            let neg = p.eat("-");
            let n: u64 = p.number()?;
            let n = if neg { -i128::from(n) } else { i128::from(n) };
            values.push(stored(p.interners(), n, flag_ty));
            p.expect(":")?;
            let (b, vs) = p.successor_typed_args(ssa)?;
            op.case_destinations.push(b);
            segments.push(i64::try_from(vs.len()).unwrap_or(i64::MAX));
            op.case_operands.extend(vs);
        }
        p.expect("]")?;
        let itn = ssa.cfg().interners();
        op.case_operand_segments = itn.attr(AttrData::DenseArray { elem: Ty::I32, values: segments.into() });
        if !values.is_empty() {
            let body = if values.iter().all(|v| *v == values[0]) { format!("<{}>", values[0]) } else { format!("<[{}]>", values.join(", ")) };
            let ty = crate::Cursor::parse_type(itn, &format!("vector<{}x{}>", values.len(), Printer::type_text(itn, flag_ty)))?;
            op.case_values = Some(crate::Body::builtin_attr(itn, "dense", &body, Some(ty)));
        }
        op.attrs = p.opt_dict()?;
        Ok(op)
    }
}

impl IRPrint for Switch {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let (itn, flag_ty) = (ssa.cfg().interners(), ssa.value(self.flag).ty());
        let mut out = format!(" {} : {}, [", p.value(self.flag), Printer::type_text(itn, flag_ty));
        out.push_str(&p.newline(2));
        out.push_str(&format!("default: {}", p.successor_typed_args(ssa, self.default_destination, &self.default_operands)));
        let sizes = Const::ints_of(itn, self.case_operand_segments).unwrap_or_default();
        let values = case_values(itn, self.case_values, self.case_destinations.len());
        let mut at = 0;
        for (i, b) in self.case_destinations.iter().enumerate() {
            let n = sizes.get(i).copied().unwrap_or(0) as usize;
            out.push(',');
            out.push_str(&p.newline(2));
            let v = values.get(i).map_or_else(|| "0".to_string(), |v| shown(itn, v, flag_ty));
            out.push_str(&format!("{v}: {}", p.successor_typed_args(ssa, *b, &self.case_operands[at..at + n])));
            at += n;
        }
        // 没有分支时 `]` 紧跟 default（同 MLIR）
        if self.case_values.is_some() {
            out.push_str(&p.newline(0));
        }
        out.push(']');
        out.push_str(&p.attr_dict(itn, &self.attrs, &["operandSegmentSizes"]));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(itn: &Interners, w: u32, s: Signedness) -> Ty {
        itn.ty(mlircontext::TypeData::Integer { signedness: s, width: w })
    }

    #[test]
    fn case_value_forms() {
        let itn = &Interners::default();
        let (i1, i8, i32, ui8, si8) = (Ty::I1, Ty::I8, Ty::I32, int(itn, 8, Signedness::Unsigned), int(itn, 8, Signedness::Signed));
        // 存储：i1 是 true/false，无符号存无符号值，其余存有符号值（超出位宽先截断）
        assert_eq!(stored(itn, 1, i1), "true");
        assert_eq!(stored(itn, 0, i1), "false");
        assert_eq!(stored(itn, 200, i8), "-56");
        assert_eq!(stored(itn, -1, i8), "-1");
        assert_eq!(stored(itn, -1, ui8), "255");
        assert_eq!(stored(itn, -1, si8), "-1");
        assert_eq!(stored(itn, -7, i32), "-7");
        assert_eq!(stored(itn, 4294967289, i32), "-7");
        // 打印：零扩展
        assert_eq!(shown(itn, "true", i1), "1");
        assert_eq!(shown(itn, "-56", i8), "200");
        assert_eq!(shown(itn, "-7", i32), "4294967289");
        assert_eq!(shown(itn, "255", ui8), "255");
        assert_eq!(shown(itn, "-1", si8), "255");
        assert_eq!(shown(itn, "5", i8), "5");
    }
}
