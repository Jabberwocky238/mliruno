use super::*;

use mlircontext::{Attr, AttrData, Interners, TypeData};

use super::common::{position_attr, position_of, take, with_props};
use crate::Body;

/// `llvm.switch %v : t, ^default(..) [ c: ^bb(..), .. ] attr-dict`（各分支一行）。
/// 手写：上游格式里有 `custom<SwitchOpCases>`。分支值存成 `dense<[..]> : vector<Nxt>`，打印成有符号数。
#[mlir::op(
    "llvm.switch",
    traits(Pure, IsTerminator, DenseI32ArrayAttr(case_operand_segments), DenseI32ArrayAttr(branch_weights))
)]
pub struct SwitchOp {
    pub value: ValueId,
    #[name = "defaultOperands"]
    pub default_operands: Vec<ValueId>,
    #[name = "caseOperands"]
    pub case_operands: Vec<ValueId>,
    pub case_values: Option<Attr>,
    #[attr(dense = "i32")]
    pub case_operand_segments: Attr,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attr>,
    #[name = "defaultDestination"]
    pub default_destination: BlockId,
    #[name = "caseDestinations"]
    pub case_destinations: Vec<BlockId>,
}

impl<'a> IRParse<'a> for SwitchOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let value = p.value(ssa)?;
        p.expect(":")?;
        let ty = p.ty()?;
        p.typed(ssa, value, ty);
        p.expect(",")?;
        let (default_destination, default_operands) = p.successor_typed_args(ssa)?;
        p.expect("[")?;
        let (mut values, mut segments, mut case_destinations, mut case_operands) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        if !p.eat("]") {
            loop {
                let neg = p.eat("-");
                // 按 u128 读再取负：i64 / i128 的最小值（`-2^127`）的绝对值放不进同宽的有符号数
                let n: u128 = p.number()?;
                values.push(if neg { (n as i128).wrapping_neg() } else { n as i128 });
                p.expect(":")?;
                let (b, vs) = p.successor_typed_args(ssa)?;
                case_destinations.push(b);
                segments.push(vs.len() as i64);
                case_operands.extend(vs);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect("]")?;
        }
        let case_values = if values.is_empty() { None } else { Some(case_values_attr(ssa.cfg().interners(), &values, ty)) };
        let mut attrs = p.opt_dict()?;
        let branch_weights = take(ssa.cfg().interners(), &mut attrs, "branch_weights");
        Ok(SwitchOp {
            value,
            default_operands,
            case_operands,
            case_values,
            case_operand_segments: position_attr(ssa.cfg().interners(), &segments, 32),
            branch_weights,
            default_destination,
            case_destinations,
            attrs,
        })
    }
}

/// 分支值 `dense<[..]> : vector<Nxt>`（同 MLIR：值按 `t` 的位宽截断，按有符号存）
fn case_values_attr(itn: &Interners, values: &[i128], ty: Ty) -> Attr {
    let w = match itn.ty_data(ty) {
        TypeData::Integer { width, .. } => *width,
        _ => 64,
    };
    let stored: Vec<String> = values.iter().map(|&v| signed(v, w).to_string()).collect();
    let body = if stored.iter().all(|v| *v == stored[0]) { alloc::format!("<{}>", stored[0]) } else { alloc::format!("<[{}]>", stored.join(", ")) };
    Body::builtin_attr(itn, "dense", &body, Some(itn.vector(&[values.len() as i64], ty)))
}

/// `v` 截断到 `w` 位后的有符号值
fn signed(v: i128, w: u32) -> i128 {
    if w >= 128 { v } else { (v << (128 - w)) >> (128 - w) }
}

/// 各分支值（`dense<42>` 是 `n` 个 42）
fn case_values(itn: &Interners, a: Option<Attr>, n: usize) -> Vec<String> {
    let Some(AttrData::Builtin { body, .. }) = a.map(|a| itn.attr_data(a)) else { return Vec::new() };
    let inner = itn.sym_str(*body).trim_start_matches('<').trim_end_matches('>').trim();
    match inner.strip_prefix('[') {
        Some(list) => list.trim_end_matches(']').split(',').map(|v| String::from(v.trim())).collect(),
        None => alloc::vec![String::from(inner); n],
    }
}

impl IRPrint for SwitchOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = alloc::format!(" {} : {}, {} [", p.value(self.value), Printer::type_text(ssa.cfg().interners(), ssa.value(self.value).ty()), p.successor_typed_args(ssa, self.default_destination, &self.default_operands));
        out.push_str(&p.newline(0));
        let sizes = position_of(ssa.cfg().interners(), self.case_operand_segments);
        let values = case_values(ssa.cfg().interners(), self.case_values, self.case_destinations.len());
        let mut at = 0;
        for (i, b) in self.case_destinations.iter().enumerate() {
            let n = sizes.get(i).copied().unwrap_or(0) as usize;
            if i > 0 {
                out.push(',');
                out.push_str(&p.newline(0));
            }
            let v = values.get(i).map_or("0", String::as_str);
            out.push_str(&alloc::format!("  {v}: {}", p.successor_typed_args(ssa, *b, &self.case_operands[at..at + n])));
            at += n;
        }
        if !self.case_destinations.is_empty() {
            out.push_str(&p.newline(0));
        }
        out.push(']');
        let dict = with_props(ssa.cfg().interners(), &self.attrs, &[("branch_weights", self.branch_weights)]);
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &dict, &["operandSegmentSizes"]));
        out
    }
}
