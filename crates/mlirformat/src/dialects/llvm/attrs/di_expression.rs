use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Context;

use crate::{Cursor, ParseError, mlir};

/// DWARF 表达式：`#llvm.di_expression<[DW_OP_plus_uconst(8), DW_OP_deref]>`
#[mlir::attr("llvm.di_expression")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DIExpression {
    pub operations: Vec<String>,
}

impl DIExpression {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let mut operations = Vec::new();
        if p.eat("[") {
            loop {
                let mut op = String::from(p.ident()?);
                if p.eat("(") {
                    let mut args = Vec::new();
                    loop {
                        p.ws();
                        args.push(if p.peek().is_some_and(|c| c.is_ascii_digit()) { format!("{}", p.number::<u64>()?) } else { String::from(p.ident()?) });
                        if !p.eat(",") {
                            break;
                        }
                    }
                    p.expect(")")?;
                    op.push_str(&format!("({})", args.join(", ")));
                }
                operations.push(op);
                if !p.eat(",") {
                    break;
                }
            }
            p.expect("]")?;
        }
        p.expect(">")?;
        Ok(Self { operations })
    }

    fn print(&self, _: &Context, out: &mut String) {
        if self.operations.is_empty() {
            out.push_str("<>");
        } else {
            out.push_str(&format!("<[{}]>", self.operations.join(", ")));
        }
    }
}
