//! llvm 方言的枚举属性（自旧 mliruno `_types.rs` 搬入；关键字与整数取值同上游 `LLVMEnums.td`）。

use crate::mlir;

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64")]
pub enum AsmDialect {
    #[case = "att"]
    Att,
    #[case = "intel"]
    Intel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64")]
pub enum AtomicBinOp {
    #[case = "xchg"]
    Xchg,
    #[case = "add"]
    Add,
    #[case = "sub"]
    Sub,
    #[case = "_and"]
    And,
    #[case = "nand"]
    Nand,
    #[case = "_or"]
    Or,
    #[case = "_xor"]
    Xor,
    #[case = "max"]
    Max,
    #[case = "min"]
    Min,
    #[case = "umax"]
    Umax,
    #[case = "umin"]
    Umin,
    #[case = "fadd"]
    Fadd,
    #[case = "fsub"]
    Fsub,
    #[case = "fmax"]
    Fmax,
    #[case = "fmin"]
    Fmin,
    #[case = "uinc_wrap"]
    UincWrap,
    #[case = "udec_wrap"]
    UdecWrap,
    #[case = "usub_cond"]
    UsubCond,
    #[case = "usub_sat"]
    UsubSat,
    #[case = "fmaximum"]
    Fmaximum,
    #[case = "fminimum"]
    Fminimum,
    #[case = "fmaximumnum"]
    Fmaximumnum,
    #[case = "fminimumnum"]
    Fminimumnum,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64")]
pub enum AtomicOrdering {
    #[case = "not_atomic"]
    NotAtomic,
    #[case = "unordered"]
    Unordered,
    #[case = "monotonic"]
    Monotonic,
    #[case = "acquire"]
    Acquire = 4,
    #[case = "release"]
    Release,
    #[case = "acq_rel"]
    AcqRel,
    #[case = "seq_cst"]
    SeqCst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64")]
pub enum Comdat {
    #[case = "any"]
    Any,
    #[case = "exactmatch"]
    Exactmatch,
    #[case = "largest"]
    Largest,
    #[case = "nodeduplicate"]
    Nodeduplicate,
    #[case = "samesize"]
    Samesize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64")]
pub enum FCmpPredicate {
    #[case = "_false"]
    False,
    #[case = "oeq"]
    Oeq,
    #[case = "ogt"]
    Ogt,
    #[case = "oge"]
    Oge,
    #[case = "olt"]
    Olt,
    #[case = "ole"]
    Ole,
    #[case = "one"]
    One,
    #[case = "ord"]
    Ord,
    #[case = "ueq"]
    Ueq,
    #[case = "ugt"]
    Ugt,
    #[case = "uge"]
    Uge,
    #[case = "ult"]
    Ult,
    #[case = "ule"]
    Ule,
    #[case = "une"]
    Une,
    #[case = "uno"]
    Uno,
    #[case = "_true"]
    True,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64")]
pub enum FPExceptionBehavior {
    #[case = "ignore"]
    Ignore,
    #[case = "maytrap"]
    Maytrap,
    #[case = "strict"]
    Strict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64")]
pub enum ICmpPredicate {
    #[case = "eq"]
    Eq,
    #[case = "ne"]
    Ne,
    #[case = "slt"]
    Slt,
    #[case = "sle"]
    Sle,
    #[case = "sgt"]
    Sgt,
    #[case = "sge"]
    Sge,
    #[case = "ult"]
    Ult,
    #[case = "ule"]
    Ule,
    #[case = "ugt"]
    Ugt,
    #[case = "uge"]
    Uge,
}

impl ICmpPredicate {
    /// 两个 `w` 位整数（位模式 `a` / `b` 的低 `w` 位）比较的结果；有符号比较按 `w` 位符号扩展
    pub fn holds(self, a: u64, b: u64, w: u32) -> bool {
        let signed = |v: u64| if w >= 64 { v as i64 } else { ((v << (64 - w)) as i64) >> (64 - w) };
        let (sa, sb) = (signed(a), signed(b));
        match self {
            Self::Eq => a == b,
            Self::Ne => a != b,
            Self::Slt => sa < sb,
            Self::Sle => sa <= sb,
            Self::Sgt => sa > sb,
            Self::Sge => sa >= sb,
            Self::Ult => a < b,
            Self::Ule => a <= b,
            Self::Ugt => a > b,
            Self::Uge => a >= b,
        }
    }

    /// 取反的谓词：`!(a p b)` = `a p' b`
    pub const fn inverse(self) -> Self {
        match self {
            Self::Eq => Self::Ne,
            Self::Ne => Self::Eq,
            Self::Slt => Self::Sge,
            Self::Sge => Self::Slt,
            Self::Sle => Self::Sgt,
            Self::Sgt => Self::Sle,
            Self::Ult => Self::Uge,
            Self::Uge => Self::Ult,
            Self::Ule => Self::Ugt,
            Self::Ugt => Self::Ule,
        }
    }

    /// `i1` 上与之等价的无符号谓词（`i1` 为 0 / 1：有符号次序（1 即 -1）恰与无符号相反）；无符号与相等谓词不变
    pub const fn bool_unsigned(self) -> Self {
        match self {
            Self::Slt => Self::Ugt,
            Self::Sle => Self::Uge,
            Self::Sgt => Self::Ult,
            Self::Sge => Self::Ule,
            p => p,
        }
    }

    /// 两边对调后的谓词：`a p b` = `b p' a`
    pub const fn swapped(self) -> Self {
        match self {
            Self::Eq => Self::Eq,
            Self::Ne => Self::Ne,
            Self::Slt => Self::Sgt,
            Self::Sgt => Self::Slt,
            Self::Sle => Self::Sge,
            Self::Sge => Self::Sle,
            Self::Ult => Self::Ugt,
            Self::Ugt => Self::Ult,
            Self::Ule => Self::Uge,
            Self::Uge => Self::Ule,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64")]
pub enum RoundingMode {
    #[case = "towardzero"]
    Towardzero,
    #[case = "tonearest"]
    Tonearest,
    #[case = "upward"]
    Upward,
    #[case = "downward"]
    Downward,
    #[case = "tonearestaway"]
    Tonearestaway,
    #[case = "dynamic"]
    Dynamic = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64")]
pub enum UnnamedAddr {
    #[case = ""]
    None,
    #[case = "local_unnamed_addr"]
    LocalUnnamedAddr,
    #[case = "unnamed_addr"]
    UnnamedAddr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64")]
pub enum Visibility {
    #[case = ""]
    Default,
    #[case = "hidden"]
    Hidden,
    #[case = "protected"]
    Protected,
}
