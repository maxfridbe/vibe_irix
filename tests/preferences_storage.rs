//! Exercise persistence in a fresh process so host mount configuration is isolated.
use vibe_irix::{model::Desktop, preferences::Autosave, system::mount};
#[test]
fn preferences_survive_restart_in_the_mapped_directory() {
    if std::env::var_os("VIBE_PREFS_TEST_CHILD").is_none() {
        let root = std::env::temp_dir().join(format!("vibe-prefs-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "preferences_survive_restart_in_the_mapped_directory",
            ])
            .env("VIBE_PREFS_TEST_CHILD", "1")
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_DATA_HOME", root.join("data"))
            .status()
            .unwrap();
        std::fs::remove_dir_all(root).unwrap();
        assert!(result.success());
        return;
    }
    let mut desktop = Desktop::default();
    let mut autosave = Autosave::default();
    autosave.update(&mut desktop, [390., 844.], 0.);
    assert_eq!(desktop.ui_scale, 0.6);
    assert!(
        mount::request(
            "read",
            &format!(
                "{}/{}",
                mount::writable_directory(),
                vibe_irix::preferences::FILE
            ),
            None
        )
        .is_ok(),
        "create defaults on first update, without requiring another interaction"
    );
    use vibe_irix::preferences::scripts;
    scripts::access("/tmp/app.ts", "set", "angle", serde_json::json!(42)).unwrap();
    desktop.ui_scale = 0.45;
    desktop.slow_mode = true;
    desktop.animation_speed = 0.15;
    autosave.update(&mut desktop, [390., 844.], 1.);
    autosave.update(&mut desktop, [390., 844.], 2.);
    let path = format!("{}/.Xdefaults", mount::writable_directory());
    assert!(
        mount::request("read", &path, None)
            .unwrap()
            .as_str()
            .unwrap()
            .contains("VibeIrix*uiScale: 0.45")
    );
    let mut restored = Desktop::default();
    Autosave::default().update(&mut restored, [1280., 800.], 0.);
    assert_eq!(
        restored.ui_scale, 0.45,
        "saved scale overrides screen defaults"
    );
    assert_eq!(
        scripts::access("/tmp/app.ts", "get", "angle", serde_json::Value::Null).unwrap(),
        42
    );
    assert_eq!(
        scripts::access("/tmp/app.ts", "os", "uiScale", serde_json::Value::Null)
            .unwrap()
            .as_f64()
            .unwrap() as f32,
        0.45
    );
    restored.ui_scale = 0.8;
    let mut again = Autosave::default();
    again.update(&mut restored, [1280., 800.], 0.);
    restored.ui_scale = 0.8;
    again.update(&mut restored, [1280., 800.], 1.);
    again.update(&mut restored, [1280., 800.], 2.);
    assert!(
        mount::request("read", &path, None)
            .unwrap()
            .as_str()
            .unwrap()
            .contains("*angle: 42")
    );
    assert!(restored.slow_mode);
    assert_eq!(restored.animation_speed, 0.15);
    assert!(
        restored
            .system
            .new_document("a.ts")
            .starts_with(&mount::writable_directory())
    );
    let invalid = "VibeIrix*uiScale: -1\n";
    mount::request("write", &path, Some(invalid)).unwrap();
    let mut reload = Autosave::default();
    reload.update(&mut restored, [1280., 800.], 0.);
    reload.update(&mut restored, [1280., 800.], 2.);
    assert_eq!(
        mount::request("read", &path, None)
            .unwrap()
            .as_str()
            .unwrap(),
        invalid
    );
}
