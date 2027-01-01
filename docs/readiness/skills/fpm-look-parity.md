---
name: fpm-look-parity
description: Use for any FPM Rust UI work, to match the .NET app's look and controls.
---
1. Open the View XAML, its ViewModel and the matching `docs/images` screenshot before writing.
2. List the controls (`docs/NET_CONTROL_INVENTORY.md`); build all of them.
3. Colours, spacing and radius come from tokens. No literal colours in CSS or JS.
4. Use kit components; add to the kit instead of styling one page.
5. Text goes through i18n; set it with `textContent`.
6. Every list has loading, empty, error and unavailable states.
7. Render at 1100x720 in light and dark and look at the picture before calling it done.
8. A control that does nothing is not done: wire it or leave the batch unticked.
