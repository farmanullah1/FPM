using System.Diagnostics;
using System.IO.Pipes;
using System.ServiceProcess;
using System.Text;
using System.Text.Json;
using PCManager.Core.Elevation;
using PCManager.Core.Formatting;
using PCManager.Core;

namespace PCManager.Helper;

/// <summary>
/// One-shot elevated worker. It accepts one typed request over a current-user-only pipe, performs
/// a fixed operation, answers, and exits. It never accepts a path, command line, executable or
/// service name from the client.
/// </summary>
internal static class Program
{
    private const int MaxRequestBytes = 8192;
    private const int ConnectTimeoutSeconds = 60;

    private static readonly JsonSerializerOptions JsonOptions = new(JsonSerializerDefaults.Web);
    private static readonly string[] UpdateServices = { "wuauserv", "bits" };

    [STAThread]
    private static int Main(string[] args)
    {
        try
        {
            return RunAsync(args).GetAwaiter().GetResult();
        }
        catch (Exception ex)
        {
            Log($"FATAL {ex.GetType().Name}: {ex.Message}");
            return 1;
        }
    }

    private static async Task<int> RunAsync(string[] args)
    {
        string pipeName = ResolvePipeName(args);

        using var server = PipeEndpoint.Create(pipeName);

        using var connectTimeout = new CancellationTokenSource(TimeSpan.FromSeconds(ConnectTimeoutSeconds));

        try
        {
            await server.WaitForConnectionAsync(connectTimeout.Token).ConfigureAwait(false);
        }
        catch (OperationCanceledException)
        {
            Log("No client connected before the timeout.");
            return 0;
        }

        using var reader = new StreamReader(
            server,
            Encoding.UTF8,
            detectEncodingFromByteOrderMarks: false,
            bufferSize: 4096,
            leaveOpen: true);

        using var writer = new StreamWriter(
            server,
            new UTF8Encoding(encoderShouldEmitUTF8Identifier: false),
            bufferSize: 4096,
            leaveOpen: true)
        {
            AutoFlush = true,
            NewLine = "\n"
        };

        HelperRequest? request = null;

        try
        {
            string? line = await ReadLimitedLineAsync(server, MaxRequestBytes, connectTimeout.Token)
                .ConfigureAwait(false);

            if (line is null)
            {
                Log("Request was empty or larger than the limit.");
                return 2;
            }

            request = JsonSerializer.Deserialize<HelperRequest>(line, JsonOptions);

            if (request is null)
            {
                Log("Request could not be parsed.");
                return 2;
            }

            HelperResponse response = await DispatchAsync(request).ConfigureAwait(false);
            await writer.WriteLineAsync(JsonSerializer.Serialize(response, JsonOptions)).ConfigureAwait(false);
            await writer.FlushAsync().ConfigureAwait(false);
            return 0;
        }
        catch (Exception ex)
        {
            Log($"Request failed: {ex.GetType().Name}: {ex.Message}");

            if (request is not null)
            {
                try
                {
                    HelperResponse response = Failure(request, $"The helper failed: {ex.Message}");
                    await writer.WriteLineAsync(JsonSerializer.Serialize(response, JsonOptions))
                        .ConfigureAwait(false);
                    await writer.FlushAsync().ConfigureAwait(false);
                }
                catch
                {
                    // The client is already gone; the log has the details.
                }
            }

            return 1;
        }
    }

    private static async Task<HelperResponse> DispatchAsync(HelperRequest request)
        => request.Command switch
        {
            HelperCommand.CleanRule => CleanRule(request),
            HelperCommand.CreateRestorePoint => await CreateRestorePointAsync(request).ConfigureAwait(false),
            HelperCommand.ManageHostsBlock => ManageHostsBlock(request),
            HelperCommand.RunSfc => RunSfc(request),
            HelperCommand.RunDism => RunDism(request),
            HelperCommand.RestartService => RestartService(request),
            HelperCommand.ChkdskScan => ChkdskScan(request),
            HelperCommand.EnableSandboxFeature => EnableSandboxFeature(request),
            HelperCommand.ApplyTweak or HelperCommand.RevertTweak or HelperCommand.DetectTweak
                => DebloatCommands.Handle(request),
            _ => Failure(request, "Unsupported helper command.")
        };

