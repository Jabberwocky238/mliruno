//! emitc 方言（按上游 EmitC.td 由 scripts/port/td_dialect.py 生成，op 由 `#[mlir::op]` 生成；上游手写 parse/print 的 op 手写
//! IRParse/IRPrint）。注册哪些 op 由使用者负责。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

#[allow(unused_imports)]
use mlircontext::{Attr, AttrData, BlockId, Context, RegionId, StaticSingleAssignment, Ty, TypeData, ValueId, Dim, ShapedKind, TypeTrait};

use crate::ir::Args;
#[allow(unused_imports)]
use crate::{Const, Cursor, IRParse, IRPrint, mlir, ParseError, Printer};
use crate::Scalar;

mod attrs;
pub use attrs::OpaqueAttr;
mod types;
pub use types::{ArrayType, LValueType, OpaqueType, PointerType, PtrDiffTType, SignedSizeTType, SizeTType};

#[mlir::dialect(
    "emitc",
    types(
        ArrayType,
        LValueType,
        OpaqueType,
        PointerType,
        PtrDiffTType,
        SignedSizeTType,
        SizeTType
    ),
    attrs(OpaqueAttr)
)]
pub struct EmitcDialect;

impl EmitcDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Emitc)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AddOp>();
        d.register_op::<AddressOfOp>();
        d.register_op::<AssignOp>();
        d.register_op::<BitwiseAndOp>();
        d.register_op::<BitwiseLeftShiftOp>();
        d.register_op::<BitwiseNotOp>();
        d.register_op::<BitwiseOrOp>();
        d.register_op::<BitwiseRightShiftOp>();
        d.register_op::<BitwiseXorOp>();
        d.register_op::<CallOp>();
        d.register_op::<CallOpaqueOp>();
        d.register_op::<CastOp>();
        d.register_op::<ClassOp>();
        d.register_op::<CmpOp>();
        d.register_op::<ConditionalOp>();
        d.register_op::<ConstantOp>();
        d.register_op::<DeclareFuncOp>();
        d.register_op::<DereferenceOp>();
        d.register_op::<DivOp>();
        d.register_op::<DoOp>();
        d.register_op::<ExpressionOp>();
        d.register_op::<FieldOp>();
        d.register_op::<FileOp>();
        d.register_op::<ForOp>();
        d.register_op::<FuncOp>();
        d.register_op::<GetFieldOp>();
        d.register_op::<GetGlobalOp>();
        d.register_op::<GlobalOp>();
        d.register_op::<IfOp>();
        d.register_op::<IncludeOp>();
        d.register_op::<LiteralOp>();
        d.register_op::<LoadOp>();
        d.register_op::<LogicalAndOp>();
        d.register_op::<LogicalNotOp>();
        d.register_op::<LogicalOrOp>();
        d.register_op::<MemberCallOpaqueOp>();
        d.register_op::<MemberOfPtrOp>();
        d.register_op::<MemberOp>();
        d.register_op::<MulOp>();
        d.register_op::<RemOp>();
        d.register_op::<ReturnOp>();
        d.register_op::<SubOp>();
        d.register_op::<SubscriptOp>();
        d.register_op::<SwitchOp>();
        d.register_op::<UnaryMinusOp>();
        d.register_op::<UnaryPlusOp>();
        d.register_op::<VariableOp>();
        d.register_op::<VerbatimOp>();
        d.register_op::<YieldOp>();
        d
    }
}

mod add;
mod address_of;
mod assign;
mod bitwise_and;
mod bitwise_left_shift;
mod bitwise_not;
mod bitwise_or;
mod bitwise_right_shift;
mod bitwise_xor;
mod call;
mod call_opaque;
mod cast;
mod class;
mod cmp;
mod conditional;
mod constant;
mod declare_func;
mod dereference;
mod div;
mod do_;
mod expression;
mod field;
mod file;
mod for_;
mod func;
mod get_field;
mod get_global;
mod global;
mod if_;
mod include;
mod literal;
mod load;
mod logical_and;
mod logical_not;
mod logical_or;
mod member_call_opaque;
mod member_of_ptr;
mod member;
mod mul;
mod rem;
mod return_;
mod sub;
mod subscript;
mod switch;
mod unary_minus;
mod unary_plus;
mod variable;
mod verbatim;
mod yield_;

