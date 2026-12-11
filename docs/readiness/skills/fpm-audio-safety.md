# Skill: Audio Guard safety (apply to every audio change)

1. Off by default; when off there are no timers, no COM objects, no hooks.
2. Ownership journal: record endpoint, previous mute/volume, time, reason **before** acting. Restore only what FPM changed; if the user changed it since, do nothing (L19).
3. Restore on app exit, session end, crash recovery at next start, and when the rule condition ends.
4. Never act on a device not in the user's configured set; debounce brief Bluetooth flaps; hysteresis on battery thresholds.
5. Never mute a call app that has an active capture session when "Meeting guard" is on.
6. Coexist with the owner's Audio Guardian (detect, warn once, never kill or change it, no shared files/keys).
7. No network, no telemetry. Unknown battery is "Unavailable", never 0%.
8. All COM access behind interfaces with fakes so tests need no audio hardware; owner runs the hardware matrix.
