// SPDX-License-Identifier: GPL-3.0-or-later
using System.Text.Json;
using PCManager.Core;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Storage;

/// <summary>
/// Keeps optional local free-space snapshots beside FPM's other data (never outside the data root)
/// and turns them into forecasts. A missing or corrupt history is reported, not silently reset.
/// </summary>
public sealed class GrowthWatchService : IGrowthWatchService
{
    private const int SnapshotIntervalHours = 6;

    private static readonly JsonSerializerOptions JsonOptions = new() { WriteIndented = true };

    private readonly IStorageService _storage;
    private readonly IAppLogger _logger;
    private readonly string _filePath;
    private readonly string _exportFolder;
    private readonly Func<DateTime> _clock;

    private GrowthWatchState? _state;
    private string? _loadError;

    public GrowthWatchService(
        IStorageService storage,
        IAppLogger logger,
        string? dataRoot = null,
        Func<DateTime>? clock = null)
    {
        _storage = storage;
        _logger = logger;
        _clock = clock ?? (() => DateTime.UtcNow);

        string folder = Path.Combine(dataRoot ?? AppInfo.DataFolder, "storage");
        _filePath = Path.Combine(folder, "growth.json");
        _exportFolder = Path.Combine(folder, "exports");
    }

    public string HistoryFilePath => _filePath;

    public SnapshotRetention Retention
    {
        get
        {
            EnsureLoaded();
            return _state?.Settings.Retention ?? SnapshotRetention.Days30;
        }
    }

    public bool IsPaused
    {
        get
        {
            EnsureLoaded();
            return _state?.Settings.Paused == true;
        }
    }

    public string ExportFolder => _exportFolder;

    public async Task<StorageGrowthReport> GetReportAsync(
        bool recordSnapshot,
        CancellationToken cancellationToken = default)
    {
        try
        {
            IReadOnlyList<DriveSpace> drives = await _storage.GetDrivesAsync(cancellationToken);
            DateTime now = _clock();
            EnsureLoaded();

            if (_state is null)
            {
                return Unavailable($"Growth watch history could not be read: {_loadError}");
            }

            List<VolumeSnapshot> volumes = drives
                .Where(drive => drive.TotalBytes > 0)
                .Select(drive => new VolumeSnapshot(drive.Name, drive.TotalBytes, drive.FreeBytes))
                .ToList();

            if (recordSnapshot && !_state.Settings.Paused && volumes.Count > 0 && ShouldRecord(now))
            {
                _state.Snapshots.Add(new StorageSnapshot(now, volumes));
                Prune(now);
                Save();
            }

            List<VolumeGrowthRow> rows = volumes
                .Select(volume => Analyze(volume, now))
                .ToList();

            string message = volumes.Count == 0
                ? "No fixed drive reported a size, so there is nothing to watch."
                : $"{_state.Snapshots.Count} snapshot(s) kept; {rows.Count} volume(s) watched.";

            return new StorageGrowthReport(true, message, rows, _state.Snapshots.Count);
        }
        catch (Exception ex)
        {
            _logger.Error("Growth watch could not read drive space.", ex);
            return Unavailable($"Drive space could not be read: {ex.Message}");
        }
    }

    public void SetPaused(bool paused)
    {
        GrowthWatchState? state = Guarded();
        if (state is null)
        {
            return;
        }

        state.Settings.Paused = paused;
        Save();
    }

    public void SetRetention(SnapshotRetention retention)
    {
        GrowthWatchState? state = Guarded();
        if (state is null)
        {
            return;
        }

        state.Settings.Retention = retention;
        Prune(_clock());
        Save();
    }

    public void SetLimits(string volumeName, double minimumFreeGb, double budgetUsedGb)
    {
        GrowthWatchState? state = Guarded();
        if (state is null || string.IsNullOrWhiteSpace(volumeName))
        {
            return;
        }

        state.Settings.Limits[volumeName] = new VolumeLimits(
            Math.Max(0, minimumFreeGb),
            Math.Max(0, budgetUsedGb));
        Save();
    }

    public void ClearHistory()
    {
        GrowthWatchState? state = Guarded();
        if (state is null)
        {
            return;
        }

        state.Snapshots.Clear();
        Save();
    }

    public string Export()
    {
        GrowthWatchState state = Guarded()
            ?? throw new InvalidOperationException(
                $"Growth watch history could not be read: {_loadError}");

        Directory.CreateDirectory(_exportFolder);
        string path = Path.Combine(
            _exportFolder,
            $"growth-export-{_clock():yyyyMMdd-HHmmss}.json");
        File.WriteAllText(path, JsonSerializer.Serialize(state, JsonOptions));
        return path;
    }

    private VolumeGrowthRow Analyze(VolumeSnapshot volume, DateTime now)
    {
        GrowthWatchState state = _state!;
        VolumeLimits limits = state.Settings.Limits.TryGetValue(volume.Name, out VolumeLimits? configured)
            ? configured
            : new VolumeLimits();

        var points = new List<VolumePoint>();
        foreach (StorageSnapshot snapshot in state.Snapshots)
        {
            VolumeSnapshot? item = snapshot.Volumes
                .FirstOrDefault(entry => entry.Name == volume.Name);

            if (item is not null)
            {
                points.Add(new VolumePoint(snapshot.CapturedUtc, item.FreeBytes));
            }
        }

        points.Sort((left, right) => left.CapturedUtc.CompareTo(right.CapturedUtc));
        return GrowthForecastCalculator.Analyze(volume, points, limits, now);
    }

    private bool ShouldRecord(DateTime now)
    {
        DateTime? last = _state!.Snapshots.Count == 0
            ? null
            : _state.Snapshots.Max(snapshot => snapshot.CapturedUtc);

        return last is null || (now - last.Value).TotalHours >= SnapshotIntervalHours;
    }

    private void Prune(DateTime now)
    {
        int days = (int)_state!.Settings.Retention;
        if (days <= 0)
        {
            return;
        }

        DateTime cutoff = now.AddDays(-days);
        _state.Snapshots.RemoveAll(snapshot => snapshot.CapturedUtc < cutoff);
    }

    private GrowthWatchState? Guarded()
    {
        EnsureLoaded();

        if (_state is null)
        {
            _logger.Error($"Growth watch history could not be read: {_loadError}");
        }

        return _state;
    }

    private void EnsureLoaded()
    {
        if (_state is not null || _loadError is not null)
        {
            return;
        }

        try
        {
            if (!File.Exists(_filePath))
            {
                _state = new GrowthWatchState();
                return;
            }

            string json = File.ReadAllText(_filePath);
            _state = JsonSerializer.Deserialize<GrowthWatchState>(json) ?? new GrowthWatchState();
        }
        catch (Exception ex)
        {
            _logger.Error("Growth watch history could not be read.", ex);
            _loadError = ex.Message;
        }
    }

    private void Save()
    {
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(_filePath)!);
            File.WriteAllText(_filePath, JsonSerializer.Serialize(_state, JsonOptions));
        }
        catch (Exception ex)
        {
            _logger.Error("Growth watch history could not be saved.", ex);
        }
    }

    private static StorageGrowthReport Unavailable(string reason) =>
        new(false, reason, Array.Empty<VolumeGrowthRow>(), 0, reason);
}