    private static HelperResponse RunSfc(HelperRequest request)
    {
        if (!TroubleshootCommandValidator.TryValidate(
                HelperCommand.RunSfc,
                request.Troubleshoot,
                out string action,
                out _,
                out _))
        {
            return Failure(request, "Unsupported SFC mode.");
        }

        string arguments = action == "ScanNow"
            ? "/scannow"
            : "/verifyonly";
        ProcessResult result = RunFixedProcess("sfc.exe", arguments, TimeSpan.FromMinutes(20));

        return result.Success
            ? Success(request, 0, 0, 0, $"SFC {action} completed.")
            : Failure(request, $"SFC {action} failed: {result.Message}");
    }

    private static HelperResponse RunDism(HelperRequest request)
    {
        if (!TroubleshootCommandValidator.TryValidate(
                HelperCommand.RunDism,
                request.Troubleshoot,
                out string action,
                out _,
                out _))
        {
            return Failure(request, "Unsupported DISM mode.");
        }

        string arguments = action == "RestoreHealth"
            ? "/Online /Cleanup-Image /RestoreHealth"
            : "/Online /Cleanup-Image /ScanHealth";
        ProcessResult result = RunFixedProcess("dism.exe", arguments, TimeSpan.FromMinutes(30));

        return result.Success
            ? Success(request, 0, 0, 0, $"DISM {action} completed.")
            : Failure(request, $"DISM {action} failed: {result.Message}");
    }

    private static HelperResponse RestartService(HelperRequest request)
    {
        if (!TroubleshootCommandValidator.TryValidate(
                HelperCommand.RestartService,
                request.Troubleshoot,
                out _,
                out string serviceName,
                out _))
        {
            return Failure(request, "Unsupported service name.");
        }

        try
        {
            using var controller = new ServiceController(serviceName);
            if (controller.Status != ServiceControllerStatus.Stopped)
            {
                controller.Stop();
                controller.WaitForStatus(ServiceControllerStatus.Stopped, TimeSpan.FromSeconds(30));
            }

            controller.Start();
            controller.WaitForStatus(ServiceControllerStatus.Running, TimeSpan.FromSeconds(30));
            return Success(request, 0, 0, 0, $"Service {serviceName} restarted.");
        }
        catch (Exception ex)
        {
            return Failure(request, $"Could not restart {serviceName}: {ex.Message}");
        }
    }

    private static HelperResponse ChkdskScan(HelperRequest request)
    {
        if (!TroubleshootCommandValidator.TryValidate(
                HelperCommand.ChkdskScan,
                request.Troubleshoot,
                out _,
                out _,
                out string volume))
        {
            return Failure(request, "Unsupported volume.");
        }

        string drive = volume.TrimEnd('\\');
        ProcessResult result = RunFixedProcess("chkdsk.exe", $"{drive} /scan", TimeSpan.FromMinutes(30));
        return result.Success
            ? Success(request, 0, 0, 0, $"CHKDSK scan requested for {drive}.")
            : Failure(request, $"CHKDSK scan failed: {result.Message}");
    }

    /// <summary>
    /// Enables the documented Windows Sandbox optional feature with fixed DISM arguments. The
    /// client cannot supply a feature name, path or command line. DISM's 3010 means the feature
    /// is enabled but needs a restart; FPM reports that and never restarts Windows itself.
    /// </summary>
    private static HelperResponse EnableSandboxFeature(HelperRequest request)
    {
        ProcessResult result = RunFixedProcess(
            "dism.exe",
            "/Online /Enable-Feature /FeatureName:Containers-DisposableClientVM /All /NoRestart",
            TimeSpan.FromMinutes(15),
            allowRebootExit: true);

        return result.Success
            ? Success(request, 0, 0, 0, "Windows Sandbox was enabled. Restart Windows before using it.")
            : Failure(request, $"Windows Sandbox could not be enabled: {result.Message}");
    }

