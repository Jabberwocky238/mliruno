//! ml_program 方言：ML 程序的全局量（`global` 与读写）、函数（`func` / `subgraph`）与顺序令牌（`token`）。
//! 注册哪些 op 由使用者负责：`MlProgramDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, Extended, FunctionType, Interners, IntoStatic, NamedAttr, RegionId, Str, Ty, Type, TypeData, ValueId};

#[allow(unused_imports)]
use crate::function::{parse_args, parse_results, per_value, print_args, print_results};
#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

mod constraints;
#[cfg(test)]
mod test_verify;
#[allow(unused_imports)]
use constraints::{ImmutableHasValue, MLProgram_TokenType, OutputMatchesSubgraph, ReturnMatchesFunc};

#[mlir::dialect("ml_program")]
pub struct MlProgramDialect;

impl MlProgramDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(MlProgram)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<FuncOp>();
        d.register_op::<GlobalOp>();
        d.register_op::<GlobalLoadOp>();
        d.register_op::<GlobalLoadConstOp>();
        d.register_op::<GlobalLoadGraphOp>();
        d.register_op::<GlobalStoreOp>();
        d.register_op::<GlobalStoreGraphOp>();
        d.register_op::<SubgraphOp>();
        d.register_op::<OutputOp>();
        d.register_op::<ReturnOp>();
        d.register_op::<TokenOp>();
        d
    }
}

/// `!ml_program.token`
fn token_type(itn: &Interners) -> Ty {
    itn.ty(TypeData::Extended { name: itn.sym("ml_program.token"), body: None, params: Default::default() })
}

/// `custom<SymbolVisibility>`：必须写 `public` / `private` / `nested` 之一
fn parse_visibility(p: &mut Cursor<'_, '_>) -> Result<String, ParseError> {
    for v in ["public", "private", "nested"] {
        if p.eat_kw(v) {
            return Ok(String::from(v));
        }
    }
    p.err("expected 'public', 'private', or 'nested'")
}

/// `custom<TokenOrdering>`：`ordering(() -> !ml_program.token)`、`ordering(%a, %b -> !ml_program.token)`；
/// 返回 (消耗的令牌, 是否产出令牌)
fn parse_ordering<'a>(ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<(alloc::vec::Vec<ValueId>, Option<Ty>), ParseError> {
    if !p.eat_kw("ordering") {
        return Ok((alloc::vec::Vec::new(), None));
    }
    p.expect("(")?;
    let consume = if p.eat("(") {
        p.expect(")")?;
        alloc::vec::Vec::new()
    } else {
        p.values(ssa)?
    };
    for &v in &consume {
        let t = token_type(ssa.interners());
        p.typed(ssa, v, t);
    }
    p.expect("->")?;
    let produce = p.ty()?;
    p.expect(")")?;
    Ok((consume, Some(produce)))
}

fn print_ordering(itn: &Interners, p: &Printer<'_>, consume: &[ValueId], produce: Option<Ty>) -> String {
    if consume.is_empty() && produce.is_none() {
        return String::new();
    }
    let mut out = String::from(" ordering(");
    if consume.is_empty() {
        out.push_str("()");
    } else {
        out.push_str(&p.values(consume));
    }
    if let Some(t) = produce {
        out.push_str(&format!(" -> {t}", t = Printer::type_text(itn, t)));
    }
    out.push(')');
    out
}

mod func;
mod global;
mod global_load;
mod global_load_const;
mod global_load_graph;
mod global_store;
mod global_store_graph;
mod output;
mod return_;
mod subgraph;
mod token;

pub use func::FuncOp;
pub use global::GlobalOp;
pub use global_load::GlobalLoadOp;
pub use global_load_const::GlobalLoadConstOp;
pub use global_load_graph::GlobalLoadGraphOp;
pub use global_store::GlobalStoreOp;
pub use global_store_graph::GlobalStoreGraphOp;
pub use output::OutputOp;
pub use return_::ReturnOp;
pub use subgraph::SubgraphOp;
pub use token::TokenOp;
