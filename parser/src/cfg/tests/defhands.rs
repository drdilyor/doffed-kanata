use super::*;

#[test]
fn opposite_hand_no_args() {
    let source = "
(dofhands (left a s d f) (right j k l ;))
(dofsrc a)
(doflayer base (tap-hold-opposite-hand))
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("tap-hold-opposite-hand with zero args should fail");
}

#[test]
fn opposite_hand_one_arg() {
    let source = "
(dofhands (left a s d f) (right j k l ;))
(dofsrc a)
(doflayer base (tap-hold-opposite-hand 180))
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("tap-hold-opposite-hand with one arg should fail");
}

#[test]
fn opposite_hand_two_args() {
    let source = "
(dofhands (left a s d f) (right j k l ;))
(dofsrc a)
(doflayer base (tap-hold-opposite-hand 180 a))
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("tap-hold-opposite-hand with two args should fail");
}

#[test]
fn dofhands_missing_for_opposite_hand() {
    let source = "
(dofsrc a)
(doflayer base (tap-hold-opposite-hand 180 a lctl))
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("tap-hold-opposite-hand without dofhands should fail");
}

#[test]
fn dofhands_duplicate_blocks() {
    let source = "
(dofhands (left a s d f) (right j k l ;))
(dofhands (left q w e r))
(dofsrc a)
(doflayer base a)
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("duplicate dofhands blocks should fail");
}

#[test]
fn dofhands_key_in_both_groups() {
    let source = "
(dofhands (left a s d f) (right a j k l))
(dofsrc a)
(doflayer base a)
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("same key in both left and right should fail");
}

#[test]
fn dofhands_duplicate_group_name() {
    let source = "
(dofhands (left a s d f) (left q w e r))
(dofsrc a)
(doflayer base a)
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("duplicate left group in dofhands should fail");
}

#[test]
fn dofhands_invalid_group_name() {
    let source = "
(dofhands (center a s d f))
(dofsrc a)
(doflayer base a)
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("invalid group name 'center' should fail");
}

#[test]
fn opposite_hand_unknown_option() {
    let source = "
(dofhands (left a s d f) (right j k l ;))
(dofsrc a)
(doflayer base (tap-hold-opposite-hand 180 a lctl (foo bar)))
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("unknown option foo should fail");
}

#[test]
fn opposite_hand_trailing_keyword() {
    let source = "
(dofhands (left a s d f) (right j k l ;))
(dofsrc a)
(doflayer base (tap-hold-opposite-hand 180 a lctl (timeout)))
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("option list without value should fail");
}

#[test]
fn opposite_hand_invalid_behavior() {
    let source = "
(dofhands (left a s d f) (right j k l ;))
(dofsrc a)
(doflayer base (tap-hold-opposite-hand 180 a lctl (same-hand maybe)))
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("invalid behavior 'maybe' should fail");
}

#[test]
fn opposite_hand_duplicate_option() {
    let source = "
(dofhands (left a s d f) (right j k l ;))
(dofsrc a)
(doflayer base (tap-hold-opposite-hand 180 a lctl (timeout tap) (timeout hold)))
";
    parse_cfg(source)
        .map(|_| ())
        .expect_err("duplicate option timeout should fail");
}

#[test]
fn dofhands_valid_partial() {
    let source = "
(dofhands (left a s d f))
(dofsrc a)
(doflayer base (tap-hold-opposite-hand 180 a lctl))
";
    parse_cfg(source)
        .map_err(|e| eprintln!("{:?}", miette::Error::from(e)))
        .expect("partial dofhands with only left should succeed");
}
