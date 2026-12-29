use crate::mlir;

/// 上游 `PrintPunctuation`：`#vector.punctuation<no_punctuation>`
#[mlir::attr(
    "vector.punctuation",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum PrintPunctuation {
    no_punctuation,
    newline,
    comma,
    open,
    close,
}
