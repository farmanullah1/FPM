# Third-party notices

FPM is licensed **GPL-3.0-or-later** (see `LICENSE`). This file lists the third-party material FPM
uses, ports or links against, with the notices their licences require.

## Ported / referenced projects

### Win11Debloat

FPM ports the *catalogue* of Windows debloat tweaks (app names, registry values, feature toggles).
It does not run, bundle or redistribute the PowerShell script.

```
MIT License

Copyright (c) 2020 Raphire (https://github.com/Raphire)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Source: <https://github.com/Raphire/Win11Debloat>

### Audio Guardian (Python)

FPM's Audio Guard ports the design and logic of the owner's Audio Guardian (the read-only
`reference/Audio Guardian Python` checkout, not redistributed and never executed by FPM). The
concepts — ownership-journal mute/restore, debounced Bluetooth disconnect handling, per-app
session mute, meeting guard and the coexistence warning — were reimplemented in C# with raw Core
Audio COM interop; no upstream source, asset or Rust binary is bundled. Licence: MIT.

```
MIT License

Copyright (c) 2026 Farmanullah Ansari

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### Universal Android Debloater (UAD)

FPM ports UAD's package lists and debloat behaviour to native C#. The shipped data is
`app/src/Core/Assets/android/uad_lists.json` — **2,400 entries, 0.81 MB**, taken from the reference
checkout at commit `11f27c6` (`uad_gui` 0.5.1, <https://github.com/0x192/universal-android-debloater>).

UAD declares the bare SPDX identifier `license = "GPL-3.0"` and grants no "or later", so the honest
reading is **GPL-3.0-only** — which cannot simply be relicensed under FPM's GPL-3.0-or-later. This is
an **open licensing question** (card V9-03): the owner is asking the UAD maintainers, and meanwhile the
Android debloat module stays **off by default, hidden until enabled and experimental**, with no new
UAD-derived data added. See `docs/legal/UAD_LICENCE_CHECK.md` for the exact evidence and the decision. The upstream
attribution now ships beside the data in `app/src/Core/Assets/android/UAD_NOTICE.txt`; the reference
file and the embedded copy were compared on 2026-12-11 and are JSON-equal (2,400 entries). Record any
new upstream commit before changing the data.

### Android platform-tools

`adb` is **not bundled**. FPM may offer to download Google's official platform-tools zip after the
user consents, and verifies the Authenticode signature is Google's before use. Google's Android SDK
licence applies to that download.

### Microsoft PC Manager

Used only as a **behavioural reference** (REA audit). No Microsoft code, icons, text or other
assets are copied or redistributed. FPM is not affiliated with Microsoft.

## NuGet dependencies

Resolved by `dotnet list app/PCManager.sln package --include-transitive` on 2026-12-11 (card V9-49,
.NET 10 retarget). `System.Text.Json` left the graph with the retarget: it is part of the shared
framework, so its explicit reference was removed. The same
resolved graph is published as a CycloneDX 1.5 SBOM (`sbom.cdx.json`), generated by
`tools/generate-sbom.ps1` from the restored `obj/project.assets.json` files:

| Package | Version | Licence |
|---|---|---|
| `CommunityToolkit.Mvvm` | 8.4.2 | MIT |
| `Microsoft.Extensions.DependencyInjection` | 10.0.16 | MIT |
| `Microsoft.Extensions.DependencyInjection.Abstractions` | 10.0.16 | MIT |
| `System.CodeDom` | 10.0.16 | MIT |
| `System.Diagnostics.EventLog` | 10.0.16 | MIT |
| `System.Drawing.Common` | 10.0.16 | MIT |
| `System.Management` | 10.0.16 | MIT |
| `System.ServiceProcess.ServiceController` | 10.0.16 | MIT |
| `Microsoft.Win32.SystemEvents` | 10.0.16 | MIT |
| `Microsoft.CodeCoverage` | 18.13.0 | MIT |
| `Microsoft.NET.Test.Sdk` | 18.13.0 | MIT |
| `Microsoft.TestPlatform.ObjectModel` | 18.13.0 | MIT |
| `Microsoft.TestPlatform.TestHost` | 18.13.0 | MIT |
| `xunit` | 2.9.3 | Apache-2.0 |
| `xunit.abstractions` | 2.0.3 | Apache-2.0 |
| `xunit.analyzers` | 1.18.0 | Apache-2.0 |
| `xunit.assert` | 2.9.3 | Apache-2.0 |
| `xunit.core` | 2.9.3 | Apache-2.0 |
| `xunit.extensibility.core` | 2.9.3 | Apache-2.0 |
| `xunit.extensibility.execution` | 2.9.3 | Apache-2.0 |
| `xunit.runner.visualstudio` | 4.0.2 | Apache-2.0 |

`dotnet list package --vulnerable --include-transitive` reported **no vulnerable packages** for any
of the six projects on 2026-12-10 (see `docs/readiness/PROGRESS_LOG.md`, card V8-21d); the .NET 10
package refresh on 2026-12-11 only moved versions upward within their stated licences.

Future additions must be recorded here with their licence before merge. Planned, not yet added:
`LibreHardwareMonitorLib` (MPL-2.0, needs a licence review and attribution when used).

## Vendored: Mister Download Manager download engine

`rust/crates/engine` is the download engine of **Mister Download Manager**
(`github.com/anefzaoui/misterdownloadmanager`, `crates/engine`), vendored at commit
`0c453708a472f5a30bda022ba1eac683e6f6d` (2026-12-11) on 2026-12-13. `rust/crates/labserver` is the
same project's loopback test server (`crates/labserver`), vendored at the same commit on the same
day — it runs only in tests and ships in nothing. With the engine came its test fixtures
(`crates/engine/tests/data`, `fuzz/seeds/zip_directory`) and three small test pages (`assets/`) that
its code embeds; they are test material, not product art. Its licence is
**GPL-3.0-or-later**, the same licence as FPM, and the full text is in `LICENSE`. The local changes
(SPDX lines, the `fpm-dl-atomic` replacement, flattened dependency versions) are listed file by file
in `rust/UPSTREAM.md`; no upstream art, icon, string or marketing text was copied.

That vendoring also builds two C-level components through its dependency tree:

| Component | Licence | Note |
|---|---|---|
| **QuickJS** (via `rquickjs`/`rquickjs-sys`) | MIT — "Copyright (c) 2017-2021 Fabrice Bellard, Copyright (c) 2017-2021 Charlie Gordon" | Compiled from C by `rquickjs-sys` for the proxy-auto-config parser; read from `bellard/quickjs` `LICENSE` on 2026-12-13 |
| **AWS-LC / BoringSSL** (via `aws-lc-sys`, through `rustls`) | ISC-style / OpenSSL-derived, Apache-2.0 OR ISC | Supplies the TLS implementation; its own notices are reproduced in the crate's source at build time |

## Rust dependencies (download sidecar)

Resolved by `cd rust && cargo metadata --format-version 1` on 2026-12-13 (card V9-49b/V9-81), read
from the committed `rust/Cargo.lock`. Every licence below is on the allow-list in `rust/deny.toml`.
`cargo deny check` has **not** run — the tool is absent on this PC (AR-48), so this table is what the
crate metadata states, not a verified licence scan.

| Crate | Version | Licence |
|---|---|---|
| `serde` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_core` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_derive` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 |
| `itoa` | 1.0.19 | MIT OR Apache-2.0 |
| `memchr` | 2.8.4 | Unlicense OR MIT |
| `proc-macro2` | 1.0.107 | MIT OR Apache-2.0 |
| `quote` | 1.0.47 | MIT OR Apache-2.0 |
| `syn` | 3.0.10 | MIT OR Apache-2.0 |
| `unicode-ident` | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| `zmij` | 1.0.23 | MIT |

The installer ships the sidecar next to `FPM.exe` as **`fpm-downloads.exe`**, built by
`build-installer.ps1` from this workspace (`rust/crates/sidecar`); it is FPM's own binary, not a
separate third-party product, and it is covered by the same GPL-3.0-or-later licence as FPM.

Vendored upstream code is not a package dependency and is recorded separately in `rust/UPSTREAM.md`,
which gains a row per crate with its exact upstream commit when the engine is vendored.

## Fonts and icons

FPM's imagery is original: the emblem and `Icon3D` geometry were drawn for this project. No vendor
icon packs (Fluent, Syncfusion, etc.) are redistributed. The UI uses the Segoe UI Variable family
shipped with Windows.

## Build and packaging tools (not redistributed)

Inno Setup (used to build the installer) and the .NET SDK are build-time tools; their licences apply
to the tools, not to FPM's output.
