use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Context;

use crate::{Cursor, ParseError, Printer, mlir};

/// DWARF 表达式：`#llvm.di_expression<[DW_OP_plus_uconst(8), DW_OP_deref]>`
#[mlir::attr(
    "llvm.di_expression",
    format = "`<` di_ops($operations) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DIExpression {
    pub operations: Vec<String>,
}

/// 指令 `di_ops`：`[操作, 操作(参数, ..)]`；没有操作时什么都不写
impl Cursor<'_, '_> {
    pub(crate) fn di_ops(&mut self) -> Result<Vec<String>, ParseError> {
        self.opt_list("[", "]", |p| {
            let op = p.ident()?;
            let args = p.opt_list("(", ")", |p| {
                p.ws();
                Ok(if p.peek().is_some_and(|c| c.is_ascii_digit()) { format!("{}", p.number::<u64>()?) } else { String::from(p.ident()?) })
            })?;
            Ok(if args.is_empty() { String::from(op) } else { format!("{op}({})", args.join(", ")) })
        })
    }
}

impl Printer<'_> {
    pub(crate) fn di_ops(_: &Context, ops: &[String]) -> String {
        if ops.is_empty() { String::new() } else { format!("[{}]", ops.join(", ")) }
    }
}