    private static ProcessResult RunFixedProcess(
        string fileName,
        string arguments,
        TimeSpan timeout,
        bool allowRebootExit = false)
    {
        using var process = Process.Start(new ProcessStartInfo
        {
            FileName = fileName,
            Arguments = arguments,
            UseShellExecute = false,
            CreateNoWindow = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
        });

        if (process is null)
        {
            return ProcessResult.Fail($"Could not start {fileName}.");
        }

        string stdout = process.StandardOutput.ReadToEnd();
        string stderr = process.StandardError.ReadToEnd();
        if (!process.WaitForExit((int)timeout.TotalMilliseconds))
        {
            process.Kill(true);
            return ProcessResult.Fail($"{fileName} timed out.");
        }

        string detail = string.IsNullOrWhiteSpace(stderr) ? stdout : stderr;
        return process.ExitCode == 0 || (allowRebootExit && process.ExitCode == 3010)
            ? ProcessResult.Ok(detail)
            : ProcessResult.Fail(detail);
    }

    private static HelperResponse CleanRule(HelperRequest request)
    {
        if (!ElevatedCleanTargets.TryGet(request.RuleId, out ElevatedCleanTarget target))
        {
            return Failure(request, $"Unknown cleanup rule '{request.RuleId}'.");
        }

        if (target.Roots.All(root => !Directory.Exists(root)))
        {
            return Success(request, 0, 0, 0, "Nothing to remove; the folder does not exist.");
        }

        var stopped = new List<ServiceController>();

        try
        {
            if (target.StopUpdateServices)
            {
                foreach (string name in UpdateServices)
                {
                    TryStopService(name, stopped);
                }
            }

            long bytes = 0;
            int deleted = 0;
            int skipped = 0;
            DateTime cutoff = DateTime.UtcNow - target.MinimumAge;

            foreach (string root in target.Roots.Where(Directory.Exists))
            {
                CountAndDelete(root, cutoff, ref bytes, ref deleted, ref skipped);
                DeleteEmptySubfolders(root);
            }

            string message = deleted == 0
                ? skipped == 0
                    ? "Nothing matched the rule; the folder was already clean."
                    : $"Nothing was removed; {skipped:N0} file(s) were in use or protected."
                : $"{ByteFormatter.Format(bytes)} removed from {deleted:N0} file(s)" +
                  (skipped > 0 ? $"; {skipped:N0} skipped." : ".");

            Log($"CleanRule {target.RuleId}: {deleted} deleted, {skipped} skipped, {bytes} bytes.");

            return Success(request, bytes, deleted, skipped, message);
        }
        catch (Exception ex)
        {
            Log($"CleanRule {target.RuleId} failed: {ex}");
            return Failure(request, $"The cleanup failed: {ex.Message}");
        }
        finally
        {
            foreach (ServiceController service in stopped)
            {
                try
                {
                    service.Start();
                }
                catch (Exception ex)
                {
                    Log($"Could not restart {service.ServiceName}: {ex.Message}");
                }
                finally
                {
                    service.Dispose();
                }
            }
        }
    }

    private static void CountAndDelete(
        string root,
        DateTime cutoff,
        ref long bytes,
        ref int deleted,
        ref int skipped)
    {
        string rootPrefix = Path.GetFullPath(root)
            .TrimEnd(Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar) +
            Path.DirectorySeparatorChar;

        var options = new EnumerationOptions
        {
            RecurseSubdirectories = true,
            IgnoreInaccessible = true,
            // Reparse points are neither followed nor deleted.
            AttributesToSkip = FileAttributes.ReparsePoint
        };

        foreach (string path in Directory.EnumerateFiles(root, "*", options))
        {
            try
            {
                string fullPath = Path.GetFullPath(path);

                if (!fullPath.StartsWith(rootPrefix, StringComparison.OrdinalIgnoreCase))
                {
                    skipped++;
                    continue;
                }

                var file = new FileInfo(fullPath);

                if (file.LastWriteTimeUtc > cutoff)
                {
                    continue;
                }

                if ((file.Attributes & FileAttributes.ReparsePoint) != 0)
                {
                    skipped++;
                    continue;
                }

                long length = file.Length;

                if ((file.Attributes & FileAttributes.ReadOnly) != 0)
                {
                    file.Attributes = FileAttributes.Normal;
                }

                file.Delete();
                bytes += length;
                deleted++;
            }
            catch (UnauthorizedAccessException)
            {
                skipped++;
            }
            catch (IOException)
            {
                skipped++;
            }
            catch (Exception ex)
            {
                skipped++;
                Log($"Delete failed for {path}: {ex.Message}");
            }
        }
    }

