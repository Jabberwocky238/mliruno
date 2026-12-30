//! `linalg.pack` 与 `linalg.unpack` 共用的写法。

use super::*;

use mlircontext::{Attr, Context, Sym};

/// `%src [padding_value(%p : t)] [outer_dims_perm = [..]] inner_dims_pos = [..] inner_tiles = [..] into %dest {attrs} : t -> u`
#[derive(Default)]
pub(super) struct PackForm {
    pub(super) source: ValueId,
    pub(super) dest: ValueId,
    pub(super) padding: Vec<ValueId>,
    pub(super) inner_tiles: Vec<ValueId>,
    pub(super) outer_dims_perm: Option<Attr>,
    pub(super) inner_dims_pos: Attr,
    pub(super) static_inner_tiles: Attr,
    pub(super) attrs: Vec<(Sym, Attr)>,
}

/// `= [1, 0]` 读成 `array<i64: 1, 0>`
fn dense(p: &mut Cursor<'_, '_>) -> Result<Attr, ParseError> {
    p.expect("=")?;
    p.expect("[")?;
    let values = p.list("]", |p| {
        let neg = p.eat("-");
        let n: u64 = p.number()?;
        Ok(if neg { (n as i64).wrapping_neg() } else { n as i64 })
    })?;
    Ok(p.ctx().attr(AttrData::DenseArray { elem: Ty::I64, values: values.into() }))
}

fn dense_text(ctx: &Context, a: Attr) -> String {
    match ctx.attr_data(a) {
        AttrData::DenseArray { values, .. } => format!("[{}]", values.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(", ")),
        _ => Printer::attr(ctx, a),
    }
}

impl PackForm {
    /// 读出各部分与结果类型（目标是张量时就是它，否则没有结果）
    pub(super) fn read(ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, '_>) -> Result<(Self, Vec<Ty>), ParseError> {
        let mut f = Self { source: p.value(ssa)?, ..Self::default() };
        if p.eat_kw("padding_value") {
            p.expect("(")?;
            f.padding = p.values(ssa)?;
            p.expect(":")?;
            for (&v, t) in f.padding.iter().zip(p.types()?) {
                p.typed(ssa, v, t);
            }
            p.expect(")")?;
        }
        if p.eat_kw("outer_dims_perm") {
            f.outer_dims_perm = Some(dense(p)?);
        }
        p.expect_lit("inner_dims_pos")?;
        f.inner_dims_pos = dense(p)?;
        p.expect_lit("inner_tiles")?;
        p.expect("=")?;
        (f.inner_tiles, f.static_inner_tiles) = p.index_list(ssa, "[", "]")?;
        p.expect_lit("into")?;
        f.dest = p.value(ssa)?;
        f.attrs = p.opt_dict()?;
        p.expect(":")?;
        let source_ty = p.ty()?;
        p.expect("->")?;
        let dest_ty = p.ty()?;
        p.typed(ssa, f.source, source_ty);
        p.typed(ssa, f.dest, dest_ty);
        for v in &f.inner_tiles {
            p.typed(ssa, *v, Ty::INDEX);
        }
        Ok((f, tensor_results(ssa, &[dest_ty])))
    }

    pub(super) fn show(&self, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>, elided: &[&str]) -> String {
        let ctx = ssa.ctx();
        let tys = |vs: &[ValueId]| Printer::tys(ctx, vs.iter().map(|v| ssa.value(*v).ty()));
        let mut out = format!(" {}", p.value(self.source));
        if !self.padding.is_empty() {
            out.push_str(&format!(" padding_value({} : {})", p.values(&self.padding), tys(&self.padding)));
        }
        if let Some(perm) = self.outer_dims_perm {
            out.push_str(&format!(" outer_dims_perm = {}", dense_text(ctx, perm)));
        }
        out.push_str(&format!(" inner_dims_pos = {}", dense_text(ctx, self.inner_dims_pos)));
        out.push_str(&format!(" inner_tiles = {}", p.index_list(ctx, &self.inner_tiles, self.static_inner_tiles, "[", "]")));
        out.push_str(&format!(" into {}", p.value(self.dest)));
        out.push_str(&p.attr_dict(ctx, &self.attrs, elided));
        out.push_str(&format!(" : {} -> {}", tys(&[self.source]), tys(&[self.dest])));
        out
    }
}
