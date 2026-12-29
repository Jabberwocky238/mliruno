use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Context, Ty, TypeTrait};

use crate::{Cursor, ParseError, mlir};
use crate::traits::LlvmTy;
use crate::dialects::llvm::LlvmVoid;

/// `!llvm.func<ret (args, ...)>`
#[mlir::ty("llvm.func")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlvmFunc {
    pub inputs: Vec<Ty>,
    /// 写成 `void` 的为 `None`
    pub result: Option<Ty>,
    pub variadic: bool,
}

impl LlvmFunc {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let result = LlvmTy::parse(p)?;
        let result = LlvmVoid::of(result, p.ctx()).is_none().then_some(result);
        p.expect("(")?;
        let (mut inputs, mut variadic) = (Vec::new(), false);
        if !p.eat(")") {
            loop {
                if p.eat("...") {
                    variadic = true;
                    p.expect(")")?;
                    break;
                }
                inputs.push(LlvmTy::parse(p)?);
                if !p.eat(",") {
                    p.expect(")")?;
                    break;
                }
            }
        }
        p.expect(">")?;
        Ok(Self { inputs, result, variadic })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        let mut args: Vec<String> = self.inputs.iter().map(|&t| LlvmTy::text(ctx, t)).collect();
        if self.variadic {
            args.push(String::from("..."));
        }
        let ret = self.result.map_or_else(|| String::from("void"), |t| LlvmTy::text(ctx, t));
        out.push_str(&format!("<{ret} ({})>", args.join(", ")));
    }
}
