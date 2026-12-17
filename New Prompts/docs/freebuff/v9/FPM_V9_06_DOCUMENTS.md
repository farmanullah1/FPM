# FPM v9 — Documents

> Agent file `FPM_V9_06_DOCUMENTS.md` (git-ignored). Slice of `FPM_Master_Plan_v9.md`, which holds the full text. Start at `FPM_V9_00_START_HERE.md`. Laws, decisions and card order live there. Section numbers (§) refer to the full plan.

# v9.3 ADDENDUM — FPM Documents: viewer and editor for 17 file families (2026-12-10 23:16)

> Decisions from the owner: **target = FPM (Windows)**, **edit depth = full editing for all types**.
> FPM has no document viewer today, so this is a new suite, **"FPM Documents"** (Toolbox → Files, palette "Documents", file-association optional).
> It extends v9.2, never overrides V9-00a/hygiene order. Ships from **v1.4.0**, in waves (§35).

## 30. Honest scope: what "full editing for all" means

"Full" is defined per type below. Where a perfect result is impossible with offline, licence-clean libraries, the UI says so with a **capability badge** (View · Edit · Annotate · Convert · Sign · OCR) instead of pretending. Things that cannot be offered, and why:

| Limit | Reason | What FPM does instead |
|---|---|---|
| Pixel-exact Word/PowerPoint layout | no free, offline, GPL-compatible Office layout engine exists | faithful reader + editor for content, styles, tables, images, lists; a "Layout may differ from Word" notice; unknown OOXML parts are **preserved on save** |
| Reflowing edits inside an existing PDF | PDF is positioned drawing, not text flow | text edit by redact + overlay, annotate, forms, page tools, OCR text layer; clearly labelled |
| Creating `.rar` | proprietary format | read/extract RAR; create zip/7z |
| Editing Google Docs/Sheets/Slides online, live co-editing, Notion/Confluence live pages | needs network and accounts (L: no telemetry/no network) | open **local exports or synced copies** (.docx/.xlsx/.pptx/.md/.html); `.gdoc/.gsheet/.gslides` are link files: shown as a link card |
| DRM-protected e-books, protected PDFs without password | circumvention not allowed | refuse with explanation; ask for password |
| Legally "qualified" e-signatures | requires a trust provider | validate signatures and place the owner's own certificate signature; label "not a qualified signature" |
| Open online articles by URL | Documents itself never touches the network (L23) | **superseded by §40/Q-AT:** the user's explicit "Open URL" action hands the URL to the **Downloads engine**, which saves the page; Documents then opens the saved file in Protected View |

## 31. New laws

- **L21 Untrusted-file isolation.** Every document is untrusted. Parsing and rendering run in a separate low-privilege process (`FPM.DocHost.exe`) in a Job Object with memory/CPU/time caps; a crash or timeout closes only that tab.
- **L22 Nothing active runs.** Macros (VBA), scripts, ActiveX, embedded executables, `javascript:` in PDFs, form submission URLs, external links, remote images and OLE are never executed or fetched. FPM shows what it blocked and can **strip** it (typed action).
- **L23 Documents stay on the PC.** No uploads, no telemetry, no cloud calls. A test proves `PCManager.Documents*` assemblies reference no `System.Net.*` / WebView network features. (Only exception: the loopback AI helper of §21.3, with the stricter per-document consent in §33.)
- **L24 Non-destructive editing.** Open read-only by default; edits write **"Save as copy"** by default; overwrite needs confirmation and first writes `<name>.fpm-bak` (kept N days) — plus autosave to a recovery folder, undo/redo, version snapshots.
- **L25 Honest capability.** Each handler declares what it can do; the UI shows only real actions; unsupported = "Unavailable — reason".

## 32. Architecture

