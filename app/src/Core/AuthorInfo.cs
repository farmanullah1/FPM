// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core;

/// <summary>Single source of truth for the About page and README author section.</summary>
public static class AuthorInfo
{
    public const string Name = "Farmanullah A.";
    public const string Title = "Software Engineer · .NET, React.js & Docker";
    public const string Portfolio = "https://farmanullah1.github.io/My-Portfolio";
    public const string LinkedIn = "https://linkedin.com/in/farmanullah-ansari";
    public const string GitHub = "https://github.com/farmanullah1";
    public const string Repository = "https://github.com/farmanullah1/FPM";

    /// <summary>
    /// The owner agreed to show an email address (Q-B) but has not supplied it. Leave null until the owner gives it;
    /// the About page hides the row when this is null. Never guess an address.
    /// </summary>
    public static readonly string? Email = null;
}
