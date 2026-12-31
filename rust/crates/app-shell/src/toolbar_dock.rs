// SPDX-License-Identifier: GPL-3.0-or-later
//! Pure floating toolbar docking and ring geometry ported from C#
//! (`ToolbarDock.cs`, `ToolbarRingGeometry.cs`, `WindowBounds.cs`) for card V10-R6-02.
#![allow(dead_code)]

use std::f64::consts::PI;

/// Snap distance in DIPs when releasing the toolbar near a work-area edge.
pub const SNAP_THRESHOLD: f64 = 24.0;
/// Thickness of the docked slim strip in DIPs.
pub const STRIP_THICKNESS: f64 = 32.0;
/// Length of the docked slim strip in DIPs.
pub const STRIP_LENGTH: f64 = 168.0;
/// Memory ring viewport size in DIPs.
pub const RING_SIZE: f64 = 44.0;
/// Memory ring radius in DIPs.
pub const RING_RADIUS: f64 = 18.0;
/// Memory ring center coordinate in DIPs.
pub const RING_CENTRE: f64 = RING_SIZE / 2.0;

/// Screen edge the floating toolbar is docked to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockEdge {
    /// Floating (not docked).
    None,
    /// Left screen edge.
    Left,
    /// Top screen edge.
    Top,
    /// Right screen edge.
    Right,
    /// Bottom screen edge.
    Bottom,
}

impl DockEdge {
    /// C# enum name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Left => "Left",
            Self::Top => "Top",
            Self::Right => "Right",
            Self::Bottom => "Bottom",
        }
    }

    /// True for left and right edges.
    #[must_use]
    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

/// Device-independent rectangle matching `PCManager.Core.Models.WindowBounds`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    /// Left coordinate.
    pub left: f64,
    /// Top coordinate.
    pub top: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

/// Work area rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkArea {
    /// Left edge of work area.
    pub left: f64,
    /// Top edge of work area.
    pub top: f64,
    /// Width of work area.
    pub width: f64,
    /// Height of work area.
    pub height: f64,
}

/// One point on the memory ring in local pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingPoint {
    /// X coordinate.
    pub x: f64,
    /// Y coordinate.
    pub y: f64,
}

/// Clamps `desired` inside `work`, respecting minimum dimensions.
#[must_use]
pub fn clamp_bounds(desired: Bounds, work: WorkArea, min_width: f64, min_height: f64) -> Bounds {
    let raw_w = if desired.width > 0.0 {
        desired.width
    } else {
        min_width
    };
    let raw_h = if desired.height > 0.0 {
        desired.height
    } else {
        min_height
    };
    let width = raw_w.clamp(min_width, min_width.max(work.width));
    let height = raw_h.clamp(min_height, min_height.max(work.height));
    let max_left = work.left.max(work.left + work.width - width);
    let max_top = work.top.max(work.top + work.height - height);
    Bounds {
        left: desired.left.clamp(work.left, max_left),
        top: desired.top.clamp(work.top, max_top),
        width,
        height,
    }
}

/// Returns the edge within [`SNAP_THRESHOLD`] of the released toolbar window, or [`DockEdge::None`].
#[must_use]
pub fn resolve_edge(window: Bounds, work: WorkArea) -> DockEdge {
    if window.width <= 0.0 || window.height <= 0.0 || work.width <= 0.0 || work.height <= 0.0 {
        return DockEdge::None;
    }
    if window.left <= work.left + SNAP_THRESHOLD {
        return DockEdge::Left;
    }
    if window.top <= work.top + SNAP_THRESHOLD {
        return DockEdge::Top;
    }
    if window.left + window.width >= work.left + work.width - SNAP_THRESHOLD {
        return DockEdge::Right;
    }
    if window.top + window.height >= work.top + work.height - SNAP_THRESHOLD {
        return DockEdge::Bottom;
    }
    DockEdge::None
}

/// Computes the slim docked strip rectangle for `edge`.
#[must_use]
pub fn strip_bounds(edge: DockEdge, work: WorkArea) -> Bounds {
    let mut left = work.left;
    let mut top = work.top;
    let mut width = STRIP_THICKNESS;
    let mut height = STRIP_LENGTH;

    match edge {
        DockEdge::Left => {
            top = work.top + ((work.height - STRIP_LENGTH) / 2.0);
        }
        DockEdge::Right => {
            left = work.left + work.width - STRIP_THICKNESS;
            top = work.top + ((work.height - STRIP_LENGTH) / 2.0);
        }
        DockEdge::Top => {
            width = STRIP_LENGTH;
            height = STRIP_THICKNESS;
            left = work.left + ((work.width - STRIP_LENGTH) / 2.0);
        }
        DockEdge::Bottom => {
            width = STRIP_LENGTH;
            height = STRIP_THICKNESS;
            left = work.left + ((work.width - STRIP_LENGTH) / 2.0);
            top = work.top + work.height - STRIP_THICKNESS;
        }
        DockEdge::None => {}
    }

    Bounds {
        left,
        top,
        width,
        height,
    }
}

/// Computes the expanded drawer bounds next to the docked strip, clamped to `work`.
#[must_use]
pub fn expanded_bounds(edge: DockEdge, width: f64, height: f64, work: WorkArea) -> Bounds {
    let mut left = work.left + ((work.width - width) / 2.0);
    let mut top = work.top + ((work.height - height) / 2.0);

    match edge {
        DockEdge::Left => left = work.left + STRIP_THICKNESS,
        DockEdge::Right => left = work.left + work.width - STRIP_THICKNESS - width,
        DockEdge::Top => top = work.top + STRIP_THICKNESS,
        DockEdge::Bottom => top = work.top + work.height - STRIP_THICKNESS - height,
        DockEdge::None => {}
    }

    clamp_bounds(
        Bounds {
            left,
            top,
            width,
            height,
        },
        work,
        width.min(work.width),
        height.min(work.height),
    )
}

/// Clockwise arc endpoint for `percent` (clamped to `0..=100`).
#[must_use]
pub fn ring_point_at(percent: f64) -> RingPoint {
    let clamped = percent.clamp(0.0, 100.0);
    let radians = ((clamped / 100.0 * 360.0) - 90.0) * PI / 180.0;
    RingPoint {
        x: RING_CENTRE + (RING_RADIUS * radians.cos()),
        y: RING_CENTRE + (RING_RADIUS * radians.sin()),
    }
}

/// True when the memory ring arc spans more than 180 degrees.
#[must_use]
pub fn is_large_arc(percent: f64) -> bool {
    percent.clamp(0.0, 100.0) > 50.0
}
