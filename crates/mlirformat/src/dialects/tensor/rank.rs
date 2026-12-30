use super::*;

#[mlir::op(
    "tensor.rank",
    format = "$tensor attr-dict `:` type($tensor)",
    traits(Pure, AnyTensor(tensor), Index(result))
)]
pub struct RankOp {
    pub tensor: ValueId,
    #[dtype(is = index)]
    pub result: Ty,
}

impl RankOp {
    const NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("rank".into())]);
}
