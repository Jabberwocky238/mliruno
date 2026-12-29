use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Ty};

use crate::{Cursor, ParseError, Printer, mlir};
use crate::dialects::quant::QuantParams;
use super::{Storage, expressed, float};

/// `!quant.uniform<..>`：每层 `<i8:f32, 2.0:10>`、每通道 `<i8:f32:1, {2.0:10,3.0}>`、
/// sub-channel `<i8:f32:{0:1, 1:2}, {{2.0, 3.0}}>`
#[mlir::ty("quant.uniform")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UniformQuantized {
    pub signed: bool,
    pub storage: Ty,
    /// 存储值的范围；与存储类型的缺省范围相同的为 `None`
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub expressed: Ty,
    /// 每通道的通道轴
    pub axis: Option<i64>,
    /// sub-channel 的各维与块大小，依次成对
    pub blocks: Option<Vec<i64>>,
    /// sub-channel 参数表的形状
    pub shape: Vec<i64>,
    pub scales: Vec<String>,
    pub zeros: Vec<i64>,
}

impl UniformQuantized {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let s = Storage::parse(p)?;
        p.expect(":")?;
        let expressed = expressed(p)?;
        let mut q = Self { signed: s.signed, storage: s.ty, min: s.bounds.map(|b| b.0), max: s.bounds.map(|b| b.1), expressed, axis: None, blocks: None, shape: Vec::new(), scales: Vec::new(), zeros: Vec::new() };
        if p.eat(":") {
            if p.eat("{") {
                let pairs = p.list("}", |p| {
                    let dim = p.signed()?;
                    p.expect(":")?;
                    Ok([dim, p.signed()?])
                })?;
                q.blocks = Some(pairs.concat());
            } else {
                q.axis = Some(p.signed()?);
            }
        }
        p.expect(",")?;
        if q.axis.is_none() && q.blocks.is_none() {
            q.param(p)?;
        } else {
            p.expect("{")?;
            let mut shape = Vec::new();
            q.nested(p, 0, &mut shape)?;
            if q.blocks.is_some() {
                q.shape = shape;
            } else if shape.len() != 1 {
                return p.err("expected floating point literal");
            }
        }
        p.expect(">")?;
        Ok(q)
    }

    /// `scale[:zero_point]`
    fn param(&mut self, p: &mut Cursor<'_, '_>) -> Result<(), ParseError> {
        self.scales.push(float(p)?);
        self.zeros.push(if p.eat(":") { p.signed()? } else { 0 });
        Ok(())
    }

    /// `{` 之后嵌套的参数表：每层一维，各维等长
    fn nested(&mut self, p: &mut Cursor<'_, '_>, depth: usize, shape: &mut Vec<i64>) -> Result<(), ParseError> {
        if shape.len() == depth {
            shape.push(0);
        }
        let mut n = 0;
        loop {
            if p.eat("{") {
                self.nested(p, depth + 1, shape)?;
            } else {
                self.param(p)?;
            }
            n += 1;
            if !p.eat(",") {
                break;
            }
        }
        p.expect("}")?;
        if shape[depth] != 0 && shape[depth] != n {
            return p.err("tensor literal is invalid; ranks are not consistent between elements");
        }
        shape[depth] = n;
        Ok(())
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}:{}", Storage::text(ctx, self.signed, self.storage, (self.min, self.max)), Printer::type_text(ctx, self.expressed)));
        let params: Vec<String> = self.scales.iter().zip(&self.zeros).map(|(s, z)| if *z == 0 { s.clone() } else { format!("{s}:{z}") }).collect();
        if let Some(b) = &self.blocks {
            let blocks: Vec<String> = b.chunks(2).map(|b| format!("{}:{}", b[0], b[b.len() - 1])).collect();
            out.push_str(&format!(":{{{}}}, ", blocks.join(", ")));
            Self::print_nested(&params, &self.shape, out);
        } else if let Some(a) = self.axis {
            out.push_str(&format!(":{a}, {{{}}}", params.join(",")));
        } else {
            out.push_str(&format!(", {}", params.join(",")));
        }
        out.push('>');
    }

    fn print_nested(params: &[String], shape: &[i64], out: &mut String) {
        let Some((&n, inner)) = shape.split_first() else { return out.push_str(&params.concat()) };
        let step = params.len() / usize::try_from(n).unwrap_or(1).max(1);
        out.push('{');
        for (i, part) in params.chunks(step.max(1)).enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            Self::print_nested(part, inner, out);
        }
        out.push('}');
    }

    /// 量化参数的排布
    pub fn params(&self) -> QuantParams {
        let index = |n: i64| usize::try_from(n).unwrap_or(usize::MAX);
        let mut ps: Vec<(String, i64)> = self.scales.iter().cloned().zip(self.zeros.iter().copied()).collect();
        if let Some(b) = &self.blocks {
            return QuantParams::Sub(b.chunks_exact(2).map(|b| (index(b[0]), b[1])).collect(), self.shape.clone(), ps);
        }
        if let Some(a) = self.axis {
            return QuantParams::Axis(index(a), ps);
        }
        let (s, z) = ps.pop().unwrap_or_default();
        QuantParams::Layer(s, z)
    }

    /// 存储类型的位宽
    pub fn width(&self, ctx: &Context) -> u32 {
        Storage::width(ctx, self.storage).unwrap_or(0)
    }
}
