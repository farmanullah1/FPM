// SPDX-License-Identifier: GPL-3.0-or-later
//! Event listeners and action application split from `rules.rs` (card V10-R4-02).

use std::sync::{Mutex, MutexGuard};

use fpm_rules::{Rule, RuleEngine, RuleFactSnapshot, RuleOutcome};

use crate::models::AudioGuardState;
use crate::power::{AudioGuardMode, PowerListener, PowerSnapshot};
use crate::rules::{AudioRuleOptions, CoordinatorShared, DeviceRuleListener, PowerRuleListener};
use crate::traits::DeviceListener;

const EARPHONES_DISCONNECTED_RULE_ID: &str = "audio.earphones-disconnected";

impl DeviceListener for DeviceRuleListener {
    fn earphones_disconnected(&self, reason: &str) {
        if let Some(shared) = self.shared.upgrade() {
            shared.on_earphones_disconnected(reason);
        }
    }

    fn earphones_reconnected(&self, reason: &str) {
        if let Some(shared) = self.shared.upgrade() {
            shared.on_earphones_reconnected(reason);
        }
    }
}

impl PowerListener for PowerRuleListener {
    fn power_changed(&self, reason: &str) {
        if let Some(shared) = self.shared.upgrade() {
            shared.on_power_changed(reason);
        }
    }
}

impl CoordinatorShared {
    pub(crate) fn snapshot_facts(&self) -> (Option<fpm_rules::AudioFacts>, PowerSnapshot) {
        let facts = self.facts.get_facts();
        (facts, self.power.read())
    }

    pub(crate) fn build_snapshot(&self) -> fpm_rules::RuleFactSnapshot {
        let (facts, power) = self.snapshot_facts();
        let mut builder = RuleFactSnapshot::builder();
        RuleFactSnapshot::add_audio(&mut builder, facts.as_ref());
        RuleFactSnapshot::add_battery(
            &mut builder,
            power.battery_percent.is_some(),
            power.battery_percent,
            power.charging.unwrap_or(false),
        );
        builder.build()
    }

    pub(crate) fn evaluate_now(&self) -> Vec<RuleOutcome> {
        let mut state = lock(&self.state);
        if state.disposed
            || matches!(
                self.controller.state(),
                AudioGuardState::Off | AudioGuardState::Paused
            )
        {
            return Vec::new();
        }

        let facts = self.facts.get_facts();
        let mut disconnected_now = false;
        if let Some(connected) = facts.as_ref().and_then(|facts| facts.earphones_connected) {
            disconnected_now = state.observed_earphones_connected == Some(true) && !connected;
            state.observed_earphones_connected = Some(connected);
        }
        let power = self.power.read();
        let mut builder = RuleFactSnapshot::builder();
        RuleFactSnapshot::add_audio(&mut builder, facts.as_ref());
        RuleFactSnapshot::add_battery(
            &mut builder,
            power.battery_percent.is_some(),
            power.battery_percent,
            power.charging.unwrap_or(false),
        );
        let snapshot = builder.build();
        let now = self.clock.now_seconds();
        let outcomes = state.engine.evaluate(snapshot.facts(), now);
        for outcome in &outcomes {
            if outcome.fired() && outcome.rule.acts_automatically {
                if outcome.rule.id == EARPHONES_DISCONNECTED_RULE_ID && !disconnected_now {
                    continue;
                }
                self.apply(&state.options, &outcome.rule);
            }
        }
        outcomes
    }

    pub(crate) fn test_now(&self, rule_id: &str) -> Option<RuleOutcome> {
        let rule = {
            let state = lock(&self.state);
            state
                .engine
                .rules()
                .iter()
                .find(|rule| rule.id == rule_id)
                .cloned()
        }?;
        let snapshot = self.build_snapshot();
        let mut test_rule = rule;
        test_rule.enabled = true;
        test_rule.cooldown_seconds = 0;
        let mut engine = RuleEngine::new(vec![test_rule]);
        let now = self.clock.now_seconds();
        engine.evaluate(snapshot.facts(), now).into_iter().next()
    }

