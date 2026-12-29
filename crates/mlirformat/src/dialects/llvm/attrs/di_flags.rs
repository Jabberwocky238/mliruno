use crate::mlir;

/// 调试信息条目的标志；只作参数，不单独写成属性
#[mlir::attr(
    "llvm.di_flags",
    format = "$value",
    bits = "|"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DIFlags {
    Zero = 0,
    Bit0 = 1,
    Bit1 = 2,
    Private = 1,
    Protected = 2,
    Public = 3,
    FwdDecl = 4,
    AppleBlock = 8,
    ReservedBit4 = 16,
    Virtual = 32,
    Artificial = 64,
    Explicit = 128,
    Prototyped = 256,
    ObjcClassComplete = 512,
    ObjectPointer = 1024,
    Vector = 2048,
    StaticMember = 4096,
    LValueReference = 8192,
    RValueReference = 16384,
    ExportSymbols = 32768,
    SingleInheritance = 65536,
    MultipleInheritance = 65536,
    VirtualInheritance = 65536,
    IntroducedVirtual = 262144,
    BitField = 524288,
    NoReturn = 1048576,
    TypePassByValue = 4194304,
    TypePassByReference = 8388608,
    EnumClass = 16777216,
    Thunk = 33554432,
    NonTrivial = 67108864,
    BigEndian = 134217728,
    LittleEndian = 268435456,
    AllCallsDescribed = 536870912,
}
