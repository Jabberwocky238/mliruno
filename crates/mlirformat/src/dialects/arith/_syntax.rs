use super::*;

macro_rules! predicates {
    ($($(#[$m:meta])* $ty:ident { $($case:ident $(= $kw:literal)?),* $(,)? })*) => {$(
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, mlir::Cases)]
        #[allow(non_camel_case_types)]
        pub enum $ty { $($(#[serde(rename = $kw)])? $case),* }
    )*};
}

predicates! {
    CmpIPredicate { eq, ne, slt, sle, sgt, sge, ult, ule, ugt, uge }
    CmpFPredicate {
        AlwaysFalse = "false", oeq, ogt, oge, olt, ole, one, ord, ueq, ugt, uge, ult, ule, une, uno, AlwaysTrue = "true",
    }
}
