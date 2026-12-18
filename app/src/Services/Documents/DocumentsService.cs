// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Documents;

/// <summary>
/// Shell-backed implementation. Uses <c>Process.Start</c> with <c>UseShellExecute = true</c> so the
/// registered handler (Protected View for PDF/Office, default app for others) is invoked. Folder open
/// uses <c>explorer /select,</c> which highlights the file.
/// </summary>
public sealed class DocumentsService : IDocumentsService
{
    public bool OpenFile(string path)
    {
        if (string.IsNullOrWhiteSpace(path) || !File.Exists(path))
        {
            return false;
        }

        try
        {
            var psi = new ProcessStartInfo(path)
            {
                UseShellExecute = true,
                Verb = "open"
            };
            Process.Start(psi);
            return true;
        }
        catch
        {
            return false;
        }
    }

    public bool OpenContainingFolder(string path)
    {
        if (string.IsNullOrWhiteSpace(path) || !File.Exists(path))
        {
            return false;
        }

        try
        {
            var psi = new ProcessStartInfo("explorer.exe")
            {
                Arguments = $"/select,\"{path}\"",
                UseShellExecute = true
            };
            Process.Start(psi);
            return true;
        }
        catch
        {
            return false;
        }
    }
}