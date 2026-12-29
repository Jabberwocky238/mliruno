use mlircontext::Context;

use crate::{Cursor, ParseError, mlir};

/// 一维的切片 `#sparse_tensor<slice(1, 4, 1)>`（偏移、大小、步长）；`?` 是动态的
#[mlir::attr("sparse_tensor.slice")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DimSlice {
    pub offset: Option<i64>,
    pub size: Option<i64>,
    pub stride: Option<i64>,
}

impl Default for DimSlice {
    fn default() -> Self {
        Self { offset: Some(0), size: None, stride: Some(1) }
    }
}

impl DimSlice {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        let item = |p: &mut Cursor<'_, '_>| if p.eat("?") { Ok(None) } else { p.number().map(Some) };
        p.expect("(")?;
        let offset = item(p)?;
        p.expect(",")?;
        let size = item(p)?;
        p.expect(",")?;
        let stride = item(p)?;
        p.expect(")")?;
        Ok(Self { offset, size, stride })
    }

    fn print(&self, _: &Context, out: &mut String) {
        let text = |x: Option<i64>| x.map_or_else(|| String::from("?"), |x| format!("{x}"));
        out.push_str(&format!("({}, {}, {})", text(self.offset), text(self.size), text(self.stride)));
    }
}