    private static void DeleteEmptySubfolders(string root)
    {
        try
        {
            var directories = new DirectoryInfo(root)
                .EnumerateDirectories("*", new EnumerationOptions
                {
                    RecurseSubdirectories = true,
                    IgnoreInaccessible = true,
                    AttributesToSkip = FileAttributes.ReparsePoint
                })
                .OrderByDescending(directory => directory.FullName.Length)
                .ToList();

            foreach (DirectoryInfo directory in directories)
            {
                try
                {
                    if (!directory.EnumerateFileSystemInfos().Any())
                    {
                        directory.Delete();
                    }
                }
                catch
                {
                    // Still in use; it stays for the next run.
                }
            }
        }
        catch
        {
            // Best-effort; the root is never removed.
        }
    }

    private static async Task<HelperResponse> CreateRestorePointAsync(HelperRequest request)
    {
        try
        {
            var startInfo = new ProcessStartInfo("powershell.exe")
            {
                UseShellExecute = false,
                CreateNoWindow = true,
                RedirectStandardOutput = true,
                RedirectStandardError = true
            };

            startInfo.ArgumentList.Add("-NoProfile");
            startInfo.ArgumentList.Add("-NonInteractive");
            startInfo.ArgumentList.Add("-ExecutionPolicy");
            startInfo.ArgumentList.Add("Bypass");
            startInfo.ArgumentList.Add("-Command");
            // Fixed command; no user input is interpolated.
            startInfo.ArgumentList.Add(
                "Checkpoint-Computer -RestorePointType 'MODIFY_SETTINGS' -Description 'Farmanullah PC Manager cleanup'");

            using var process = Process.Start(startInfo);

            if (process is null)
            {
                return Failure(request, "Windows did not start the restore-point command.");
            }

            using var timeout = new CancellationTokenSource(TimeSpan.FromMinutes(3));
            string stdout = await process.StandardOutput.ReadToEndAsync(timeout.Token).ConfigureAwait(false);
            string stderr = await process.StandardError.ReadToEndAsync(timeout.Token).ConfigureAwait(false);

            await process.WaitForExitAsync(timeout.Token).ConfigureAwait(false);

            if (process.ExitCode == 0)
            {
                Log("Restore point created.");
                return Success(request, 0, 0, 0, "A System Restore point was created.");
            }

            string detail = FirstLine(stderr) ?? FirstLine(stdout) ?? $"exit code {process.ExitCode}";
            Log($"Restore point failed: {detail}");
            return Failure(request, $"System Restore did not create a point: {detail}");
        }
        catch (OperationCanceledException)
        {
            return Failure(request, "System Restore did not finish within 3 minutes.");
        }
        catch (Exception ex)
        {
            Log($"Restore point failed: {ex}");
            return Failure(request, $"System Restore failed: {ex.Message}");
        }
    }

