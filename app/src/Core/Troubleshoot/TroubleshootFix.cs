// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Elevation;

namespace PCManager.Core.Troubleshoot;

public enum TroubleshootCategory
{
    Internet,
    WindowsUpdate,
    Taskbar,
    SystemFiles,
    Audio,
    Bluetooth,
    Printer,
    Disk,
    Fpm,
}

public sealed record TroubleshootFix(
    string Id,
    TroubleshootCategory Category,
    string Title,
    string Explanation,
    string Preview,
    bool RequiresElevation,
    HelperCommand? HelperCommand = null,
    TroubleshootRequest? Request = null);

public static class TroubleshootCatalog
{
    public static IReadOnlyList<TroubleshootFix> All { get; } = new[]
    {
        new TroubleshootFix(
            "network-diagnose",
            TroubleshootCategory.Internet,
            "Diagnose network",
            "Tests the active adapter, gateway, DNS and public internet endpoints.",
            "Run read-only network diagnostics. No network settings are changed.",
            false),
        new TroubleshootFix(
            "network-flush-dns",
            TroubleshootCategory.Internet,
            "Flush DNS",
            "Clears the local DNS resolver cache.",
            "Run ipconfig /flushdns through the existing network diagnostic service.",
            false),
        new TroubleshootFix(
            "update-restart-services",
            TroubleshootCategory.WindowsUpdate,
            "Restart Windows Update services",
            "Restarts wuauserv and bits only.",
            "Restart the two allow-listed Windows Update services through the elevated helper.",
            true,
            HelperCommand.RestartService,
            new TroubleshootRequest { ServiceName = "wuauserv" }),
        new TroubleshootFix(
            "taskbar-restart-explorer",
            TroubleshootCategory.Taskbar,
            "Restart Explorer",
            "Restarts the Windows shell to rebuild the taskbar and Start experience.",
            "Run the existing taskbar repair that restarts explorer.exe.",
            false),
        new TroubleshootFix(
            "sfc-verify",
            TroubleshootCategory.SystemFiles,
            "Check system files",
            "Runs SFC verify-only to report missing or changed protected files.",
            "Run sfc.exe /verifyonly through the elevated helper.",
            true,
            HelperCommand.RunSfc,
            new TroubleshootRequest { Action = "VerifyOnly" }),
        new TroubleshootFix(
            "sfc-repair",
            TroubleshootCategory.SystemFiles,
            "Repair system files",
            "Runs SFC scan now to repair protected system files.",
            "Run sfc.exe /scannow through the elevated helper.",
            true,
            HelperCommand.RunSfc,
            new TroubleshootRequest { Action = "ScanNow" }),
        new TroubleshootFix(
            "dism-scan",
            TroubleshootCategory.SystemFiles,
            "Scan component store",
            "Checks the Windows component store for corruption.",
            "Run dism.exe /Online /Cleanup-Image /ScanHealth.",
            true,
            HelperCommand.RunDism,
            new TroubleshootRequest { Action = "ScanHealth" }),
        new TroubleshootFix(
            "dism-restore",
            TroubleshootCategory.SystemFiles,
            "Restore component store",
            "Runs DISM RestoreHealth. This can take a long time.",
            "Run dism.exe /Online /Cleanup-Image /RestoreHealth.",
            true,
            HelperCommand.RunDism,
            new TroubleshootRequest { Action = "RestoreHealth" }),
        new TroubleshootFix(
            "audio-restart",
            TroubleshootCategory.Audio,
            "Restart audio service",
            "Restarts audiosrv only.",
            "Restart the allow-listed audiosrv service.",
            true,
            HelperCommand.RestartService,
            new TroubleshootRequest { ServiceName = "audiosrv" }),
        new TroubleshootFix(
            "bluetooth-restart",
            TroubleshootCategory.Bluetooth,
            "Restart Bluetooth service",
            "Restarts bthserv only.",
            "Restart the allow-listed bthserv service.",
            true,
            HelperCommand.RestartService,
            new TroubleshootRequest { ServiceName = "bthserv" }),
        new TroubleshootFix(
            "printer-restart",
            TroubleshootCategory.Printer,
            "Restart print spooler",
            "Restarts Spooler only.",
            "Restart the allow-listed spooler service.",
            true,
            HelperCommand.RestartService,
            new TroubleshootRequest { ServiceName = "Spooler" }),
        new TroubleshootFix(
            "disk-chkdsk",
            TroubleshootCategory.Disk,
            "Scan system drive",
            "Runs the online read-only CHKDSK scan mode.",
            "Run chkdsk.exe C:\\ /scan. No /f or /r fix is included.",
            true,
            HelperCommand.ChkdskScan,
            new TroubleshootRequest { Volume = "C:" }),
        new TroubleshootFix(
            "fpm-readiness",
            TroubleshootCategory.Fpm,
            "Check FPM readiness",
            "Checks helper, logs, rule packs and storage thresholds.",
            "Run the read-only maintenance readiness check.",
            false),
    };

    public static TroubleshootFix? Find(string id) =>
        All.FirstOrDefault(fix => string.Equals(fix.Id, id, StringComparison.OrdinalIgnoreCase));

    public static string CategoryLabel(TroubleshootCategory category) =>
        category switch
        {
            TroubleshootCategory.Internet => "Internet",
            TroubleshootCategory.WindowsUpdate => "Windows Update",
            TroubleshootCategory.Taskbar => "Taskbar",
            TroubleshootCategory.SystemFiles => "System files",
            TroubleshootCategory.Audio => "Audio",
            TroubleshootCategory.Bluetooth => "Bluetooth",
            TroubleshootCategory.Printer => "Printer",
            TroubleshootCategory.Disk => "Disk",
            TroubleshootCategory.Fpm => "FPM",
            _ => "Other",
        };
}
