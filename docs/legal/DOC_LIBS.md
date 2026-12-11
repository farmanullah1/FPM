# Document-suite library decisions (card V9-50)

Candidates are starting points, not decisions. For each: read the licence file and the package page, confirm the current version with
`dotnet package search`, check it has no network behaviour, then record the verdict. **Excluded:** AGPL, commercial or non-commercial-only licences.

| Need | Candidate | Licence read from | Version | Verdict | Notes |
|---|---|---|---|---|---|
| DOCX/PPTX/XLSX parts | Open XML SDK | _fill_ | _fill_ | _fill_ | Microsoft-authored dependency (Q-M) |
| PDF rendering | PDFium bindings | _fill_ | _fill_ | _fill_ | |
| PDF structure/text | PdfPig / PDFsharp class | _fill_ | _fill_ | _fill_ | |
| Spreadsheet | ClosedXML / NPOI class | _fill_ | _fill_ | _fill_ | avoid EPPlus ≥ 5 |
| CSV | CsvHelper class | _fill_ | _fill_ | _fill_ | |
| Charts | ScottPlot / LiveCharts class | _fill_ | _fill_ | _fill_ | |
| Code editor | AvalonEdit | _fill_ | _fill_ | _fill_ | |
| Diff | DiffPlex | _fill_ | _fill_ | _fill_ | |
| Markdown | Markdig | _fill_ | _fill_ | _fill_ | |
| Email | MimeKit / MsgReader class | _fill_ | _fill_ | _fill_ | |
| Archives | SharpCompress | _fill_ | _fill_ | _fill_ | |
| SQLite | Microsoft.Data.Sqlite | _fill_ | _fill_ | _fill_ | |
| HTML parse | HtmlAgilityPack class | _fill_ | _fill_ | _fill_ | |
| SVG | SharpVectors class | _fill_ | _fill_ | _fill_ | |
| OCR | Windows.Media.Ocr (OS) / Tesseract class | _fill_ | _fill_ | _fill_ | |
| Crypto/signing | BCL Pkcs / SignedXml | built in | n/a | _fill_ | |
