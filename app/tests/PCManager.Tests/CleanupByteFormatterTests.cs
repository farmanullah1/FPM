// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Formatting;
using Xunit;

namespace PCManager.Tests;

public sealed class CleanupByteFormatterTests
{
    [Fact]
    public void Format_uses_binary_units_and_delta_signs()
    {
        Assert.Equal("0 B", ByteFormatter.Format(0));
        Assert.Equal("1023 B", ByteFormatter.Format(1023));
        Assert.Equal("1 KB", ByteFormatter.Format(1024));
        Assert.Equal("1.5 KB", ByteFormatter.Format(1536));
        Assert.Equal("-2 KB", ByteFormatter.Format(-2048));
        Assert.Equal("+0 B", ByteFormatter.FormatDelta(0));
        Assert.Equal("-1 KB", ByteFormatter.FormatDelta(-1024));
    }
}
