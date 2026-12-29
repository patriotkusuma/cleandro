use cleandro_core::backup::{load_snapshot, save_snapshot};
use cleandro_core::models::{DeviceState, PackageEntry};
use cleandro_core::parsers;

#[test]
fn parses_adb_devices_with_states() {
    let sample = r#"
* daemon not running; starting now at tcp:5037
* daemon started successfully
List of devices attached
RR8Y200PWNK            device product:a16nsxx model:SM_A165F device:a16 transport_id:1
RRCX803XWAL            unauthorized transport_id:2
"#;
    let devices = parsers::parse_adb_devices(sample);
    assert_eq!(devices.len(), 2);
    assert_eq!(devices[0].serial, "RR8Y200PWNK");
    assert_eq!(devices[0].state, DeviceState::Device);
    assert_eq!(devices[0].model.as_deref(), Some("SM_A165F"));
    assert_eq!(devices[1].serial, "RRCX803XWAL");
    assert_eq!(devices[1].state, DeviceState::Unauthorized);
}

#[test]
fn parses_device_profile_and_uptime() {
    let profile_raw = r#"
manufacturer=samsung
model=SM-A165F
device=a16
release=17
sdk=37
oneui=90000
sales_code=XID
build_id=CP2A.260605.016.A165FXXUBEZJ7
"#;
    let profile = parsers::parse_device_profile("RR8Y200PWNK", profile_raw);
    assert_eq!(profile.manufacturer, "samsung");
    assert_eq!(profile.model, "SM-A165F");
    assert_eq!(profile.sdk, 37);
    assert_eq!(profile.one_ui_version.as_deref(), Some("90000"));
    assert_eq!(profile.sales_code.as_deref(), Some("XID"));

    assert_eq!(
        parsers::parse_uptime_days(" 22:31:21 up 9 days, 19:00,  0 users,  load average: 24.64"),
        Some(9)
    );
    assert_eq!(
        parsers::parse_uptime_days(" 22:33:12 up 1 day, 17:12,  0 users"),
        Some(1)
    );
    assert_eq!(
        parsers::parse_uptime_days(" 10:00:00 up 04:15, 0 users"),
        Some(0)
    );
}

#[test]
fn parses_meminfo_and_loadavg() {
    let mem_raw = r#"
MemTotal:        7846236 kB
MemFree:          787492 kB
MemAvailable:    3500636 kB
Cached:          2382132 kB
SwapTotal:       8388604 kB
SwapFree:        4962564 kB
"#;
    let mem = parsers::parse_meminfo(mem_raw);
    assert_eq!(mem.total_kb, 7_846_236);
    assert_eq!(mem.available_kb, 3_500_636);
    assert_eq!(mem.swap_used_kb(), 3_426_040);
    assert!(mem.available_pct() > 40.0);

    let load = parsers::parse_loadavg("17.15 17.12 17.36 3/6607 17839");
    assert!((load.load_1m - 17.15).abs() < 0.01);
}

#[test]
fn parses_df_and_diskstats_a35_fixture() {
    let df_raw = r#"
Filesystem     1K-blocks      Used Available Use% Mounted on
/dev/block/dm-60 235415532 222707292  12708240  95% /data/user/0
"#;
    let st = parsers::parse_df_k(df_raw);
    assert_eq!(st.used_pct, 95);
    assert_eq!(st.free_bytes, 12_708_240 * 1024);

    let disk_raw = r#"
Data-Free: 12708240K / 235415532K total = 5% free
Photos Size: 53043470336
Videos Size: 79248408576
Audio Size: 363667456
Downloads Size: 0
System Size: 33812402176
Other Size: 12623880192
"#;
    let bd = parsers::parse_diskstats(disk_raw);
    assert_eq!(bd.videos_bytes, 79_248_408_576);
    assert_eq!(bd.photos_bytes, 53_043_470_336);
    assert_eq!(bd.system_bytes, 33_812_402_176);
}

