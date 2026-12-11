// SPDX-License-Identifier: GPL-3.0-or-later
using System.Diagnostics.Eventing.Reader;
using System.Xml.Linq;
using PCManager.Core.Models;
using PCManager.Services.Abstractions;

namespace PCManager.Services.Diagnostics;

/// <summary>
/// Reads event 100 from <c>Microsoft-Windows-Diagnostics-Performance/Operational</c>, which Windows
/// writes once per boot with the measured boot duration. Read-only; a missing or restricted log is
/// reported as an unavailable result, never as a guessed duration.
/// </summary>
public sealed class WindowsBootTimeReader : IBootTimeReader
{
    private const string LogName = "Microsoft-Windows-Diagnostics-Performance/Operational";
    private const string BootEventQuery = "*[System[(EventID=100)]]";
    private static readonly XNamespace EventNamespace = "http://schemas.microsoft.com/win/2004/08/events/event";

    public BootTimeReadResult ReadRecent(int maximum)
    {
        try
        {
            var samples = new List<BootPerformanceSample>();
            var query = new EventLogQuery(LogName, PathType.LogName, BootEventQuery);
            using var reader = new EventLogReader(query);

            while (samples.Count < Math.Max(1, maximum))
            {
                using EventRecord? record = reader.ReadEvent();
                if (record is null)
                {
                    break;
                }

                if (record.TimeCreated is not { } created)
                {
                    continue;
                }

                int milliseconds = ReadBootMilliseconds(record.ToXml());
                if (milliseconds > 0)
                {
                    samples.Add(new BootPerformanceSample(created, milliseconds));
                }
            }

            return new BootTimeReadResult(samples, null);
        }
        catch (Exception ex)
        {
            return new BootTimeReadResult(
                Array.Empty<BootPerformanceSample>(),
                $"Windows did not expose boot diagnostics events: {ex.Message}");
        }
    }

    private static int ReadBootMilliseconds(string xml)
    {
        if (string.IsNullOrWhiteSpace(xml))
        {
            return 0;
        }

        try
        {
            XDocument document = XDocument.Parse(xml);
            string? value = document
                .Descendants(EventNamespace + "Data")
                .FirstOrDefault(data => (string?)data.Attribute("Name") == "BootTime")
                ?.Value;

            return int.TryParse(value, out int milliseconds) ? milliseconds : 0;
        }
        catch (Exception)
        {
            // Malformed event XML cannot be turned into a duration; skip this sample.
            return 0;
        }
    }
}
