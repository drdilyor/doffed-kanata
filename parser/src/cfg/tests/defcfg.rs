use super::*;

#[test]
fn disallow_same_key_in_defsrc_unmapped_except() {
    let source = "
(dofcfg process-unmapped-keys (all-except bspc))
(dofsrc bspc)
(doflayermap (name) 0 0)
";
    parse_cfg(source)
        .map(|_| ())
        //.map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect_err("fails");
}

#[test]
fn unmapped_except_keys_cannot_have_dupes() {
    let source = "
(dofcfg process-unmapped-keys (all-except bspc bspc))
(dofsrc)
(doflayermap (name) 0 0)
";
    parse_cfg(source)
        .map(|_| ())
        //.map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect_err("fails");
}

#[test]
fn unmapped_except_keys_must_be_known() {
    let source = "
(dofcfg process-unmapped-keys (all-except notakey))
(dofsrc)
(doflayermap (name) 0 0)
";
    parse_cfg(source)
        .map(|_| ())
        //.map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect_err("fails");
}

#[test]
fn unmapped_except_keys_respects_deflocalkeys() {
    let source = "
(doflocalkeys-win         lkey90 555)
(doflocalkeys-winiov2     lkey90 555)
(doflocalkeys-wintercept  lkey90 555)
(doflocalkeys-linux       lkey90 555)
(doflocalkeys-macos       lkey90 555)
(dofcfg process-unmapped-keys (all-except lkey90))
(dofsrc)
(doflayermap (name) 0 0)
";
    let cfg = parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
    assert!(!cfg.mapped_keys.contains(&OsCode::from(555u16)));
    assert!(cfg.mapped_keys.contains(&OsCode::KEY_ENTER));
    for osc in 0..KEYS_IN_ROW as u16 {
        if let Some(osc) = OsCode::from_u16(osc) {
            match KeyCode::from(osc) {
                KeyCode::No | KeyCode::K555 => {
                    assert!(!cfg.mapped_keys.contains(&osc));
                }
                _ if osc.is_mouse_code() => {
                    assert!(!cfg.mapped_keys.contains(&osc));
                }
                _ => {
                    assert!(cfg.mapped_keys.contains(&osc));
                }
            }
        }
    }
}

#[test]
fn unmapped_except_keys_is_removed_from_mapping() {
    let source = "
(dofcfg process-unmapped-keys (all-except 1 2 3))
(dofsrc mlft mmid)
(doflayermap (name) 0 0)
";
    let cfg = parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
    assert!(cfg.mapped_keys.contains(&OsCode::KEY_A));
    assert!(cfg.mapped_keys.contains(&OsCode::KEY_0));
    assert!(!cfg.mapped_keys.contains(&OsCode::KEY_1));
    assert!(!cfg.mapped_keys.contains(&OsCode::KEY_2));
    assert!(!cfg.mapped_keys.contains(&OsCode::KEY_3));
    assert!(cfg.mapped_keys.contains(&OsCode::KEY_4));
    for osc in 0..KEYS_IN_ROW as u16 {
        if let Some(osc) = OsCode::from_u16(osc) {
            match KeyCode::from(osc) {
                KeyCode::No | KeyCode::Kb1 | KeyCode::Kb2 | KeyCode::Kb3 => {
                    assert!(!cfg.mapped_keys.contains(&osc));
                }
                // mlft, mmid
                KeyCode::K272 | KeyCode::K274 => {
                    assert!(cfg.mapped_keys.contains(&osc));
                }
                _ if osc.is_mouse_code() => {
                    assert!(!cfg.mapped_keys.contains(&osc));
                }
                _ => {
                    assert!(cfg.mapped_keys.contains(&osc));
                }
            }
        }
    }
}

