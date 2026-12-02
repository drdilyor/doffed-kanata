#[cfg(any(target_os = "linux", target_os = "android"))]
mod linux {
    use super::super::*;

    #[test]
    fn linux_device_parses_properly() {
        let source = r#"
(dofcfg linux-device-detect-mode any)
(dofsrc) (doflayer base)"#;
        let icfg = parse_cfg(source)
            .map_err(|e| log::info!("{:?}", miette::Error::from(e)))
            .expect("no error");
        assert_eq!(
            icfg.options.linux_opts.linux_device_detect_mode,
            Some(DeviceDetectMode::Any)
        );

        let source = r#"
(dofcfg linux-device-detect-mode keyboard-only)
(dofsrc) (doflayer base)"#;
        let icfg = parse_cfg(source)
            .map_err(|e| log::info!("{:?}", miette::Error::from(e)))
            .expect("no error");
        assert_eq!(
            icfg.options.linux_opts.linux_device_detect_mode,
            Some(DeviceDetectMode::KeyboardOnly)
        );

        let source = r#"
(dofcfg linux-device-detect-mode keyboard-mice)
(dofsrc) (doflayer base)"#;
        let icfg = parse_cfg(source)
            .map_err(|e| log::info!("{:?}", miette::Error::from(e)))
            .expect("no error");
        assert_eq!(
            icfg.options.linux_opts.linux_device_detect_mode,
            Some(DeviceDetectMode::KeyboardMice)
        );

        let source = r#"(dofsrc mmid) (doflayer base 1)"#;
        let icfg = parse_cfg(source)
            .map_err(|e| log::info!("{:?}", miette::Error::from(e)))
            .expect("no error");
        assert_eq!(
            icfg.options.linux_opts.linux_device_detect_mode,
            Some(DeviceDetectMode::Any)
        );

        let source = r#"(dofsrc a) (doflayer base b)"#;
        let icfg = parse_cfg(source)
            .map_err(|e| log::info!("{:?}", miette::Error::from(e)))
            .expect("no error");
        assert_eq!(
            icfg.options.linux_opts.linux_device_detect_mode,
            Some(DeviceDetectMode::KeyboardMice)
        );

        let source = r#"
(dofcfg linux-device-detect-mode not an opt)
(dofsrc) (doflayer base)"#;
        parse_cfg(source)
            .map(|_| ())
            .map_err(|e| log::info!("{:?}", miette::Error::from(e)))
            .expect_err("error should happen");
    }

    #[test]
    fn doflayermap_mouse_sets_detect_mode_any() {
        // Issue #2096: a mouse button listed ONLY in doflayermap (not dofsrc) must still
        // cause Linux to grab mouse devices (DeviceDetectMode::Any), because parse_layers
        // inserts the mouse OsCode into mapped_keys.
        let source = r#"
(dofsrc)
(doflayermap (base)
  mmid v
)"#;
        let icfg = parse_cfg(source)
            .map_err(|e| log::info!("{:?}", miette::Error::from(e)))
            .expect("parses");
        assert!(icfg.mapped_keys.contains(&OsCode::BTN_MIDDLE));
        assert_eq!(
            icfg.options.linux_opts.linux_device_detect_mode,
            Some(DeviceDetectMode::Any)
        );
    }

    #[test]
    fn doflayermap_without_mouse_stays_keyboard_mice() {
        // Negative control: a keyboard-only doflayermap must NOT flip the mode to Any.
        let source = r#"
(dofsrc a)
(doflayermap (base)
  b c
)"#;
        let icfg = parse_cfg(source)
            .map_err(|e| log::info!("{:?}", miette::Error::from(e)))
            .expect("parses");
        assert_eq!(
            icfg.options.linux_opts.linux_device_detect_mode,
            Some(DeviceDetectMode::KeyboardMice)
        );
    }

    #[test]
    fn doflayermap_mouse_with_explicit_defcfg_mode_keeps_override() {
        // An explicit `linux-device-detect-mode` in dofcfg must win even when a mouse button is
        // also named in doflayermap: the is_none() guard skips auto-derivation, so the user's
        // choice is preserved (mmid still lands in mapped_keys, but it must not flip the mode).
        let source = r#"
(dofcfg linux-device-detect-mode keyboard-only)
(dofsrc)
(doflayermap (base)
  mmid v
)"#;
        let icfg = parse_cfg(source)
            .map_err(|e| log::info!("{:?}", miette::Error::from(e)))
            .expect("parses");
        assert!(icfg.mapped_keys.contains(&OsCode::BTN_MIDDLE));
        assert_eq!(
            icfg.options.linux_opts.linux_device_detect_mode,
            Some(DeviceDetectMode::KeyboardOnly)
        );
    }
}
