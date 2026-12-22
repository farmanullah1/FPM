# Skill: fpm-rust-documents-dochost — the Documents suite (view first, edit second)

- **Wave order:** PDF, text/Markdown, images → Office (docx/xlsx/pptx) → OpenDocument → e-books/archives. A format ships only when its viewer opens, scrolls and searches correctly.
- **Isolation:** each document opens in a `dochost` child process with no network, a job object (memory and CPU caps), and a short timeout. A crash shows "This file could not be opened" in the app, never takes FPM down.
- **Parsers are fuzz targets.** Every parser has a `cargo fuzz` target and a corpus seed folder.
- **Never** execute macros, scripts, embedded objects, OLE, remote images or external links. Show "Macros are not run" where they exist.
- **Editing** saves to a copy first (`name (edited).ext`) unless the owner chooses "Replace the original" with a visible backup.
- **Printing/export** use the OS dialogs; FPM does not bundle a PDF engine with a licence that conflicts with GPL-3.0-or-later (check `docs/legal/RUST_DEPENDENCIES.md`).
- **Accessibility:** every page has a text layer or an "Image only" notice; keyboard navigation works; Urdu/Arabic text shapes correctly (see `fpm-i18n-rtl-fonts`).
- Evidence: parser tests on small fixtures committed to the repo, fuzz run notes, memory cap test with a 500 MB fixture generated at test time.