    pub(crate) fn apply(&self, options: &AudioRuleOptions, rule: &Rule) {
        match rule.audio_action {
            fpm_rules::RuleAudioAction::MuteSpeaker => self.apply_mute(options, &rule.explain),
            fpm_rules::RuleAudioAction::UnmuteSpeaker => self.controller.restore(None),
            fpm_rules::RuleAudioAction::Notify => {
                if let Some(notify) = &self.notify {
                    notify(&rule.explain);
                }
            }
            fpm_rules::RuleAudioAction::CapSpeaker => {
                if let Some(endpoint) = self.devices.default_playback_endpoint_id()
                    && !endpoint.is_empty()
                {
                    let _ = self.controller.cap_speaker(
                        &rule.explain,
                        &endpoint,
                        options.safe_volume_cap_percent,
                    );
                }
            }
            fpm_rules::RuleAudioAction::None => {}
        }
    }

    pub(crate) fn apply_mute(&self, options: &AudioRuleOptions, reason: &str) {
        if options.mode == AudioGuardMode::PerApp && !options.per_app_process_names.is_empty() {
            for app in &options.per_app_process_names {
                let _ = self.controller.mute_app(app, reason);
            }
            return;
        }
        if let Some(endpoint) = self.devices.default_playback_endpoint_id()
            && !endpoint.is_empty()
        {
            let _ = self.controller.mute_speaker(reason, &endpoint);
        }
    }

    pub(crate) fn on_power_changed(&self, _reason: &str) {
        if lock(&self.state).attached {
            self.evaluate_now();
        }
    }

    pub(crate) fn on_earphones_disconnected(&self, _reason: &str) {
        let (attached, options) = {
            let state = lock(&self.state);
            (state.attached, state.options.clone())
        };
        if !attached {
            return;
        }
        self.remember_playback_volume(&options);
        if options.pause_media_on_disconnect
            && let Some(media) = &self.media_keys
        {
            media.send_play_pause();
        }
        self.evaluate_now();
    }

    pub(crate) fn on_earphones_reconnected(&self, _reason: &str) {
        let (attached, options) = {
            let state = lock(&self.state);
            (state.attached, state.options.clone())
        };
        if !attached {
            return;
        }
        if options.remember_volume_per_device {
            self.restore_remembered_volume();
        }
        self.evaluate_now();
    }

    pub(crate) fn remember_playback_volume(&self, options: &AudioRuleOptions) {
        if !options.remember_volume_per_device {
            return;
        }
        let Some(endpoint) = self.devices.default_playback_endpoint_id() else {
            return;
        };
        if endpoint.is_empty() || self.is_owned(&endpoint) {
            return;
        }
        if let Some(state) = self.endpoints.get_state(&endpoint)
            && !state.is_muted
        {
            lock(&self.state)
                .volume_memory
                .insert(endpoint, state.volume_percent);
        }
    }

    pub(crate) fn restore_remembered_volume(&self) {
        let Some(endpoint) = self.devices.default_playback_endpoint_id() else {
            return;
        };
        if endpoint.is_empty() || self.is_owned(&endpoint) {
            return;
        }
        let remembered = lock(&self.state).volume_memory.get(&endpoint).copied();
        let Some(remembered) = remembered else {
            return;
        };
        if let Some(state) = self.endpoints.get_state(&endpoint)
            && !state.is_muted
            && (state.volume_percent - remembered).abs() > 0.5
        {
            self.endpoints.set_volume(&endpoint, remembered);
        }
    }

    pub(crate) fn is_owned(&self, endpoint_id: &str) -> bool {
        self.controller
            .active_entries()
            .iter()
            .any(|entry| !entry.is_session && entry.endpoint_id == endpoint_id)
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
