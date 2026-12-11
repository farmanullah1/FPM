// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Elevation;

/// <summary>Closed argument validation for elevated troubleshoot commands.</summary>
public static class TroubleshootCommandValidator
{
    private static readonly HashSet<string> Services =
        new(StringComparer.OrdinalIgnoreCase)
        {
            "audiosrv",
            "bthserv",
            "spooler",
            "wuauserv",
            "bits",
        };

    public static bool TryValidate(
        HelperCommand command,
        TroubleshootRequest request,
        out string normalizedAction,
        out string normalizedService,
        out string normalizedVolume)
    {
        normalizedAction = string.Empty;
        normalizedService = string.Empty;
        normalizedVolume = string.Empty;

        if (request is null)
        {
            return false;
        }

        switch (command)
        {
            case HelperCommand.RunSfc:
                if (string.Equals(request.Action, "VerifyOnly", StringComparison.OrdinalIgnoreCase))
                {
                    normalizedAction = "VerifyOnly";
                    return true;
                }

                if (string.Equals(request.Action, "ScanNow", StringComparison.OrdinalIgnoreCase))
                {
                    normalizedAction = "ScanNow";
                    return true;
                }

                return false;

            case HelperCommand.RunDism:
                if (string.Equals(request.Action, "ScanHealth", StringComparison.OrdinalIgnoreCase))
                {
                    normalizedAction = "ScanHealth";
                    return true;
                }

                if (string.Equals(request.Action, "RestoreHealth", StringComparison.OrdinalIgnoreCase))
                {
                    normalizedAction = "RestoreHealth";
                    return true;
                }

                return false;

            case HelperCommand.RestartService:
                if (Services.Contains(request.ServiceName))
                {
                    normalizedService = request.ServiceName.ToLowerInvariant();
                    return true;
                }

                return false;

            case HelperCommand.ChkdskScan:
                normalizedVolume = NormalizeVolume(request.Volume);
                return normalizedVolume.Length > 0;

            default:
                return false;
        }
    }

    public static bool TryValidateVolume(string volume, out string normalized)
    {
        normalized = NormalizeVolume(volume);
        return normalized.Length > 0;
    }

    private static string NormalizeVolume(string volume)
    {
        string value = volume?.Trim() ?? string.Empty;
        if (value.Length == 2 && char.IsLetter(value[0]) && value[1] == ':')
        {
            return char.ToUpperInvariant(value[0]) + ":";
        }

        if (value.Length == 3 &&
            char.IsLetter(value[0]) &&
            value[1] == ':' &&
            value[2] == '\\')
        {
            return char.ToUpperInvariant(value[0]) + ":\\";
        }

        return string.Empty;
    }
}