    private static readonly string HostsPath = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.System),
        "drivers",
        "etc",
        "hosts");

    private const int MaxHostsDomains = 100;

    /// <summary>
    /// Replaces the marker-delimited FPM block in the hosts file, or removes it when no domains
    /// are supplied. The helper always writes a timestamped backup before changing the file.
    /// </summary>
    private static HelperResponse ManageHostsBlock(HelperRequest request)
    {
        try
        {
            if (!File.Exists(HostsPath))
            {
                return Failure(request, "The Windows hosts file was not found.");
            }

            List<string> domains = (request.Domains ?? new List<string>())
                .Where(domain => !string.IsNullOrWhiteSpace(domain))
                .Select(domain => domain.Trim().ToLowerInvariant())
                .Distinct(StringComparer.OrdinalIgnoreCase)
                .ToList();

            if (domains.Count > MaxHostsDomains)
            {
                return Failure(request, $"At most {MaxHostsDomains} domains can be blocked at once.");
            }

            string? invalid = domains.FirstOrDefault(domain => !IsValidDomain(domain));

            if (invalid is not null)
            {
                return Failure(request, $"'{invalid}' is not a valid domain name.");
            }

            string original = File.ReadAllText(HostsPath);

            if (domains.Count == 0)
            {
                if (!HostsFileContent.HasBlock(original))
                {
                    return Success(request, 0, 0, 0, "No FPM hosts block was present.");
                }

                string backup = BackupHostsFile();
                File.WriteAllText(
                    HostsPath,
                    HostsFileContent.RemoveBlock(original),
                    new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
                Log($"Hosts block removed.");
                return Success(request, 0, 0, 0, $"FPM hosts block removed. Backup: {backup}");
            }

            string updated = HostsFileContent.ApplyBlock(original, domains);

            string backupPath = BackupHostsFile();
            File.WriteAllText(HostsPath, updated, new UTF8Encoding(encoderShouldEmitUTF8Identifier: false));
            Log($"Hosts block written: {domains.Count} domain(s).");

            return Success(
                request,
                0,
                0,
                0,
                $"Blocked {domains.Count} domain(s) in the hosts file. Backup: {backupPath}");
        }
        catch (UnauthorizedAccessException)
        {
            return Failure(request, "Administrator access to the hosts file was denied.");
        }
        catch (Exception ex)
        {
            Log($"ManageHostsBlock failed: {ex}");
            return Failure(request, $"The hosts file could not be updated: {ex.Message}");
        }
    }

    /// <summary>Newest timestamped hosts backups kept; older ones are pruned on each write.</summary>
    private const int MaxHostsBackups = HostsBackupRetention.DefaultKeep;

    private static string BackupHostsFile()
    {
        string directory = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "FPM",
            "backups");
        Directory.CreateDirectory(directory);

        string path = Path.Combine(directory, $"hosts-{DateTime.Now:yyyyMMdd-HHmmss}.hosts");
        File.Copy(HostsPath, path, overwrite: true);
        PruneHostsBackups(directory);
        return path;
    }

    /// <summary>
    /// Deletes only FPM's own timestamped hosts backups beyond the newest
    /// <see cref="MaxHostsBackups"/>; unrelated files in the folder are never touched.
    /// </summary>
    private static void PruneHostsBackups(string directory)
    {
        try
        {
            string[] existing = Directory.GetFiles(directory, HostsBackupRetention.SearchPattern);

            foreach (string obsolete in HostsBackupRetention.SelectObsolete(existing, MaxHostsBackups))
            {
                try
                {
                    File.Delete(obsolete);
                    Log($"Pruned old hosts backup {Path.GetFileName(obsolete)}.");
                }
                catch (Exception ex)
                {
                    Log($"Could not delete old hosts backup {obsolete}: {ex.Message}");
                }
            }
        }
        catch (Exception ex)
        {
            // Retention is housekeeping; it must never fail the backup that just succeeded.
            Log($"Could not prune hosts backups: {ex.Message}");
        }
    }

    private static bool IsValidDomain(string domain)
    {
        if (domain.Length is < 4 or > 253 || !domain.Contains('.', StringComparison.Ordinal))
        {
            return false;
        }

        string[] labels = domain.Split('.');

        if (labels.Length < 2 || labels[^1].Length < 2)
        {
            return false;
        }

        foreach (string label in labels)
        {
            if (label.Length is 0 or > 63 || label[0] == '-' || label[^1] == '-')
            {
                return false;
            }

            if (label.Any(c => !char.IsAsciiLetterOrDigit(c) && c != '-'))
            {
                return false;
            }
        }

        return true;
    }

    private static void TryStopService(string name, List<ServiceController> stopped)
    {
        ServiceController? service = null;

        try
        {
            service = new ServiceController(name);

            if (service.Status != ServiceControllerStatus.Running)
            {
                service.Dispose();
                return;
            }

            service.Stop();

            // Record it before waiting: if the wait times out, the finally block must still
            // attempt to start it again rather than leave Windows Update stopped.
            stopped.Add(service);
            service.WaitForStatus(ServiceControllerStatus.Stopped, TimeSpan.FromSeconds(20));
            Log($"Stopped service {name}.");
        }
        catch (Exception ex)
        {
            service?.Dispose();
            Log($"Could not stop {name}: {ex.Message}");
        }
    }

    private static async Task<string?> ReadLimitedLineAsync(
        Stream stream,
        int maxBytes,
        CancellationToken cancellationToken)
    {
        var buffer = new byte[maxBytes + 1];
        int total = 0;

        while (total < maxBytes)
        {
            int read = await stream.ReadAsync(buffer.AsMemory(total, 1), cancellationToken)
                .ConfigureAwait(false);

            if (read == 0)
            {
                break;
            }

            if (buffer[total] == (byte)'\n')
            {
                break;
            }

            total++;
        }

        // A full buffer means the client sent more than one request line.

        if (total >= maxBytes || (total > 0 && buffer[total - 1] != (byte)'\n' && total == maxBytes))
        {
            return null;
        }

        string line = Encoding.UTF8.GetString(buffer, 0, total).TrimEnd('\r');
        return string.IsNullOrWhiteSpace(line) ? null : line;
    }

    private static string ResolvePipeName(string[] args)
    {
        const string prefix = "FPM.Helper.";
        const string legacyPrefix = "FarmanullahPCManager.Helper.";

        if (args.Length > 0 &&
            (args[0].StartsWith(prefix, StringComparison.Ordinal) || args[0].StartsWith(legacyPrefix, StringComparison.Ordinal)) &&
            args[0].IndexOfAny(new[] { '\\', '/', ':', '\0' }) < 0)
        {
            return args[0];
        }

        // Fallback for a manual launch; the normal client always supplies the name.
        try
        {
            using var identity = System.Security.Principal.WindowsIdentity.GetCurrent();
            return prefix + (identity.User?.Value ?? Environment.UserName);
        }
        catch
        {
            return prefix + Environment.UserName;
        }
    }

    private static HelperResponse Success(
        HelperRequest request,
        long bytes,
        int deleted,
        int skipped,
        string message)
        => new()
        {
            Success = true,
            BytesFreed = bytes,
            FilesDeleted = deleted,
            FilesSkipped = skipped,
            Message = message,
            RequestId = request.RequestId
        };

    private static HelperResponse Failure(HelperRequest request, string message)
        => new()
        {
            Success = false,
            Message = message,
            RequestId = request.RequestId
        };

    private static string? FirstLine(string? text)
    {
        string? line = text?
            .Split('\n', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries)
            .FirstOrDefault(candidate => candidate.Length > 0);

        if (line is null)
        {
            return null;
        }

        return line.Length > 300 ? line[..300] : line;
    }

    private static void Log(string message)
    {
        try
        {
            string directory = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "FarmanullahPCManager",
                "logs");

            Directory.CreateDirectory(directory);
            File.AppendAllText(
                Path.Combine(directory, $"helper-{DateTime.Now:yyyyMMdd}.log"),
                $"{DateTime.Now:HH:mm:ss} {message}{Environment.NewLine}");
        }
        catch
        {
            // The helper must not fail because its own log is unavailable.
        }
    }

    private readonly record struct ProcessResult(bool Success, string Message)
    {
        public static ProcessResult Ok(string message) => new(true, message);
        public static ProcessResult Fail(string message) => new(false, message);
    }
}