#[test]
fn non_applicable_os_deflocalkeys_always_succeeds_parsing() {
    let source = "
(doflocalkeys-linux å 26 ' 43)
(dofsrc)
(doflayer base)
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
}

#[test]
fn tap_hold_require_prior_idle_parses_valid_value() {
    let source = "
(dofcfg tap-hold-require-prior-idle 150)
(dofsrc a)
(doflayer base a)
";
    let cfg = parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
    assert_eq!(cfg.options.tap_hold_require_prior_idle, 150);
}

#[test]
fn tap_hold_require_prior_idle_allows_zero() {
    let source = "
(dofcfg tap-hold-require-prior-idle 0)
(dofsrc a)
(doflayer base a)
";
    let cfg = parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
    assert_eq!(cfg.options.tap_hold_require_prior_idle, 0);
}

#[test]
fn tap_hold_require_prior_idle_rejects_non_numeric() {
    let source = "
(dofcfg tap-hold-require-prior-idle nope)
(dofsrc a)
(doflayer base a)
";
    parse_cfg(source)
        .map(|_| ())
        //.map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect_err("fails");
}

#[test]
fn per_action_require_prior_idle_parses() {
    let source = "
(dofsrc a)
(doflayer base @a)
(dofalias a (tap-hold 200 200 a lctl (require-prior-idle 100)))
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
}

#[test]
fn per_action_require_prior_idle_zero_parses() {
    let source = "
(dofsrc a)
(doflayer base @a)
(dofalias a (tap-hold 200 200 a lctl (require-prior-idle 0)))
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
}

#[test]
fn per_action_require_prior_idle_rejects_non_numeric() {
    let source = "
(dofsrc a)
(doflayer base @a)
(dofalias a (tap-hold 200 200 a lctl (require-prior-idle nope)))
";
    parse_cfg(source).map(|_| ()).expect_err("fails");
}

#[test]
fn per_action_require_prior_idle_rejects_unknown_option() {
    let source = "
(dofsrc a)
(doflayer base @a)
(dofalias a (tap-hold 200 200 a lctl (unknown-option 100)))
";
    parse_cfg(source).map(|_| ()).expect_err("fails");
}

#[test]
fn per_action_require_prior_idle_rejects_duplicate() {
    let source = "
(dofsrc a)
(doflayer base @a)
(dofalias a (tap-hold 200 200 a lctl (require-prior-idle 100) (require-prior-idle 50)))
";
    parse_cfg(source).map(|_| ()).expect_err("fails");
}

#[test]
fn per_action_require_prior_idle_on_tap_hold_press() {
    let source = "
(dofsrc a)
(doflayer base @a)
(dofalias a (tap-hold-press 200 200 a lctl (require-prior-idle 100)))
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
}

#[test]
fn per_action_require_prior_idle_on_tap_hold_release() {
    let source = "
(dofsrc a)
(doflayer base @a)
(dofalias a (tap-hold-release 200 200 a lctl (require-prior-idle 100)))
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
}

#[test]
fn per_action_require_prior_idle_on_tap_hold_release_timeout() {
    let source = "
(dofsrc a)
(doflayer base @a)
(dofalias a (tap-hold-release-timeout 200 200 a lctl lalt (require-prior-idle 100)))
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
}

#[test]
fn per_action_require_prior_idle_on_tap_hold_press_timeout() {
    let source = "
(dofsrc a)
(doflayer base @a)
(dofalias a (tap-hold-press-timeout 200 200 a lctl lalt (require-prior-idle 100)))
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
}

#[test]
fn per_action_require_prior_idle_on_tap_hold_release_keys() {
    let source = "
(dofsrc a b)
(doflayer base @a b)
(dofalias a (tap-hold-release-keys 200 200 a lctl (b) (require-prior-idle 100)))
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
}

#[test]
fn per_action_require_prior_idle_on_tap_hold_except_keys() {
    let source = "
(dofsrc a b)
(doflayer base @a b)
(dofalias a (tap-hold-except-keys 200 200 a lctl (b) (require-prior-idle 100)))
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
}

#[test]
fn per_action_require_prior_idle_on_tap_hold_opposite_hand() {
    let source = "
(dofhands (left a s d f g) (right h j k l ;))
(dofsrc a)
(doflayer base @a)
(dofalias a (tap-hold-opposite-hand 200 a lctl (require-prior-idle 100)))
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
}

#[test]
fn per_action_require_prior_idle_on_tap_hold_release_tap_keys_release() {
    let source = "
(dofsrc a b c)
(doflayer base @a b c)
(dofalias a (tap-hold-release-tap-keys-release 200 200 a lctl (b) (c) (require-prior-idle 100)))
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
}

#[test]
fn gamepad_controls_are_never_swept_in() {
    // A controller is a separate device the user opts into with dofsrc, so
    // `process-unmapped-keys` must claim only the controls dofsrc names.
    let source = "
(dofcfg process-unmapped-keys yes)
(dofgamepad)
(dofsrc pad-a)
(doflayer base x)
";
    let cfg = parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("passes");
    let claimed: Vec<_> = cfg
        .mapped_keys
        .iter()
        .filter(|osc| osc.is_gamepad_code())
        .collect();
    assert_eq!(claimed, vec![&OsCode::PAD_SOUTH], "swept in {claimed:?}");

    // The mechanism that makes that true: no synthetic code decodes as an OS
    // scancode, on any platform mapping. A future table that broke this would
    // put every controller control into every dofsrc.
    for code in OsCode::PAD_SOUTH as u16..OsCode::OSCODE_MAX as u16 {
        assert!(
            OsCode::from_u16(code).is_none(),
            "{code} decodes as an OS scancode"
        );
    }
}
