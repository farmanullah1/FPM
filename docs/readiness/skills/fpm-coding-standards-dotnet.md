# Skill: C# / .NET 10 and WPF coding standards

**Setup:** stable C# only (no preview features); `Nullable` on; warnings as errors; latest analysis level; `.editorconfig`; `Directory.Build.props`; central package management (`Directory.Packages.props`); deterministic builds; SBOM from the build. Check the repo's existing settings before changing any.

**Architecture:** Core ← Services ← ViewModels ← App. DI with `Microsoft.Extensions.*`. MVVM with CommunityToolkit.Mvvm generators. No logic in code-behind. Views never call services directly.

**Async:** async all the way; `CancellationToken` on every long operation; never block the UI thread (no `.Result`, `.Wait()`, `Thread.Sleep`, synchronous file/registry/WMI on the UI thread); `Channel<T>` / `IAsyncEnumerable` for streams; Dispatcher use only in the view layer.

**Resources/native:** `IDisposable`/`IAsyncDisposable`; `SafeHandle`; source-generated `LibraryImport`; COM behind interfaces with fakes.

**Data:** immutable records; `System.Text.Json` (source-generated) with `schemaVersion`; atomic writes (temp → flush → rename); no mutable statics.

**Errors:** typed results for expected failures; exceptions only for the exceptional; never `catch (Exception)` without logging and rethrow or a visible, tested fallback; user messages say what happened and what to do.

**Logging:** `ILogger`, structured; no personal paths/URLs/user names unless verbose logging is on; use the Core redaction helper.

**Tests:** xUnit and the repo's existing assertion/mocking libraries (check first; prefer hand-written fakes); a regression test for every fix; a refusal test for every safety rule; injected clock.

**Performance:** virtualize lists > 100 items; freeze brushes/geometries; no per-frame allocations in animations; measure before optimizing.

**XAML:** tokens only (no hard-coded colors, sizes, durations); styles/templates in dictionaries; `AutomationProperties.Name` on every interactive element; keyboard order and focus visuals; Light/Dark via dynamic resources; check 360/460/640/1280; respect reduced motion; windows derive from `FpmWindow`; files < 400 lines; lint ratchet never raised.
