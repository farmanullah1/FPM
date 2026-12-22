// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests for `fpm-ui`.

use fpm_ui::{
    ContrastLevel, MotionEnvironment, MotionLevel, MotionPolicy, contrast_ratio, meets_contrast,
};

#[test]
fn motion_none_when_system_animations_disabled() {
    let env = MotionEnvironment {
        system_animations_enabled: false,
        ..MotionEnvironment::default()
    };
    assert_eq!(MotionPolicy::resolve(&env), MotionLevel::None);
}

#[test]
fn motion_reduced_when_reduce_motion() {
    let env = MotionEnvironment {
        reduce_motion: true,
        ..MotionEnvironment::default()
    };
    assert_eq!(MotionPolicy::resolve(&env), MotionLevel::Reduced);
}

#[test]
fn motion_full_when_all_enabled() {
    assert_eq!(
        MotionPolicy::resolve(&MotionEnvironment::default()),
        MotionLevel::Full
    );
}

#[test]
fn motion_allows_fades_and_transforms() {
    assert!(MotionPolicy::allows_fades(MotionLevel::Reduced));
    assert!(!MotionPolicy::allows_transforms(MotionLevel::Reduced));
    assert!(MotionPolicy::allows_transforms(MotionLevel::Full));
}

#[test]
fn motion_duration_zero_when_none() {
    assert_eq!(
        MotionPolicy::duration(MotionLevel::None, MotionPolicy::STANDARD_DURATION),
        std::time::Duration::ZERO
    );
}

#[test]
fn motion_stagger_delay_caps_at_12() {
    assert_eq!(
        MotionPolicy::stagger_delay(0, None),
        std::time::Duration::ZERO
    );
    assert_eq!(
        MotionPolicy::stagger_delay(1, None),
        MotionPolicy::STAGGER_STEP
    );
    assert_eq!(
        MotionPolicy::stagger_delay(100, None),
        MotionPolicy::STAGGER_STEP * 11
    );
}

#[test]
fn contrast_ratio_black_white_is_21() {
    let r = contrast_ratio("#000000", "#FFFFFF").unwrap();
    assert!((r - 21.0).abs() < 0.01);
}

#[test]
fn contrast_meets_body() {
    assert!(meets_contrast("#1F1F1F", "#FFFFFF", ContrastLevel::Body));
    assert!(!meets_contrast("#CCCCCC", "#FFFFFF", ContrastLevel::Body));
}
