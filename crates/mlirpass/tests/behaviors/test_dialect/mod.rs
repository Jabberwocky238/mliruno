//! test 方言：只在测试里，用来检验行为（behavior）与 trait 位能否由外部方言接入、接入后是否生效。
//! 每个 op 只为一个检验点而设；行为由测试按需登记进 pass 的表，trait 位写在 op 的 `traits(..)` 里。

mod absorb;
mod add;
mod affine_scope;
mod alloca;
mod always;
mod buffer_read;
mod buffer_write;
mod clamp;
mod comm;
mod cond;
mod cond_br;
mod constant;
mod copy;
mod div;
mod ew;
mod ew_no_elementwise;
mod ew_no_scalarizable;
mod ew_no_tensorizable;
mod ew_no_vectorizable;
mod exec;
mod fadd;
mod graph;
mod idem;
mod if_;
mod isolated;
mod load;
mod multi;
mod neg;
mod recursive;
mod ret;
mod scope;
mod store;
mod structured;
mod symtab;
mod tensor_read;
mod tensor_write;
mod term;
mod use_;
mod yield_;

use mlirformat::mlir;

pub use absorb::Absorb;
pub use add::Add;
pub use affine_scope::AffineScope;
pub use alloca::Alloca;
pub use always::Always;
pub use buffer_read::BufferRead;
pub use buffer_write::BufferWrite;
pub use clamp::Clamp;
pub use comm::Comm;
pub use cond::Cond;
pub use cond_br::CondBr;
pub use constant::Constant;
pub use copy::Copy;
pub use div::Div;
pub use ew::Ew;
pub use ew_no_elementwise::EwNoElementwise;
pub use ew_no_scalarizable::EwNoScalarizable;
pub use ew_no_tensorizable::EwNoTensorizable;
pub use ew_no_vectorizable::EwNoVectorizable;
pub use exec::Exec;
pub use fadd::FAdd;
pub use graph::Graph;
pub use idem::Idem;
pub use if_::If;
pub use isolated::Isolated;
pub use load::Load;
pub use multi::Multi;
pub use neg::Neg;
pub use recursive::Recursive;
pub use ret::Ret;
pub use scope::Scope;
pub use store::Store;
pub use structured::Structured;
pub use symtab::SymTab;
pub use tensor_read::TensorRead;
pub use tensor_write::TensorWrite;
pub use term::Term;
pub use use_::Use;
pub use yield_::Yield;

#[mlir::dialect("test")]
pub struct TestDialect;

impl TestDialect {
    /// 注册了全部 test op 的方言
    pub fn all() -> Self {
        use mlirformat::Dialect as _;
        let mut d = Self::default();
        d.register_op::<Div>();
        d.register_op::<Always>();
        d.register_op::<Cond>();
        d.register_op::<Recursive>();
        d.register_op::<Structured>();
        d.register_op::<Add>();
        d.register_op::<Constant>();
        d.register_op::<Absorb>();
        d.register_op::<Idem>();
        d.register_op::<Neg>();
        d.register_op::<Comm>();
        d.register_op::<CondBr>();
        d.register_op::<If>();
        d.register_op::<Yield>();
        d.register_op::<Clamp>();
        d.register_op::<Copy>();
        d.register_op::<Alloca>();
        d.register_op::<Load>();
        d.register_op::<Store>();
        d.register_op::<Exec>();
        d.register_op::<TensorRead>();
        d.register_op::<TensorWrite>();
        d.register_op::<BufferRead>();
        d.register_op::<BufferWrite>();
        d.register_op::<FAdd>();
        d.register_op::<Ew>();
        d.register_op::<EwNoElementwise>();
        d.register_op::<EwNoScalarizable>();
        d.register_op::<EwNoTensorizable>();
        d.register_op::<EwNoVectorizable>();
        d.register_op::<Isolated>();
        d.register_op::<Graph>();
        d.register_op::<Term>();
        d.register_op::<Ret>();
        d.register_op::<Use>();
        d.register_op::<Scope>();
        d.register_op::<SymTab>();
        d.register_op::<AffineScope>();
        d.register_op::<Multi>();
        d
    }
}
