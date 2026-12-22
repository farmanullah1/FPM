// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core;
using PCManager.Core.Diagnostics;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Card V10-R1-01: tests that prove the C# oracle behaviour shared with the <c>fpm-core</c>
/// golden vectors (identity, redaction and domain validation).
/// </summary>
public sealed class CoreGoldenTests
{
    [Fact]
    public void AuthorInfo_has_expected_identity_and_owner_email()
    {
        Assert.Equal("Farmanullah A.", AuthorInfo.Name);
        Assert.Equal("Software Engineer · .NET, React.js & Docker", AuthorInfo.Title);
        Assert.Equal("https://farmanullah1.github.io/My-Portfolio", AuthorInfo.Portfolio);
        Assert.Equal("https://linkedin.com/in/farmanullah-ansari", AuthorInfo.LinkedIn);
        Assert.Equal("https://github.com/farmanullah1", AuthorInfo.GitHub);
        Assert.Equal("https://github.com/farmanullah1/FPM", AuthorInfo.Repository);
        Assert.Equal("farmanullahansari999@gmail.com", AuthorInfo.Email);
        Assert.True(AuthorInfo.IsEmailVisible(AuthorInfo.Email));
        Assert.False(AuthorInfo.IsEmailVisible(null));
        Assert.False(AuthorInfo.IsEmailVisible(""));
        Assert.False(AuthorInfo.IsEmailVisible("   "));
        Assert.True(AuthorInfo.IsEmailVisible("owner@example.com"));
    }

    [Fact]
    public void AppInfo_has_expected_identity_and_protected_processes()
    {
        Assert.Equal("FPM", AppInfo.ProductName);
        Assert.Equal("Windows PC Manager", AppInfo.ProductSubtitle);
        Assert.Equal("FPM.Desktop.8A4F2C1E", AppInfo.AppUserModelId);
        Assert.Equal(@"Global\FPM_SingleInstance_8A4F2C1E", AppInfo.SingleInstanceMutexName);
        Assert.Equal("FPM", AppInfo.DataFolderName);
        Assert.Equal("FPM", AppInfo.RunValueName);
        Assert.Equal(@"Software\Microsoft\Windows\CurrentVersion\Run", AppInfo.RunKeyPath);
        Assert.Equal(@"Software\FPM", AppInfo.RegistryRootKey);
        Assert.Equal("FarmanullahPCManager", AppInfo.LegacyDataFolderName);
        Assert.Equal(@"Global\FarmanullahPCManager_SingleInstance_8A4F2C1E", AppInfo.LegacySingleInstanceMutexName);

        Assert.True(AppInfo.IsProtectedProcessName("FPM"));
        Assert.True(AppInfo.IsProtectedProcessName("FPM.Custom"));
        Assert.True(AppInfo.IsProtectedProcessName("mspcmanager"));
        Assert.True(AppInfo.IsProtectedProcessName("MSPCManagerExtra"));
        Assert.True(AppInfo.IsProtectedProcessName("explorer"));
        Assert.False(AppInfo.IsProtectedProcessName("notepad"));
        Assert.False(AppInfo.IsProtectedProcessName(""));
        Assert.False(AppInfo.IsProtectedProcessName(null));
    }

    [Fact]
    public void CrashReportFormatter_redacts_user_folders_in_text()
    {
        Assert.Equal(
            @"Failed reading %USERPROFILE%\Documents\secret.txt",
            CrashReportFormatter.RedactText(@"Failed reading C:\Users\alice\Documents\secret.txt"));
        Assert.Equal(
            "$HOME/.config/fpm.log",
            CrashReportFormatter.RedactText("/home/alice/.config/fpm.log"));
        Assert.Equal(
            "$HOME/Library/Logs/fpm.log",
            CrashReportFormatter.RedactText("/Users/alice/Library/Logs/fpm.log"));
        Assert.Equal(
            @"%USERPROFILE%\AppData\Local\FPM\settings.json",
            CrashReportFormatter.RedactText(@"c:\users\Alice\AppData\Local\FPM\settings.json"));
        Assert.Equal(
            "line1 %USERPROFILE%\\a.txt\nline2 $HOME/b.txt",
            CrashReportFormatter.RedactText("line1 C:\\Users\\alice\\a.txt\nline2 /home/alice/b.txt"));
        Assert.Equal(string.Empty, CrashReportFormatter.RedactText(string.Empty));
        Assert.Equal(string.Empty, CrashReportFormatter.RedactText(null));
    }

    [Fact]
    public void HostsDomainValidator_accepts_valid_and_refuses_invalid_domains()
    {
        Assert.True(HostsDomainValidator.IsValid("ads.example.com"));
        Assert.True(HostsDomainValidator.IsValid("UPPER.EXAMPLE.COM"));
        Assert.True(HostsDomainValidator.IsValid("a-b.example.co"));
        Assert.False(HostsDomainValidator.IsValid(null));
        Assert.False(HostsDomainValidator.IsValid("localhost"));
        Assert.False(HostsDomainValidator.IsValid("*.example.com"));
        Assert.False(HostsDomainValidator.IsValid("https://example.com"));
        Assert.False(HostsDomainValidator.IsValid("-bad.example.com"));
        Assert.False(HostsDomainValidator.IsValid("bad-.example.com"));
        Assert.False(HostsDomainValidator.IsValid("a..com"));
        Assert.False(HostsDomainValidator.IsValid(new string('a', 64) + ".com"));
        Assert.Equal(100, HostsDomainValidator.MaxDomainsPerRequest);
    }
}
