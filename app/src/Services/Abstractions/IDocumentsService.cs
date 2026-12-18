// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Abstractions;

namespace PCManager.Services.Documents;

/// <summary>
/// Opens finished download files. Documents (PDF, Office, etc.) open in Protected View when the
/// shell supports it; other files open with their default handler. This is a thin wrapper around
/// the shell so the rest of FPM does not depend on Shell32 directly (V9-85).
/// </summary>
public interface IDocumentsService
{
    /// <summary>Opens the file at <paramref name="path"/>. Returns true on success.</summary>
    bool OpenFile(string path);

    /// <summary>Opens the folder containing <paramref name="path"/> in Explorer and selects the file.</summary>
    bool OpenContainingFolder(string path);
}