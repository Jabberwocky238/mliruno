use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Context;

use crate::{Cases, Cursor, ParseError, mlir};
use crate::dialects::xegpu::MemorySpace;

/// `#xegpu.block_tdesc_attr<array_length = 2 : i64>`；各项等于缺省值时不写
#[mlir::attr("xegpu.block_tdesc_attr")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockTensorDesc {
    pub memory_space: MemorySpace,
    pub array_length: i64,
    pub boundary_check: bool,
}

impl Default for BlockTensorDesc {
    fn default() -> Self {
        Self { memory_space: MemorySpace::global, array_length: 1, boundary_check: true }
    }
}

impl BlockTensorDesc {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let mut b = Self::default();
        p.list(">", |p| {
            let key = p.ident()?;
            p.expect("=")?;
            match key {
                "memory_space" => b.memory_space = Cursor::parse_case(p, false)?,
                "array_length" => {
                    let a = p.attr()?;
                    let Some(n) = p.ctx().attr_data(a).as_i64() else { return p.err("expected integer") };
                    b.array_length = n;
                }
                "boundary_check" => b.boundary_check = p.bool_word()?,
                _ => return p.err(format!("unknown parameter `{key}`")),
            }
            Ok(())
        })?;
        Ok(b)
    }

    fn print(&self, _: &Context, out: &mut String) {
        let d = Self::default();
        let mut xs = Vec::new();
        if self.memory_space != d.memory_space {
            xs.push(format!("memory_space = {}", self.memory_space.word()));
        }
        if self.array_length != d.array_length {
            xs.push(format!("array_length = {} : i64", self.array_length));
        }
        if !self.boundary_check {
            xs.push(String::from("boundary_check = false"));
        }
        out.push_str(&format!("<{}>", xs.join(", ")));
    }
}
