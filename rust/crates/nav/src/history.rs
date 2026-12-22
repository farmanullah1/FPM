// SPDX-License-Identifier: GPL-3.0-or-later
//! Back/forward history, ported from C# `PCManager.Core.Models.NavigationHistory<T>`.

/// Two-stack navigation history: `push` clears the forward branch, `back` and `forward` move
/// one step and move the current page onto the opposite stack. Matches C# `NavigationHistory<T>`.
#[derive(Debug, Clone, Default)]
pub struct NavigationHistory<T> {
    back: Vec<T>,
    forward: Vec<T>,
}

impl<T> NavigationHistory<T> {
    /// Empty history.
    #[must_use]
    pub fn new() -> Self {
        Self {
            back: Vec::new(),
            forward: Vec::new(),
        }
    }

    /// True when [`Self::try_back`] can move.
    #[must_use]
    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    /// True when [`Self::try_forward`] can move.
    #[must_use]
    pub fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    /// Records the page being left and drops the forward branch.
    pub fn push(&mut self, item: T) {
        self.back.push(item);
        self.forward.clear();
    }

    /// Pops the previous page and remembers `current` for forward navigation.
    pub fn try_back(&mut self, current: T) -> Option<T> {
        let previous = self.back.pop()?;
        self.forward.push(current);
        Some(previous)
    }

    /// Pops the next page and pushes `current` onto the back stack.
    pub fn try_forward(&mut self, current: T) -> Option<T> {
        let next = self.forward.pop()?;
        self.back.push(current);
        Some(next)
    }

    /// Clears both stacks.
    pub fn clear(&mut self) {
        self.back.clear();
        self.forward.clear();
    }
}
