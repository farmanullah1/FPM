// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Services.Abstractions;
using PCManager.Services.Infrastructure;

namespace PCManager.Services.Activity;

/// <summary>
/// In-memory activity log with a bounded ring buffer. Persists nothing to disk by design;
/// the owner can enable URL logging via <see cref="IncludeUrls"/> (V9-85).
/// </summary>
public sealed class ActivityLog : IActivityLog
{
    private const int Capacity = 500;
    private readonly object _gate = new();
    private readonly ActivityEntry?[] _entries = new ActivityEntry[Capacity];
    private int _head;
    private int _count;

    public bool IncludeUrls { get; set; }

    public void Write(ActivityEntry entry)
    {
        if (!IncludeUrls)
        {
            entry = entry with { Url = null };
        }

        lock (_gate)
        {
            _entries[_head] = entry;
            _head = (_head + 1) % Capacity;
            if (_count < Capacity)
            {
                _count++;
            }
        }
    }

    public IReadOnlyList<ActivityEntry> Read(int count = 100)
    {
        lock (_gate)
        {
            int take = Math.Min(count, _count);
            var result = new List<ActivityEntry>(take);

            for (int i = 0; i < take; i++)
            {
                int index = (_head - 1 - i + Capacity) % Capacity;
                ActivityEntry? entry = _entries[index];
                if (entry is not null)
                {
                    result.Add(entry);
                }
            }

            return result;
        }
    }
}