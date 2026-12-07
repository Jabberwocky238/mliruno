# Contributing to this Book

- The book lives in `mdbook/` at the repository root. English (`mdbook/src/`) is the default;
  Chinese (`mdbook/zh-CN/src/`) mirrors it file by file. When you change a page, change both.
- Build: `mdbook build mdbook` (English → `mdbook/book/`) and `mdbook build mdbook/zh-CN`
  (Chinese → `mdbook/book/zh-CN/`). Preview with `mdbook serve mdbook`.
- `SPEC.md` is authoritative. If the book disagrees with `SPEC.md` or with the code, fix the book.
- Code samples should use real API names. Mark anything not implemented yet as *(planned)*.
