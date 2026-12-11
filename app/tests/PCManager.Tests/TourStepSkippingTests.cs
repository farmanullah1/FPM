// SPDX-License-Identifier: GPL-3.0-or-later
using PCManager.Core.Tour;
using PCManager.ViewModels;
using Xunit;

namespace PCManager.Tests;

public sealed class TourStepSkippingTests
{
    [Fact]
    public void Catalog_has_the_nine_planned_steps_with_unique_anchors()
    {
        Assert.Equal(9, TourCatalog.Steps.Count);
        Assert.Equal(9, TourCatalog.Steps.Select(step => step.Id).Distinct().Count());
        Assert.Equal(9, TourCatalog.Steps.Select(step => step.AnchorKey).Distinct().Count());
        Assert.All(TourCatalog.Steps, step =>
        {
            Assert.False(string.IsNullOrWhiteSpace(step.Title));
            Assert.False(string.IsNullOrWhiteSpace(step.Body));
            Assert.False(string.IsNullOrWhiteSpace(step.PageKey));
            Assert.False(string.IsNullOrWhiteSpace(step.AnchorKey));
        });

        Assert.Equal("boost", TourCatalog.Steps[0].AnchorKey);
        Assert.Equal("health", TourCatalog.Steps[1].AnchorKey);
        Assert.Equal("deep-cleanup", TourCatalog.Steps[2].AnchorKey);
        Assert.Equal("search", TourCatalog.Steps[^1].AnchorKey);
    }

    [Fact]
    public void Move_skips_unavailable_anchors_in_both_directions()
    {
        var unavailable = new HashSet<string>(StringComparer.Ordinal) { "health", "deep-cleanup" };

        Assert.Equal(3, TourPlan.Move(TourCatalog.Steps, 0, 1, unavailable));
        Assert.Equal(0, TourPlan.Move(TourCatalog.Steps, 3, -1, unavailable));
        Assert.Equal(-1, TourPlan.Move(TourCatalog.Steps, TourCatalog.Steps.Count - 1, 1, unavailable));
        Assert.Equal(-1, TourPlan.Move(TourCatalog.Steps, 0, -1, unavailable));
    }

    [Fact]
    public void Move_returns_the_next_step_when_nothing_is_unavailable()
    {
        var unavailable = new HashSet<string>(StringComparer.Ordinal);

        Assert.Equal(1, TourPlan.Move(TourCatalog.Steps, 0, 1, unavailable));
        Assert.Equal(0, TourPlan.Move(TourCatalog.Steps, 1, -1, unavailable));
    }

    [Fact]
    public void View_model_starts_navigates_and_finishes()
    {
        var tour = new TourViewModel();
        int changes = 0;
        int closed = 0;
        tour.StepChanged += (_, _) => changes++;
        tour.Closed += (_, _) => closed++;

        tour.Start();

        Assert.True(tour.IsOpen);
        Assert.Equal(0, tour.CurrentIndex);
        Assert.Equal("Step 1 of 9", tour.ProgressText);
        Assert.True(tour.IsFirst);
        Assert.Equal("Next", tour.NextLabel);
        Assert.Equal(1, changes);

        tour.GoNext();
        Assert.Equal(1, tour.CurrentIndex);
        Assert.True(tour.IsNotFirst);
        Assert.Equal("Step 2 of 9", tour.ProgressText);

        tour.GoBack();
        Assert.Equal(0, tour.CurrentIndex);

        tour.Close();
        Assert.False(tour.IsOpen);
        Assert.Equal(1, closed);

        tour.Start();
        Assert.True(tour.IsOpen);
        Assert.Equal(0, tour.CurrentIndex);
    }

    [Fact]
    public void Last_step_says_finish_and_closes()
    {
        var tour = new TourViewModel();
        tour.Start();
        tour.GoTo(TourCatalog.Steps.Count - 1);

        Assert.True(tour.IsLast);
        Assert.Equal("Finish", tour.NextLabel);

        tour.GoNext();
        Assert.False(tour.IsOpen);
    }
}
