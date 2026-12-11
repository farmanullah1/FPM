// SPDX-License-Identifier: GPL-3.0-or-later
using System.IO;
using System.Windows;
using System.Windows.Media;
using System.Windows.Threading;
using PCManager.Controls.Tour;
using PCManager.Core;
using PCManager.Core.Help;
using PCManager.Core.Tour;
using PCManager.ViewModels;

namespace PCManager.Views;

public partial class MainWindow
{
    private void OnTourRequested(object? sender, EventArgs e) => StartTour();

    /// <summary>V8-19: begins the nine coach marks from the page the user is on now.</summary>
    public void StartTour()
    {
        if (_tour.IsOpen)
        {
            return;
        }

        _help.Close();
        _viewModel.IsCommandPaletteOpen = false;
        _tourStartPageKey = _viewModel.SelectedPage?.Key ?? PageKeys.Home;
        _unavailableTourAnchors.Clear();
        _tourDirection = 1;
        _tour.Start();
    }

    private void MoveTour(int direction)
    {
        _tourDirection = direction;

        if (direction > 0)
        {
            _tour.GoNext();
        }
        else
        {
            _tour.GoBack();
        }
    }

    private void ShowCurrentTourStep()
    {
        if (!_tour.IsOpen || _tour.Current is not { } step)
        {
            return;
        }

        NavigationItem? page = _viewModel.Pages
            .Concat(_viewModel.SettingsItems)
            .FirstOrDefault(item => string.Equals(item.Key, step.PageKey, StringComparison.Ordinal));

        if (page is not null && !ReferenceEquals(_viewModel.SelectedPage, page))
        {
            _viewModel.SelectedPage = page;
        }

        Dispatcher.BeginInvoke(new Action(() => ResolveTourStep(step)), DispatcherPriority.Loaded);
    }

    private void ResolveTourStep(TourStep step)
    {
        if (!_tour.IsOpen || _tour.Current?.Id != step.Id)
        {
            return;
        }

        FrameworkElement? anchor = FindTourAnchor(step.AnchorKey);

        if (anchor is null)
        {
            _unavailableTourAnchors.Add(step.AnchorKey);
            int next = TourPlan.Move(
                _tour.Steps,
                _tour.CurrentIndex,
                _tourDirection,
                _unavailableTourAnchors);

            if (next < 0)
            {
                _tour.Close();
            }
            else
            {
                _tour.GoTo(next);
            }

            return;
        }

        anchor.BringIntoView();
        Dispatcher.BeginInvoke(
            new Action(() =>
            {
                if (!_tour.IsOpen || _tour.Current?.Id != step.Id || !anchor.IsVisible)
                {
                    return;
                }

                try
                {
                    // TourHost fills the window content, so window coordinates are overlay
                    // coordinates. Transform to the window: TourHost is a sibling, not an ancestor.
                    Rect bounds = anchor
                        .TransformToAncestor(this)
                        .TransformBounds(new Rect(anchor.RenderSize));
                    _logger.Info(
                        $"Tour {step.Id}: anchor {anchor.GetType().Name} " +
                        $"{anchor.ActualWidth:0}x{anchor.ActualHeight:0}, host " +
                        $"{TourHost.ActualWidth:0}x{TourHost.ActualHeight:0}, " +
                        $"bounds {bounds.Left:0},{bounds.Top:0},{bounds.Width:0},{bounds.Height:0}.");
                    TourHost.ShowStep(bounds);
                }
                catch (InvalidOperationException)
                {
                    // The page changed under the step; the next StepChanged event will retry it.
                    _logger.Info($"Tour anchor {step.AnchorKey} left the visual tree before it could be shown.");
                }
            }),
            DispatcherPriority.Loaded);
    }

    private void FinishTour()
    {
        TourHost.HideStep();
        NavigationItem? start = _viewModel.Pages
            .Concat(_viewModel.SettingsItems)
            .FirstOrDefault(item => string.Equals(item.Key, _tourStartPageKey, StringComparison.Ordinal));

        if (start is not null)
        {
            _viewModel.SelectedPage = start;
        }
    }

    private FrameworkElement? FindTourAnchor(string key)
    {
        var queue = new Queue<DependencyObject>();
        queue.Enqueue(this);

        while (queue.Count > 0)
        {
            DependencyObject current = queue.Dequeue();

            if (current is FrameworkElement element
                && element.IsVisible
                && element.ActualWidth > 0
                && string.Equals(TourAnchor.GetKey(element), key, StringComparison.Ordinal))
            {
                return element;
            }

            int count = VisualTreeHelper.GetChildrenCount(current);

            for (int index = 0; index < count; index++)
            {
                queue.Enqueue(VisualTreeHelper.GetChild(current, index));
            }
        }

        return null;
    }

    /// <summary>Shows the release-note sheet once per build; the first run only marks it seen.</summary>
    public void ShowWhatsNewIfNeeded(bool allowSheet)
    {
        if (string.Equals(_settings.Current.LastWhatsNewVersion, AppInfo.Version, StringComparison.Ordinal))
        {
            return;
        }

        IReadOnlyList<WhatsNewEntry> notes = WhatsNewReader.ReadFile(
            Path.Combine(AppContext.BaseDirectory, "CHANGELOG.md"));
        _settings.Current.LastWhatsNewVersion = AppInfo.Version;
        _settings.Save();

        if (allowSheet && notes.Count > 0)
        {
            _help.OpenWhatsNew(notes);
        }
    }

    private void Help_Click(object sender, RoutedEventArgs e) => OpenPageHelp();

    private void OpenPageHelp()
    {
        if (_tour.IsOpen)
        {
            return;
        }

        _viewModel.IsCommandPaletteOpen = false;
        _help.OpenPage(_viewModel.SelectedPage?.Key);
    }

    private void OpenKeyboardShortcuts()
    {
        if (_tour.IsOpen)
        {
            return;
        }

        _viewModel.IsCommandPaletteOpen = false;
        _help.OpenShortcuts();
    }

}
