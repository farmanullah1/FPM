// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core;
using Xunit;

namespace PCManager.Tests;

/// <summary>
/// Negative coverage for the one client-supplied string the elevated helper accepts: the blocked
/// host name (card V9-73). Everything else it performs comes from fixed code.
/// </summary>
public sealed class HelperThreatModelTests
{
    [Theory]
    [InlineData("example.com")]
    [InlineData("ads.example.co.uk")]
    [InlineData("a-b.example.com")]
    [InlineData("Example.COM")]
    [InlineData("telemetry.example-corp.net")]
    public void Ordinary_domains_are_accepted(string domain)
    {
        Assert.True(HostsDomainValidator.IsValid(domain), domain);
    }

    [Theory]
    [InlineData("..")]
    [InlineData(".")]
    [InlineData("../etc/hosts")]
    [InlineData("example.com/../x")]
    [InlineData("example.com/path")]
    [InlineData("example..com")]
    [InlineData(".example.com")]
    [InlineData("example.com.")]
    [InlineData("-bad.com")]
    [InlineData("bad-.com")]
    [InlineData("*.example.com")]
    [InlineData("exa mple.com")]
    [InlineData("exa\tmple.com")]
    [InlineData("example")]
    [InlineData("example.c")]
    [InlineData("exam\\ple.com")]
    [InlineData("example.com:8080")]
    [InlineData("http://example.com")]
    [InlineData("127.0.0.1")]
    public void Paths_wildcards_and_malformed_names_are_refused(string domain)
    {
        Assert.False(HostsDomainValidator.IsValid(domain), domain);
    }

    [Fact]
    public void A_null_or_oversized_entry_is_refused()
    {
        Assert.False(HostsDomainValidator.IsValid(null));
        Assert.False(HostsDomainValidator.IsValid(new string('a', 250) + ".com"));
        Assert.False(HostsDomainValidator.IsValid(new string('a', 64) + ".com"));
    }

    [Fact]
    public void The_helper_caps_a_single_request_at_his_published_limit()
    {
        Assert.Equal(100, HostsDomainValidator.MaxDomainsPerRequest);
    }
}
