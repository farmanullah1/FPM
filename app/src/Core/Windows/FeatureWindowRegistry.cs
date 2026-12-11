// SPDX-License-Identifier: GPL-3.0-or-later
namespace PCManager.Core.Windows;

/// <summary>
/// §7.6: one window per feature key. A second open returns the live window instead of creating a
/// duplicate, and the caller can therefore rely on the instance (and its view model) staying the same.
/// </summary>
public sealed class FeatureWindowRegistry<TWindow>
    where TWindow : class
{
    private readonly Dictionary<string, TWindow> _windows = new(StringComparer.Ordinal);

    public int Count => _windows.Count;

    public IReadOnlyCollection<string> OpenKeys => _windows.Keys.OrderBy(key => key, StringComparer.Ordinal).ToArray();

    public bool IsOpen(string key) => _windows.ContainsKey(key);

    public bool TryGet(string key, out TWindow? window)
    {
        bool found = _windows.TryGetValue(key, out TWindow? existing);
        window = existing;
        return found;
    }

    /// <summary>
    /// Returns the open window for <paramref name="key"/>; calls <paramref name="create"/> only when
    /// none is open, so a duplicate open never constructs a second window or view model.
    /// </summary>
    public TWindow Open(string key, Func<TWindow> create)
    {
        if (_windows.TryGetValue(key, out TWindow? existing))
        {
            return existing;
        }

        TWindow created = create();
        _windows[key] = created;
        return created;
    }

    /// <summary>Called when a window closes so the next open builds a fresh one.</summary>
    public bool Forget(string key) => _windows.Remove(key);

    public void Clear() => _windows.Clear();
}
