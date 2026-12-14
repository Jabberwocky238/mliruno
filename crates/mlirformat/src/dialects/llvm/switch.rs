use super::*;

use super::common::{parse_successor, print_successor, take};

/// `llvm.switch %v : t, ^default(..) [ c: ^bb(..), .. ] attr-dict`（各分支一行）。
/// 手写：上游格式里有 `custom<SwitchOpCases>`。分支值存成 `dense<[..]> : vector<Nxt>`，打印成有符号数。
#[mlir::op(
    "llvm.switch",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, DenseI32ArrayAttr(case_operand_segments), DenseI32ArrayAttr(branch_weights))
)]
pub struct SwitchOp {
    pub value: ValueId,
    #[name = "defaultOperands"]
    pub default_operands: Vec<ValueId>,
    #[name = "caseOperands"]
    pub case_operands: Vec<ValueId>,
    pub case_values: Option<Attribute<'static>>,
    #[attr(dense = "i32")]
    pub case_operand_segments: Attribute<'static>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'static>>,
    #[name = "defaultDestination"]
    pub default_destination: BlockId,
    #[name = "caseDestinations"]
    pub case_destinations: Vec<BlockId>,
}

impl<'a> IRParse<'a> for SwitchOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let value = p.value(ssa)?;
        p.expect(":")?;
        let ty = p.ty()?.into_static();
        p.typed(ssa, value, ty.clone());
        p.expect(",")?;
        let (default_destination, default_operands) = parse_successor(p, ssa)?;
        p.expect("[")?;
        let (mut values, mut segments, mut case_destinations, mut case_operands) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        if !p.eat("]") {
            loop {
                let neg = p.eat("-");
                // 按 u64 读再取负：`-9223372036854775808`（i64 的最小值）的绝对值放不进 i64
                let n: u64 = p.number()?;
                values.push(if neg { (n as i64).wrapping_neg() } else { n as i64 });
                p.expect(":")?;
                let (b, vs) = parse_successor(p, ssa)?;
                case_destinations.push(b);
                segments.push(vs.len() as i64);
                case_operands.extend(vs);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect("]")?;
        }
        let case_values = if values.is_empty() { None } else { Some(case_values_attr(&values, &ty)?) };
        let mut attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        let branch_weights = take(&mut attrs, "branch_weights");
        Ok(SwitchOp {
            value,
            default_operands,
            case_operands,
            case_values,
            case_operand_segments: super::common::position_attr(&segments, 32),
            branch_weights,
            default_destination,
            case_destinations,
            attrs,
        })
    }
}

/// 分支值 `dense<[..]> : vector<Nxt>`（同 MLIR：值按 `t` 的位宽截断，按有符号存）
fn case_values_attr(values: &[i64], ty: &Type<'static>) -> Result<Attribute<'static>, ParseError> {
    let w = ty.int_width().map_or(64, |(w, _)| w);
    let stored: Vec<String> = values.iter().map(|&v| signed(v, w).to_string()).collect();
    let body = if stored.iter().all(|v| *v == stored[0]) { alloc::format!("<{}>", stored[0]) } else { alloc::format!("<[{}]>", stored.join(", ")) };
    let vty = Type::vector(&[values.len() as i64], &[], ty.clone());
    Ok(Attribute::Builtin { name: "dense".into(), body: body.into(), ty: Some(vty) })
}

/// `v` 截断到 `w` 位后的有符号值
fn signed(v: i64, w: u32) -> i64 {
    if w >= 64 { v } else { (v << (64 - w)) >> (64 - w) }
}

/// 各分支值（`dense<42>` 是 `n` 个 42）
fn case_values(a: Option<&Attribute<'_>>, n: usize) -> Vec<String> {
    let Some(Attribute::Builtin { body, .. }) = a else { return Vec::new() };
    let inner = body.trim_start_matches('<').trim_end_matches('>').trim();
    match inner.strip_prefix('[') {
        Some(list) => list.trim_end_matches(']').split(',').map(|v| String::from(v.trim())).collect(),
        None => alloc::vec![String::from(inner); n],
    }
}

impl IRPrint for SwitchOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = alloc::format!(" {} : {}, {} [", p.value(self.value), ssa.value(self.value).ty(), print_successor(p, ssa, self.default_destination, &self.default_operands));
        out.push_str(&p.newline(0));
        let sizes = super::common::position_of(&self.case_operand_segments);
        let values = case_values(self.case_values.as_ref(), self.case_destinations.len());
        let mut at = 0;
        for (i, b) in self.case_destinations.iter().enumerate() {
            let n = sizes.get(i).copied().unwrap_or(0) as usize;
            if i > 0 {
                out.push(',');
                out.push_str(&p.newline(0));
            }
            let v = values.get(i).map_or("0", String::as_str);
            out.push_str(&alloc::format!("  {v}: {}", print_successor(p, ssa, *b, &self.case_operands[at..at + n])));
            at += n;
        }
        if !self.case_destinations.is_empty() {
            out.push_str(&p.newline(0));
        }
        out.push(']');
        let dict = super::common::with_props(&self.attrs, &[("branch_weights", self.branch_weights.clone())]);
        out.push_str(&p.attr_dict(&dict, &["operandSegmentSizes"]));
        out
    }
}
