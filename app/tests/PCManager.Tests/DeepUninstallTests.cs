// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.Services.Abstractions;
using PCManager.Services.Apps;
using PCManager.Services.Toolbox;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class DeepUninstallTests
{
    [Fact]
    public void Install_date_parser_reads_the_registry_yyyyMMdd_shape()
    {
        DateTime? date = InstalledAppService.ParseInstallDate("20240131");

        Assert.Equal(new DateTime(2024, 1, 31), date);
        Assert.Null(InstalledAppService.ParseInstallDate(""));
        Assert.Null(InstalledAppService.ParseInstallDate("not-a-date"));
    }

    [Fact]
    public async Task Real_registry_apps_sort_by_the_shared_size_and_name_order()
    {
        var service = new InstalledAppService(new NoopLauncher());
        IReadOnlyList<InstalledApp> apps = await service.GetInstalledAppsAsync();

        Assert.NotEmpty(apps);

        IReadOnlyList<InstalledApp> bySize =
            InstalledAppOrdering.Sort(apps, InstalledAppSort.Size);
        IReadOnlyList<InstalledApp> byName =
            InstalledAppOrdering.Sort(apps, InstalledAppSort.Name);

        Assert.Equal(apps.Count, bySize.Count);
        Assert.Equal(apps.Count, byName.Count);
        Assert.True(bySize.Zip(bySize.Skip(1)).All(pair => pair.First.SizeBytes >= pair.Second.SizeBytes));

        for (int index = 0; index < byName.Count - 1; index++)
        {
            Assert.True(
                StringComparer.CurrentCultureIgnoreCase.Compare(byName[index].Name, byName[index + 1].Name) <= 0,
                $"{byName[index].Name} came before {byName[index + 1].Name}");
        }
    }

    [Fact]
    public void Signature_service_reads_a_real_signed_windows_binary_and_reports_an_unsigned_one()
    {
        var signatures = new AppSignatureService();
        string? embeddedSigned = new[]
        {
            Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86),
                "Microsoft", "Edge", "Application", "msedge.exe"),
            Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),
                "Git", "cmd", "git.exe")
        }.FirstOrDefault(File.Exists);

        // Catalog-signed Windows binaries are not readable by CreateFromSignedFile; use a
        // third-party embedded signature when this PC has one, and always verify the unsigned path.
        if (embeddedSigned is not null)
        {
            Assert.StartsWith("Signed by ", signatures.Inspect($"{embeddedSigned},0"));
        }

        string unsignedAssembly = typeof(AppSignatureService).Assembly.Location;
        Assert.Equal("Unsigned", signatures.Inspect(unsignedAssembly));
    }

    [Fact]
    public void Icon_resolver_strips_the_registry_index_and_keeps_real_paths()
    {
        string notepad = Path.Combine(Environment.SystemDirectory, "notepad.exe");

        Assert.Equal(notepad, AppIconLoader.ResolveExecutable($"\"{notepad}\",0"));
        Assert.Null(AppIconLoader.ResolveExecutable("C:\\missing\\app.exe"));
        Assert.Null(AppIconLoader.ResolveExecutable(string.Empty));
    }

    private sealed class NoopLauncher : IToolLauncher
    {
        public void Start(string fileName, string? arguments = null)
        {
        }

        public void OpenUri(string uri)
        {
        }

        public void OpenFolder(string path)
        {
        }
    }
}
