// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core;
using Xunit;

namespace PCManager.Tests;

/// <summary>V10-06: the About email row is hidden when the address is null or blank and shown otherwise.</summary>
public sealed class AboutEmailTests
{
    [Fact]
    public void About_email_is_set_and_visible_when_supplied()
    {
        Assert.Equal("farmanullahansari999@gmail.com", AuthorInfo.Email);
        Assert.True(AuthorInfo.IsEmailVisible(AuthorInfo.Email));
    }

    [Theory]
    [InlineData(null)]
    [InlineData("")]
    [InlineData("   ")]
    public void About_email_row_is_hidden_when_blank(string? email)
    {
        Assert.False(AuthorInfo.IsEmailVisible(email));
    }

    [Fact]
    public void About_email_row_is_visible_for_a_real_address()
    {
        Assert.True(AuthorInfo.IsEmailVisible("farmanullahansari999@gmail.com"));
    }
}