- New projects: `PCManager.Documents` (models, `IDocumentHandler`, capability flags, conversion graph), `PCManager.Documents.Formats.*` (one folder per family, each file < 400 lines), `PCManager.DocHost` (isolated parser/renderer process, named-pipe typed requests like the elevated helper), view-models in `PCManager.ViewModels/Documents`, views in `PCManager/Views/Documents`.
- `IDocumentHandler`: `Probe(bytes/path)` (magic bytes first, extension second, never trust extension), `Capabilities`, `Open(stream, options)`, `Render(page/range)`, `Edit(command)`, `Save(target, mode)`, `Convert(to)`, `GetMetadata`, `Scrub`. Edits are **typed commands** (insert text, set cell, replace image…) so undo/redo and journaling are uniform.
- **Library policy:** only MIT/BSD/Apache-2.0/LGPL (dynamic) or MS-PL packages, each pinned, listed in `sbom.cdx.json`, `THIRD_PARTY_NOTICES.md` and `ASSET_PROVENANCE.md`. **Excluded:** AGPL (e.g. iText), commercial or non-commercial-only (Aspose, Syncfusion, Spire free, EPPlus ≥ 5), anything whose licence the agent cannot read. Agent must check licence text and the current version with `dotnet package search`/the package's own repo, **never from memory**; candidates below are starting points to verify, not decisions.
- **Microsoft-authored dependencies** (Open XML SDK, WebView2, Microsoft.Data.Sqlite): licence-clean packages used *as dependencies*, not copied code. Q-M asks whether you accept them (default **yes** for Open XML SDK and Sqlite; **WebView2 only if Q-N = yes**).
- File association and "Open with FPM": an **unchecked** installer task; never set as default silently; Windows controls defaults anyway.
- UI: Documents hub (recent, pinned, drop zone) as an in-app page with back arrow and Pop-out; **tabs**, split view, thumbnails sidebar, find (Ctrl+F), zoom, dark page mode, print, properties, "Convert…", "Scrub metadata…", drag-drop, command palette entries. Popups follow §25.
- Rule-engine tie-in: **document insights** — "macro present", "hidden metadata (author, GPS)", "very large embedded images", "broken links", "unsigned", "tracked changes pending", "password-protected".

## 33. Optional local AI for documents (off by default)

Same loopback-only model server as §21.3, but because it needs content: **per-document consent sheet** each time ("this text will be sent to a model on this PC"), never for documents flagged confidential by the owner, never automatic. Features: summarize, explain a clause/formula/regex, suggest rewrite, extract key fields, translate. Output is a **suggestion** inserted only on the owner's click. Transcription with a local Whisper-class model is a separate optional feature: the owner supplies the model file; FPM never downloads one.

## 34. The 17 families — viewer + editor + extras

Library names are **candidates to verify** (licence and version), not commitments.

