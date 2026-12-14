use super::*;

/// Description of a device/process grid.
///
/// `shard.grid @name(shape = 2x?x4) {attrs}`（上游 `custom<DimensionList>`：各维用 `x` 连，动态维写 `?`）
#[mlir::op(
    "shard.grid",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Grid(shape))
)]
pub struct GridOp {
    pub sym_name: String,
    #[attr(dense = "i64")]
    pub shape: Attribute<'static>,
}

impl<'a> IRParse<'a> for GridOp {
    fn ir_parse(_: &Context, _: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let sym_name = String::from(p.symbol_name()?);
        p.expect("(")?;
        p.expect("shape")?;
        p.expect("=")?;
        let mut dims = Vec::new();
        // 秩 0 写作 `[]`（上游 `DimensionList`），由校验报错
        if p.eat("[") {
            p.expect("]")?;
        } else if !p.at(b')') {
            loop {
                if p.eat("?") {
                    dims.push(mlircontext::Dim::DYNAMIC);
                } else {
                    // 负的维（上游读得进、由校验报错）
                    let neg = p.eat("-");
                    let n = p.number::<i64>()?;
                    dims.push(if neg { -n } else { n });
                }
                if !p.eat("x") {
                    break;
                }
            }
        }
        p.expect(")")?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(GridOp { sym_name, shape: Attribute::dense_i64(&dims), attrs })
    }
}

impl IRPrint for GridOp {
    fn ir_print(&self, _: &Context, _: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let dims: Vec<String> = self.shape.dense_values().unwrap_or_default().iter().map(|&d| if d == mlircontext::Dim::DYNAMIC { String::from("?") } else { alloc::format!("{d}") }).collect();
        alloc::format!(" {}(shape = {}){}", crate::Printer::symbol_text(&self.sym_name), dims.join("x"), p.attr_dict(&self.attrs, &[]))
    }
}

impl crate::Symbol for GridOp {
    #[inline]
    fn name(&self) -> &str {
        &self.sym_name
    }

    #[inline]
    fn visibility(&self) -> crate::SymbolVisibility {
        crate::SymbolVisibility::Public
    }

    #[inline]
    fn linkage(&self) -> crate::Linkage {
        crate::Linkage::External
    }
}