pub use add::AddOp;
pub use address_of::AddressOfOp;
pub use assign::AssignOp;
pub use bitwise_and::BitwiseAndOp;
pub use bitwise_left_shift::BitwiseLeftShiftOp;
pub use bitwise_not::BitwiseNotOp;
pub use bitwise_or::BitwiseOrOp;
pub use bitwise_right_shift::BitwiseRightShiftOp;
pub use bitwise_xor::BitwiseXorOp;
pub use call::CallOp;
pub use call_opaque::CallOpaqueOp;
pub use cast::CastOp;
pub use class::ClassOp;
pub use cmp::CmpOp;
pub use conditional::ConditionalOp;
pub use constant::ConstantOp;
pub use declare_func::DeclareFuncOp;
pub use dereference::DereferenceOp;
pub use div::DivOp;
pub use do_::DoOp;
pub use expression::ExpressionOp;
pub use field::FieldOp;
pub use file::FileOp;
pub use for_::ForOp;
pub use func::FuncOp;
pub use get_field::GetFieldOp;
pub use get_global::GetGlobalOp;
pub use global::GlobalOp;
pub use if_::IfOp;
pub use include::IncludeOp;
pub use literal::LiteralOp;
pub use load::LoadOp;
pub use logical_and::LogicalAndOp;
pub use logical_not::LogicalNotOp;
pub use logical_or::LogicalOrOp;
pub use member_call_opaque::MemberCallOpaqueOp;
pub use member_of_ptr::MemberOfPtrOp;
pub use member::MemberOp;
pub use mul::MulOp;
pub use rem::RemOp;
pub use return_::ReturnOp;
pub use sub::SubOp;
pub use subscript::SubscriptOp;
pub use switch::SwitchOp;
pub use unary_minus::UnaryMinusOp;
pub use unary_plus::UnaryPlusOp;
pub use variable::VariableOp;
pub use verbatim::VerbatimOp;
pub use yield_::YieldOp;

/// `emitc.cmp` 的谓词（上游 `EmitC_CmpPredicateAttr`，存为 i64）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum CmpPredicate {
    eq,
    ne,
    lt,
    le,
    gt,
    ge,
    three_way,
}

/// `emitc.class` 的聚合类型关键字（上游 `EmitC_ClassTypeAttr`，存为 i32）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
pub enum ClassType {
    #[case = "class"]
    Class,
    #[case = "struct"]
    Struct,
    #[case = "union"]
    Union,
}

/// `!emitc.lvalue<T>` 的 `T`（`emitc.load` 的结果类型，上游 `LValueType::getValueType`）；不是左值类型时为它本身
fn lvalue_value_type(ctx: &Context, t: Ty) -> Ty {
    LValueType::of(t, ctx).map_or(t, |l| l.value)
}

/// 初值按什么类型读（上游 `getInitializerTypeForGlobal`）：`!emitc.array<..>` 按同形状的 tensor，其余按它本身
fn initializer_type(ctx: &Context, t: Ty) -> Ty {
    let Some(a) = ArrayType::of(t, ctx) else { return t };
    let shape = a.shape.iter().map(|&d| u64::try_from(d).map_or(Dim::Dynamic, |_| Dim::Static(d))).collect();
    ctx.ty(TypeData::Shaped { kind: ShapedKind::Tensor, shape: Some(shape), elem: a.elem, extras: Default::default() })
}

/// `type [= value]`（`emitc.global` / `emitc.field` 的 custom 片段）：初值不写类型，按 [`initializer_type`] 补上
fn parse_type_and_initial_value(ctx: &Context, p: &mut Cursor<'_, '_>) -> Result<(Ty, Option<Attr>), ParseError> {
    let ty = p.ty()?;
    if !p.eat("=") {
        return Ok((ty, None));
    }
    let want = Some(initializer_type(ctx, ty));
    let a = p.attr_bare()?;
    let a = match ctx.attr_data(a) {
        AttrData::Int { ty: None, .. } | AttrData::WideInt { ty: None, .. } | AttrData::Float { ty: None, .. } => Scalar::retyped(ctx, a, want),
        AttrData::Builtin { ty: None, .. } => {
            let a = Scalar::retyped(ctx, a, want);
            Const::of(ctx, a).map_or(a, |c| c.into_attr(ctx))
        }
        _ => a,
    };
    Ok((ty, Some(a)))
}

/// 写 `type [= value]`（初值不写类型，上游 `printAttributeWithoutType`）
fn print_type_and_initial_value(ctx: &Context, ty: Ty, init: Option<Attr>) -> String {
    let ty = Printer::type_text(ctx, ty);
    match init {
        Some(a) => format!("{ty} = {}", Printer::attr_untyped(ctx, a)),
        None => ty,
    }
}
