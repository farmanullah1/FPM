// SPDX-License-Identifier: GPL-3.0-or-later
//! Replays every C#-exported Audio Guard golden vector against `fpm-audio` (card V10-R4-01).

#[path = "common/mod.rs"]
mod common;
#[path = "golden/controller.rs"]
mod golden_controller;
#[path = "golden/journal.rs"]
mod golden_journal;
#[path = "golden/logic.rs"]
mod golden_logic;
#[path = "golden/power.rs"]
mod golden_power;
#[path = "golden/r403.rs"]
mod golden_r403;
#[path = "golden/rule_support.rs"]
mod golden_rule_support;
#[path = "golden/rules.rs"]
mod golden_rules;
