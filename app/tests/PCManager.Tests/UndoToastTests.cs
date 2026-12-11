// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class UndoToastTests
{
    [Fact]
    public void Lifetime_is_six_seconds()
    {
        Assert.Equal(TimeSpan.FromSeconds(6), UndoToastViewModel.Lifetime);
    }

    [Fact]
    public void Undo_runs_the_callback_and_closes()
    {
        var toast = new UndoToastViewModel();
        bool undone = false;

        toast.Show("Item disabled.", () => undone = true);
        toast.UndoCommand.Execute(null);

        Assert.True(undone);
        Assert.False(toast.IsOpen);
    }

    [Fact]
    public void Close_drops_the_pending_callback()
    {
        var toast = new UndoToastViewModel();
        bool undone = false;

        toast.Show("Item disabled.", () => undone = true);
        toast.CloseCommand.Execute(null);

        Assert.False(toast.IsOpen);
        Assert.False(undone);
    }
}