#[test]
fn parses_battery_and_thermal() {
    let bat_raw = r#"
  AC powered: false
  USB powered: true
  status: 2
  health: 2
  level: 53
  voltage: 3985
  temperature: 324
12-29 22:33:00.977  Sending ACTION_BATTERY_CHANGED: level:10, temperature:999
"#;
    let bat = parsers::parse_battery(bat_raw);
    assert_eq!(bat.level_pct, 53);
    assert!((bat.temperature_c - 32.4).abs() < 0.01);
    assert_eq!(bat.health_label(), "good");
    assert!(bat.usb_powered);

    let therm_raw = r#"
Thermal Status: 0
	Temperature{mValue=35.1, mType=0, mName=AP, mStatus=0}
	Temperature{mValue=32.3, mType=2, mName=BAT, mStatus=0}
	Temperature{mValue=34.3, mType=3, mName=SKIN, mStatus=0}
"#;
    let therm = parsers::parse_thermal(therm_raw);
    assert_eq!(therm.status_code, 0);
    assert_eq!(therm.ap_c, Some(35.1));
    assert_eq!(therm.battery_c, Some(32.3));
    assert_eq!(therm.skin_c, Some(34.3));
}

#[test]
fn parses_package_dump_sideload_and_preload() {
    let dump_sideload = r#"
    versionName=4.4.0
    installerPackageName=com.google.android.packageinstaller
      firstInstallTime=2026-12-22 00:34:53
      firstInstallTime=1970-01-01 07:00:00
"#;
    let meta = parsers::parse_package_dump("com.oxied.app", dump_sideload);
    assert!(meta.is_sideloaded());
    assert!(!meta.is_regional_preload());
    assert_eq!(
        meta.first_install_time.as_deref(),
        Some("2026-12-22 00:34:53")
    );

    let dump_preload = r#"
    codePath=/prism/priv-app/appcloud_oobe_samsungGlobal_release
    versionName=20.0.0.1.20
    installerPackageName=com.samsung.android.app.omcagent
"#;
    let preload = parsers::parse_package_dump("com.aura.oobe.samsung.gl", dump_preload);
    assert!(!preload.is_sideloaded());
    assert!(preload.is_regional_preload());
}

#[test]
fn saves_and_loads_backup_snapshot() {
    let dir = std::env::temp_dir().join("cleandro_backup_test");
    let _ = std::fs::remove_dir_all(&dir);
    let pkgs = vec![
        PackageEntry {
            id: "com.aura.oobe.samsung.gl".to_string(),
            is_system: true,
            is_enabled: false,
            has_overlay_permission: false,
            meta: None,
        },
        PackageEntry {
            id: "com.whatsapp".to_string(),
            is_system: false,
            is_enabled: true,
            has_overlay_permission: false,
            meta: None,
        },
    ];
    let path = save_snapshot(&dir, "RR8Y200PWNK", "SM-A165F", &pkgs).unwrap();
    let loaded = load_snapshot(&path).unwrap();
    assert_eq!(loaded.serial, "RR8Y200PWNK");
    assert_eq!(loaded.system_packages, vec!["com.aura.oobe.samsung.gl"]);
    assert_eq!(loaded.user_packages, vec!["com.whatsapp"]);
    assert_eq!(loaded.disabled_packages, vec!["com.aura.oobe.samsung.gl"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn parses_accessibility_notification_listeners_and_device_admins() {
    assert!(parsers::parse_component_list("null").is_empty());
    assert!(parsers::parse_component_list("").is_empty());
    assert_eq!(
        parsers::parse_component_list("com.example.a/.MyA11yService:com.example.b/.OtherService"),
        vec![
            "com.example.a/.MyA11yService",
            "com.example.b/.OtherService"
        ]
    );

    let policy = r#"
Current Device Policy Manager state:
  Enabled Device Admins (User 0, provisioningState: 0):
    com.google.android.gms/.mdm.receivers.MdmDeviceAdminReceiver:
      uid=10237
    com.samsung.android.knox.containercore/.AdminReceiver:
      uid=5250

  mPasswordOwner=-1
"#;
    assert_eq!(
        parsers::parse_device_admins(policy),
        vec![
            "com.google.android.gms/.mdm.receivers.MdmDeviceAdminReceiver",
            "com.samsung.android.knox.containercore/.AdminReceiver"
        ]
    );
}

#[test]
fn parses_du_sk_sorted_descending() {
    let raw = "
512000\t/sdcard/Pictures
2048000\t/sdcard/DCIM
102400\t/sdcard/Music
";
    let folders = parsers::parse_du_sk(raw);
    assert_eq!(folders.len(), 3);
    assert_eq!(folders[0].path, "/sdcard/DCIM");
    assert_eq!(folders[0].size_bytes, 2_048_000 * 1024);
    assert_eq!(folders[2].path, "/sdcard/Music");
}
