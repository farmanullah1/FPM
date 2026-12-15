// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Models;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class StoragePageTests
{
    [Fact]
    public void ResolveSelectedDrive_prefers_the_system_root()
    {
        DriveSpace[] drives =
        {
            new() { Name = "D:\\" },
            new() { Name = "C:\\" },
        };

        DriveSpace? selected = StorageViewModel.ResolveSelectedDrive(drives, "C:\\");

        Assert.Equal("C:\\", selected?.Name);
    }

    [Fact]
    public void ResolveSelectedDrive_falls_back_to_the_first_measured_drive()
    {
        DriveSpace[] drives =
        {
            new() { Name = "D:\\" },
            new() { Name = "E:\\" },
        };

        DriveSpace? selected = StorageViewModel.ResolveSelectedDrive(drives, "C:\\");

        Assert.Equal("D:\\", selected?.Name);
    }

    [Fact]
    public void ResolveSelectedDrive_rejects_blank_names()
    {
        DriveSpace[] drives =
        {
            new() { Name = " " },
            new() { Name = string.Empty },
        };

        Assert.Null(StorageViewModel.ResolveSelectedDrive(drives, "C:\\"));
    }
}