| # | Family | Viewer | Editor (full for this type) | Extras / limits |
|---|---|---|---|---|
| 1 | **Text** (.docx .txt .rtf, Google Docs exports .docx/.odt) | paged and web layout, styles, tables, images, headers/footers, comments, tracked changes view | rich editor: character/paragraph styles, lists, tables, images, links, find/replace, spell-check (Windows spell-check API), comments, accept/reject tracked changes, headers/footers, page setup; `.txt` encoding detection and conversion; `.rtf` through WPF `RichTextBox`; `.docx` via Open XML SDK (MIT) | export PDF/TXT/MD/HTML; unknown parts preserved; word count, readability stats; "Layout may differ" notice |
| 2 | **PDF** | PDFium-based rendering (e.g. PDFiumCore), text select, search, outline, thumbnails, layers, attachments | annotate (highlight, note, draw, stamp), **redact** (true removal), page tools (rotate, reorder, delete, merge, split, extract), edit text via redact+overlay, add images, flatten, compress, bookmarks, metadata; form filling | password open/save, print, compare two PDFs; PdfSharp/PdfPig-class libs for structure and text |
| 3 | **Spreadsheets** (.xlsx .csv, `.ods` if library allows) | grid with freeze panes, sheets, formats, merged cells, conditional formats, charts | cell edit, formulas (calc engine with unit-tested common functions; unsupported function → shows "not computed" not a wrong number), formatting, sort/filter, tables, charts (line/bar/pie/scatter), data validation, import/export CSV with delimiter/encoding detection | large CSV streaming (millions of rows via virtualization); pivot basics; ClosedXML/NPOI-class lib, CsvHelper-class parser; charts via ScottPlot/LiveCharts-class |
| 4 | **Presentations** (.pptx; Google Slides via exported .pptx) | slide renderer (text, shapes, images, tables, notes), thumbnails, presenter view | edit text/images/shapes, reorder/duplicate/delete slides, notes, themes (basic), tables, simple transitions metadata preserved; slideshow mode | animations are preserved but not played; export PDF/PNG |
| 5 | **Images and scans** (.jpg .png .tiff .bmp .webp .heic if codec) | WIC decoding, multi-page TIFF, EXIF panel, zoom/pan, histogram | crop, rotate, straighten, perspective fix for scans, brightness/contrast/sharpen, annotate, redact/blur, resize, convert, batch convert/compress | **scrub EXIF/GPS** (typed action); scan to PDF; no cloud |
| 6 | **Web documents** (.html .htm .mhtml, saved pages) | **reader mode** (pure WPF via HtmlAgilityPack-class parser) and, only if Q-N, WebView2 with **all network blocked, scripts off by default** | edit HTML source (code editor + live preview), clean saved pages (strip scripts, trackers, ads containers), extract text/Markdown | online pages arrive only via the Downloads engine on an explicit user action (§40) |
| 7 | **Emails and messages** (.eml .msg .mbox, chat exports: WhatsApp .txt, Telegram/Discord JSON) | thread view, headers, attachments list/preview, remote images blocked, HTML sanitized | **annotate and tag**, edit exported text, redact, split/merge mbox, export thread to PDF/Markdown, save attachments; `.eml` re-save with edits via MimeKit-class lib | `.pst/.ost` unsupported (Unavailable, reason); message search across a folder (local) |
| 8 | **E-books** (.epub, .mobi/.azw3 DRM-free) | reflow reader, TOC, font/size/theme, search, bookmarks, highlights | EPUB editor: metadata, cover, chapter text, TOC, CSS, images, validate; MOBI/AZW3 read + **convert to EPUB**; notes and highlights saved in a sidecar | DRM → refused; `.mobi` editing via convert-edit-export |
| 9 | **Forms and fillable documents** (PDF AcroForm, HTML forms, survey exports) | detect fields, highlight, tab order | fill, save, flatten, clear, **form designer** (text, checkbox, radio, dropdown, date, signature) to author fillable PDFs, import/export field data (JSON/CSV) | JavaScript in forms is not run (L22); submit URLs shown, never called |
| 10 | **Databases and data files** (.sql .json .xml .csv .sqlite .db .yaml) | JSON/XML/YAML tree + text, SQL syntax view, SQLite table browser | tree and grid editors, validate (JSON Schema, XSD), format/minify, query SQLite (parameterized, **read-only by default**, write mode with explicit toggle and backup), `.sql` script **viewing only unless the owner runs it against a chosen local SQLite copy** | no server connections (no network) |
| 11 | **Multimedia documents** (audio/video + transcripts .srt .vtt .txt) | player with waveform, speed, markers; transcript synced to time | transcript editor (timing, speakers, find/replace), cut/trim audio or video **only if a licence-clean library is verified**, extract audio, subtitle conversion, bookmarks/chapters | codecs depend on Windows; local transcription optional (§33); no upload |
| 12 | **Code and technical files** (source, scripts, configs, logs) | syntax highlight for ~40 languages, folding, minimap, large-file mode, encoding/line-ending status | AvalonEdit-class editor: find/replace with regex, multi-cursor, diff/merge (DiffPlex-class), format JSON/XML/YAML/INI/TOML, lint config files, bracket matching, log filtering | scripts are **never executed** by the viewer; "Open in your editor" button |
| 13 | **Archives** (.zip .7z .rar .tar .gz) | browse tree, preview files inside without extracting, sizes, ratios | add/remove/rename in zip/7z, extract selected, create zip/7z with optional AES (zip/7z), test integrity | **zip-slip** and **zip-bomb** defenses (path normalization, ratio/size/entry-count caps), nested-archive depth limit; RAR read-only; password prompt, never stored |
| 14 | **Collaborative and cloud documents** (local exports/synced copies, wikis, notes, Markdown) | Markdown/HTML/OPML/`.docx` from exports; link-file cards for `.gdoc` etc.; wiki-export folders as a browsable set | Markdown editor with live preview (Markdig-class), notes with tags and backlinks, **3-way merge** of two diverged local copies | no real-time collaboration, no sign-in (§30) |
| 15 | **Signed and legal documents** (signed PDF, certificates, signed XML/DOCX, e-signed contracts) | signature panel: signer, certificate chain, time, **intact / modified-after-signing / unknown-signer / expired / revoked-unknown**, with plain-language meaning | **sign** with the owner's own certificate from the Windows store (typed action + approval; `.pfx` password kept in memory only), visible signature appearance, drawn-signature image placement (labelled "not a certified signature"), timestamp only if a local/offline TSA is configured, certificate viewer for `.cer/.pem/.p7b`, hash/verify file | never says "legally valid"; revocation check needs network so reports "Unknown (offline)"; uses BCL `System.Security.Cryptography.Pkcs` and `SignedXml` first |
| 16 | **Presentation and visual documents** (SVG, diagrams, charts, infographics, `.drawio`) | SVG (SharpVectors-class), draw.io XML renderer, chart-from-data viewer | **canvas editor**: shapes, connectors, text, images, layers, align/distribute, export PNG/SVG/PDF; chart builder from a table (bar/line/pie/scatter) with theme-aware colors | `.vsdx` read via best-effort or "Unavailable"; no JavaScript diagram engines unless Q-N = yes (Mermaid text kept as text otherwise) |
| 17 | **Scanned and OCR documents** (scanned PDFs/images) | page view with **recognized text overlay**, confidence heatmap | OCR via **Windows.Media.Ocr** (built in, offline, uses installed language packs) with optional Tesseract-class engine + bundled English data; **deskew, despeckle, crop, binarize**, per-word correction UI, table detection (basic), export to TXT/DOCX/**searchable PDF** (invisible text layer) | language packs list shows what is installed; "Unavailable — install a Windows OCR language" otherwise; batch OCR with queue and cancel |

### 34.1 Cross-cutting features (all types)
1. **Convert hub:** a visible matrix of supported conversions (e.g. DOCX→PDF, image→PDF, CSV↔XLSX, EPUB→PDF, MOBI→EPUB, MD→DOCX/HTML, SVG→PNG); impossible pairs are greyed with the reason.
2. **Metadata scrubber:** author, comments, revision history, hidden text/sheets, EXIF/GPS, PDF XMP, e-mail headers — preview then typed action; **before/after report**.
3. **Compare:** text diff for documents, page diff for PDFs/images, cell diff for sheets.
4. **Search:** in-document, across open tabs, and across a chosen folder (local index, **off by default**, names + text, stored in `%LOCALAPPDATA%\FPM\docindex`, deletable).
5. **Batch tools:** convert, OCR, compress, rename, merge, split, scrub on many files, with preview/approval/journal/undo.
6. **Protect:** password-protect where the format supports it (PDF, zip/7z, OOXML), remove password with the password, never crack.
7. **Accessibility:** reading order check for PDFs/DOCX, alt-text editor for images, screen-reader friendly viewer, text-to-speech via Windows voices (local).
8. **Recovery:** autosave, crash recovery list, version snapshots (last N), `.fpm-bak` retention.
9. **Privacy:** recent files list local, clearable, off option; thumbnails cache clearable in Cleanup (CL).
10. **Print and export:** print preview, page ranges, "Print to PDF", image export.
11. **Large files:** streaming and virtualization; hard caps (e.g. 500 MB default) with a "Raise limit" confirm.
12. **Safe open for suspicious files:** files from the Internet zone (Mark of the Web) open in **Protected View** (read-only, no active content) until the owner clicks "Enable editing".

## 35. Cards and waves (after V9-48)

| Wave | ID | Card |
|---|---|---|
| Foundation | V9-50 | Library audit: licence/version/size of each candidate, decision table in `docs/legal/DOC_LIBS.md`; Q-M/Q-N answered |
| | V9-51 | `PCManager.Documents` model, handler interface, capability badges, typed edit commands, undo/redo |
| | V9-52 | `FPM.DocHost` isolated process (Job Object limits, pipe protocol, timeouts), **no-network test**, Protected View |
| | V9-53 | Documents hub, tabs, recent/pinned, drop zone, find, zoom, print, recovery, `.fpm-bak` |
| Text and code | V9-54 | Text/code/Markdown/config editors, encodings, diff/merge |
| | V9-55 | DOCX + RTF reader and editor (styles, tables, images, tracked changes) |
| Data | V9-56 | JSON/XML/YAML/CSV editors, SQLite browser/query, validation |
| | V9-57 | XLSX viewer/editor, formulas, charts, large CSV |
| PDF | V9-58 | PDF viewer, search, outline, annotate, page tools, compare |
| | V9-59 | PDF redact, compress, protect, forms fill/designer |
| Images/OCR | V9-60 | Image viewer/editor, TIFF multi-page, EXIF scrub |
| | V9-61 | OCR pipeline, correction UI, searchable-PDF export, batch OCR |
| Slides/visual | V9-62 | PPTX viewer/editor, slideshow |
| | V9-63 | SVG/draw.io viewer, canvas editor, chart builder |
| Messages | V9-64 | EML/MSG/MBOX + chat export viewers, annotate, export |
| Books/web | V9-65 | EPUB reader/editor, MOBI/AZW3 convert, HTML reader mode and cleaner |
| Archives | V9-66 | Archive browser/editor with zip-slip/bomb defenses |
| Media | V9-67 | Audio/video player, transcript editor, subtitle tools (+ optional local transcription) |
| Signing | V9-68 | Signature validation (PDF/OOXML/XML), certificate viewer, sign with own certificate |
| Notes | V9-69 | Collaborative-export handling, notes/backlinks, 3-way merge |
| Cross-cutting | V9-70 | Convert hub, metadata scrubber, batch tools, folder index |
| | V9-71 | Document insights (rule engine), local AI assistant (per-document consent) |
| | V9-72 | Accessibility, i18n/RTL, performance budget, fuzz and corpus tests, README + screenshots |

**Testing policy (non-negotiable for this suite):** per family a small **self-made fixture corpus** (original files, no Microsoft/third-party documents), round-trip tests (open → edit → save → reopen equal), malformed/truncated/oversized fuzz inputs that must fail safely, zip-bomb/zip-slip fixtures, password files, a no-network test, and DocHost crash/timeout tests. Fixtures are generated by test code where possible so no licensing questions arise.

**Release plan:** v1.4.0 = foundation + text/code/data/PDF/images/OCR; v1.5.0 = spreadsheets, presentations, archives, signing, convert hub; v1.6.0 = the rest. Installer: Documents is a normal part of FPM; OCR language data and the optional transcription model are separate optional components.

## 36. Questions for the owner

| ID | Question | Default |
|---|---|---|
| Q-M | Accept licence-clean Microsoft-authored NuGet packages as dependencies (Open XML SDK, Microsoft.Data.Sqlite)? | yes |
| Q-N | Allow the WebView2 runtime for rendering saved HTML/SVG/Mermaid (network blocked, scripts off)? | no — pure WPF reader mode only |
| Q-O | Is a 500 MB default file-size cap acceptable? | yes |
| Q-P | Should "Open with FPM" be offered as an unchecked installer task? | yes |

---

## 40. Documents suite: missing types and features (answer to the first question)

**Add these families** (the 17 you listed stay as planned in §34):
| Added type | Handling |
|---|---|
| OpenDocument (`.odt .ods .odp`), `.pages/.numbers/.key` | ODF read/edit via a verified licence-clean library or convert path; iWork read-only via embedded preview/convert, else "Unavailable" |
| Comics (`.cbz .cbr`), DjVu, XPS | reader (zip/rar based); DjVu/XPS via verified library or "Unavailable" |
| LaTeX/BibTeX/RIS, AsciiDoc, Jupyter `.ipynb`, OPML, mind-maps | code/Markdown-style editors, notebook viewer (cells, outputs, **no execution**) |
| Calendar/contacts (`.ics .vcf`) | viewer/editor, merge, export CSV |
| Fonts (`.ttf .otf .woff2`) | specimen viewer, glyph map, metadata, licence field; no install without confirm |
| Disk images/installers (`.iso .msi .msix .exe` properties) | **inspect only**: contents list, signature, hashes; never run |
| `.torrent` and `.metalink` | viewer → "Send to Downloads" |
| Windows shortcuts `.lnk`, `.url`, registry `.reg` | inspector showing target/arguments/risk flags; `.reg` viewer **never merges** |
| Logs (`.log`, `.evtx`), crash dumps | filter/search viewers; `.dmp` header info only |
| 3D/CAD (`.stl .obj .glb`, `.dwg` preview) | simple 3D viewer (WPF 3D) for STL/OBJ/GLB; DWG "Unavailable" |
| More images | RAW (via Windows codecs if installed), WebP, HEIC (codec-dependent), animated GIF/APNG, ICO/CUR, PSD flattened preview |
| Password-manager exports (CSV) | detected and **opened in a locked view with a warning to delete after use**; never indexed or added to recent files |

**Add these features:** tabs with **workspaces** (save a set of open docs), collections/tags (shared with Organizer), **New → Document / Spreadsheet / Slides / Note / Markdown** from FPM's own templates, PDF/A export, regex-based **redaction patterns** (emails, phone numbers, card-like numbers, with review), signature templates, **screen/clipboard OCR** hotkey, text-to-speech reading mode, **local translation** only through the optional loopback model (§33), side-by-side/linked scrolling, recent-files privacy mode, command-line open (`FPM.exe --open file`), "Open in Documents" from Downloads finished popup, **open URL → save page via Downloads → open in Protected View** (explicit user action; replaces the earlier "no online articles" limit). Google Docs/Sheets/Slides still **never** use accounts or APIs; owner exports or synced copies only.
