// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using PCManager.Core.Formatting;
using PCManager.Core.Models;

namespace PCManager.ViewModels;

public sealed partial class FilesPageViewModel
{
    public async Task ScanActiveTabAsync()
    {
        if (IsBusy)
        {
            return;
        }

        switch (SelectedTab)
        {
            case FilesTab.Downloads:
                await ScanDownloadsAsync().ConfigureAwait(true);
                break;
            case FilesTab.LargeFiles:
                await ScanLargeFilesAsync().ConfigureAwait(true);
                break;
            case FilesTab.Duplicates:
                await ScanDuplicatesAsync().ConfigureAwait(true);
                break;
        }
    }

    public async Task ScanDownloadsAsync()
    {
        IsBusy = true;
        DownloadsSummary = "Scanning Downloads (read-only)...";
        StatusMessage = DownloadsSummary;

        try
        {
            string folder = _downloadsFolderOverride ?? Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "Downloads");

            List<SelectableFileItem> scanned = await Task.Run(() =>
            {
                if (!Directory.Exists(folder))
                {
                    return new List<SelectableFileItem>();
                }

                var items = new List<SelectableFileItem>();
                foreach (string file in Directory.EnumerateFiles(folder, "*", SearchOption.TopDirectoryOnly))
                {
                    try
                    {
                        var info = new FileInfo(file);
                        bool isInstaller = FilesClassifier.IsInstaller(file);
                        bool extracted = FilesClassifier.HasExtractedSibling(file, Directory.Exists);
                        LargeFileCategory cat = FilesClassifier.ClassifyLargeFile(file);
                        string detail = extracted
                            ? $"Modified {info.LastWriteTime:yyyy-MM-dd HH:mm} · Extracted folder exists (suggestion)"
                            : $"Modified {info.LastWriteTime:yyyy-MM-dd HH:mm}";
                        items.Add(new SelectableFileItem(
                            info.Name,
                            info.FullName,
                            info.Length,
                            info.LastWriteTimeUtc,
                            cat,
                            detail,
                            isInstaller,
                            extracted,
                            UpdateSelectionSummary));
                    }
                    catch (IOException) { }
                    catch (UnauthorizedAccessException) { }
                }

                return items
                    .OrderByDescending(i => i.LastWriteUtc)
                    .ThenBy(i => i.Name, StringComparer.OrdinalIgnoreCase)
                    .ToList();
            }).ConfigureAwait(true);

            _allDownloads.Clear();
            _allDownloads.AddRange(scanned);
            ApplyDownloadsFilter();

            long total = scanned.Sum(i => i.SizeBytes);
            DownloadsSummary = scanned.Count == 0
                ? "No files found in Downloads."
                : $"{scanned.Count} files · {ByteFormatter.Format(total)}";
            StatusMessage = "Downloads scan complete (read-only).";
        }
        catch (Exception ex)
        {
            DownloadsSummary = $"Downloads scan failed: {ex.Message}";
            StatusMessage = DownloadsSummary;
            _logger.Error("FilesPage Downloads scan failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }

    public async Task ScanLargeThresholdAsync(string? megabytes)
    {
        if (long.TryParse(megabytes, out long mb) && mb > 0)
        {
            LargeFileThresholdBytes = mb * 1024L * 1024L;
            OnPropertyChanged(nameof(LargeThresholdText));
            _settings.Current.LargeFileThresholdBytes = LargeFileThresholdBytes;
            _settings.Save();
        }

        await ScanLargeFilesAsync().ConfigureAwait(true);
    }

    public async Task ScanLargeFilesAsync()
    {
        IsBusy = true;
        LargeFilesSummary = $"Scanning {ScanPath} for files {LargeThresholdText}...";
        StatusMessage = LargeFilesSummary;

        try
        {
            IReadOnlyList<LargeFile> files = await _storage.FindLargeFilesAsync(ScanPath, LargeFileThresholdBytes)
                .ConfigureAwait(true);

            _allLargeFiles.Clear();
            foreach (LargeFile f in files)
            {
                LargeFileCategory cat = FilesClassifier.ClassifyLargeFile(f.Path);
                string name = Path.GetFileName(f.Path);
                string location = Path.GetDirectoryName(f.Path) ?? f.Path;
                _allLargeFiles.Add(new SelectableFileItem(
                    string.IsNullOrEmpty(name) ? f.Path : name,
                    f.Path,
                    f.Bytes,
                    f.Modified.ToUniversalTime(),
                    cat,
                    $"{location} · modified {f.ModifiedText}",
                    FilesClassifier.IsInstaller(f.Path),
                    false,
                    UpdateSelectionSummary));
            }

            ApplyLargeFilesFilter();
            LargeFilesSummary = files.Count == 0
                ? $"No files {LargeThresholdText} found."
                : $"{files.Count} files · {ByteFormatter.Format(files.Sum(f => f.Bytes))}";
            StatusMessage = "Large-file scan complete (read-only).";
        }
        catch (Exception ex)
        {
            LargeFilesSummary = $"Large-file scan failed: {ex.Message}";
            StatusMessage = LargeFilesSummary;
            _logger.Error("FilesPage Large-file scan failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }

    public async Task ScanDuplicatesAsync()
    {
        IsBusy = true;
        DuplicatesSummary = "Hashing files to find duplicates (read-only)...";
        StatusMessage = DuplicatesSummary;

        try
        {
            IReadOnlyList<DuplicateGroup> groups = await _duplicates.FindDuplicatesAsync(ScanPath)
                .ConfigureAwait(true);

            DuplicateGroups.Clear();
            foreach (DuplicateGroup g in groups)
            {
                var vm = new DuplicateGroupItemViewModel(g, UpdateSelectionSummary);
                vm.ApplyKeepRule(SelectedKeepRule, PreferredKeepFolder, SafeLastWriteUtc);
                DuplicateGroups.Add(vm);
            }

            DuplicatesSummary = groups.Count == 0
                ? "No duplicate files were found."
                : $"{groups.Count} duplicate sets · {ByteFormatter.Format(groups.Sum(g => g.WasteBytes))} wasted";
            StatusMessage = "Duplicate scan complete (read-only).";
            UpdateSelectionSummary();
        }
        catch (Exception ex)
        {
            DuplicatesSummary = $"Duplicate scan failed: {ex.Message}";
            StatusMessage = DuplicatesSummary;
            _logger.Error("FilesPage Duplicate scan failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }

    private void ApplyDownloadsFilter()
    {
        VisibleDownloads.Clear();
        DateTime now = DateTime.UtcNow;
        foreach (SelectableFileItem item in _allDownloads)
        {
            bool match = SelectedDownloadsFilter switch
            {
                DownloadsFilter.OlderThan30Days => (now - item.LastWriteUtc).TotalDays >= 30,
                DownloadsFilter.OlderThan90Days => (now - item.LastWriteUtc).TotalDays >= 90,
                DownloadsFilter.OlderThan180Days => (now - item.LastWriteUtc).TotalDays >= 180,
                DownloadsFilter.Installers => item.IsInstaller,
                DownloadsFilter.ExtractedArchives => item.IsExtractedArchiveSuggestion,
                _ => true
            };

            if (match)
            {
                VisibleDownloads.Add(item);
            }
        }

        UpdateSelectionSummary();
    }

    private void ApplyLargeFilesFilter()
    {
        VisibleLargeFiles.Clear();
        IEnumerable<SelectableFileItem> matching = _allLargeFiles.Where(item =>
            SelectedLargeCategory == LargeFileCategory.All || item.Category == SelectedLargeCategory);

        foreach (SelectableFileItem item in FilesPageOrdering.SortLargeFiles(matching, SelectedLargeSort))
        {
            VisibleLargeFiles.Add(item);
        }

        UpdateSelectionSummary();
    }

    private void ReapplyKeepRule()
    {
        foreach (DuplicateGroupItemViewModel group in DuplicateGroups)
        {
            group.ApplyKeepRule(SelectedKeepRule, PreferredKeepFolder, SafeLastWriteUtc);
        }
    }

    private static DateTime SafeLastWriteUtc(string path)
    {
        try
        {
            return File.Exists(path) ? File.GetLastWriteTimeUtc(path) : DateTime.MaxValue;
        }
        catch
        {
            return DateTime.MaxValue;
        }
    }

    private void OpenReview()
    {
        ReviewPreviewLines.Clear();
        if (SelectedTab == FilesTab.Duplicates)
        {
            foreach (DuplicateGroupItemViewModel g in DuplicateGroups.Where(g => g.IsSelected))
            {
                ReviewPreviewLines.Add($"{g.DisplayName}: recycle {g.ExtraCount} extra(s) · keep {g.KeepPath}");
            }
        }
        else
        {
            IEnumerable<SelectableFileItem> items = SelectedTab == FilesTab.Downloads
                ? VisibleDownloads.Where(i => i.IsSelected)
                : VisibleLargeFiles.Where(i => i.IsSelected);
            foreach (SelectableFileItem item in items)
            {
                ReviewPreviewLines.Add($"{item.Name} ({item.SizeText}) — {item.Path}");
            }
        }

        ReviewHeadline = $"Move {SelectedCount} item(s) ({ByteFormatter.Format(SelectedBytes)}) to the Recycle Bin";
        IsReviewOpen = ReviewPreviewLines.Count > 0;
        ConfirmRecycleCommand.NotifyCanExecuteChanged();
    }

    private async Task ConfirmRecycleAsync()
    {
        IsBusy = true;
        int moved = 0;
        int skipped = 0;
        long movedBytes = 0;

        try
        {
            if (SelectedTab == FilesTab.Duplicates)
            {
                List<DuplicateGroupItemViewModel> selected = DuplicateGroups.Where(g => g.IsSelected).ToList();
                foreach (DuplicateGroupItemViewModel groupVm in selected)
                {
                    DuplicateRemovalResult result = await _duplicateRemoval
                        .MoveExtrasToRecycleBinAsync(groupVm.Group, groupVm.KeepPath)
                        .ConfigureAwait(true);
                    moved += result.MovedFiles;
                    movedBytes += result.MovedBytes;
                    skipped += result.SkippedFiles;
                    if (result.MovedFiles > 0)
                    {
                        DuplicateGroups.Remove(groupVm);
                    }
                }
            }
            else
            {
                List<SelectableFileItem> list = SelectedTab == FilesTab.Downloads ? _allDownloads : _allLargeFiles;
                List<SelectableFileItem> selected = (SelectedTab == FilesTab.Downloads ? VisibleDownloads : VisibleLargeFiles)
                    .Where(i => i.IsSelected)
                    .ToList();

                foreach (SelectableFileItem item in selected)
                {
                    if (_whitelist.IsWhitelisted(item.Path))
                    {
                        item.IsSelected = false;
                        skipped++;
                        continue;
                    }

                    OperationResult res = await Task.Run(() => _recycler.Recycle(item.Path)).ConfigureAwait(true);
                    if (res.Success)
                    {
                        moved++;
                        movedBytes += item.SizeBytes;
                        list.Remove(item);
                    }
                    else
                    {
                        item.IsSelected = false;
                        skipped++;
                    }
                }

                if (SelectedTab == FilesTab.Downloads) ApplyDownloadsFilter();
                else ApplyLargeFilesFilter();
            }

            IsReviewOpen = false;
            StatusMessage = skipped == 0
                ? $"Moved {moved} item(s) ({ByteFormatter.Format(movedBytes)}) to the Recycle Bin."
                : $"Moved {moved} item(s) ({ByteFormatter.Format(movedBytes)}) to the Recycle Bin; {skipped} skipped.";
            _logger.Info($"Files page Recycle: moved {moved} item(s) / {movedBytes} bytes; skipped {skipped}.");
            UpdateSelectionSummary();
        }
        catch (Exception ex)
        {
            StatusMessage = $"Recycle failed: {ex.Message}";
            _logger.Error("FilesPage Recycle failed.", ex);
        }
        finally
        {
            IsBusy = false;
        }
    }
}
