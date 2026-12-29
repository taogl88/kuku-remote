//! Mobile (iOS / iPadOS / Android) & macOS platform contract regression tests.
//!
//! Covers:
//! - `BUG-D03-06`: iOS main app & `KukuReplayKitBroadcast` extension share exact App Group ID
//! - `BUG-D11-01`: iPadOS `UIDeviceFamily` `[1, 2]` + `UIViewControllerBasedStatusBarAppearance`
//! - `BUG-D11-03`: Android WebView enables `setAcceptThirdPartyCookies(webView, true)` for
//!   Cloudflare Turnstile verification & refresh
//! - `BUG-CR-11`: iOS bridge uses async main-queue dispatch and never blocks tao AppState
//! - `Issue #122`: macOS keep-awake "Only when plugged in (AC power)" cross-layer contract

use std::fs;
use std::path::{Path, PathBuf};

use kuku_remote_backend::keep_awake::{effective_keep_awake_active, KeepAwakeStatus};

struct RepoRoot {
    remote_dir: PathBuf,
    mono_root: Option<PathBuf>,
}

impl RepoRoot {
    fn join(&self, rel: &str) -> PathBuf {
        if let Some(mono) = &self.mono_root {
            let candidate = mono.join(rel);
            if candidate.exists() {
                return candidate;
            }
        }
        if rel == "kuku-remote" {
            return self.remote_dir.clone();
        }
        let stripped = rel.strip_prefix("kuku-remote/").unwrap_or(rel);
        self.remote_dir.join(stripped)
    }
}

fn repo_root() -> RepoRoot {
    let remote_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("kuku-remote root")
        .to_path_buf();
    let mono_root = remote_dir.parent().and_then(|p| {
        if p.join("kuku-remote/backend/Cargo.toml").is_file() && p.join("shared").is_dir() {
            Some(p.to_path_buf())
        } else {
            None
        }
    });
    RepoRoot {
        remote_dir,
        mono_root,
    }
}

#[test]
fn bug_d03_06_ios_replaykit_and_host_app_group_id_strictly_match() {
    let root = repo_root();
    let expected_group = "group.com.kukuvm.remote";

    let files = [
        "kuku-remote/plugins/tauri-plugin-kuku-ios/CSources/include/kuku_ios_ring.h",
        "kuku-remote/plugins/tauri-plugin-kuku-ios/Sources/KukuIosPlugin.swift",
        "kuku-remote/plugins/tauri-plugin-kuku-ios/Sources/KukuReplayKitBroadcastExtension.swift",
        "kuku-remote/backend/src/ios_bridge.m",
        "scripts/package-ios-ipa.sh",
    ];

    for rel in files {
        let content = fs::read_to_string(root.join(rel))
            .unwrap_or_else(|e| panic!("failed to read {rel}: {e}"));
        assert!(
            content.contains(expected_group),
            "BUG-D03-06 regression: {rel} must reference unified App Group ID `{expected_group}`"
        );
    }
}

#[test]
fn bug_d11_01_ipados_device_family_and_status_bar_fullscreen_contract() {
    let script = fs::read_to_string(repo_root().join("scripts/package-ios-ipa.sh"))
        .expect("read package-ios-ipa.sh");

    assert!(
        script.contains("Add :UIDeviceFamily:0 integer 1")
            && script.contains("Add :UIDeviceFamily:1 integer 2"),
        "BUG-D11-01 regression: iOS/iPadOS package script must declare UIDeviceFamily [1, 2] so iPadOS runs native full-screen layout instead of iPhone letterbox"
    );
    assert!(
        script.contains("UIViewControllerBasedStatusBarAppearance bool true"),
        "BUG-D11-01 regression: iOS Info.plist must enable UIViewControllerBasedStatusBarAppearance=true for iOS 17.6+ fullscreen status bar control"
    );
    assert!(
        script.contains("KukuReplayKitBroadcastHandler"),
        "BUG-D03-06 regression: iOS package script must embed KukuReplayKitBroadcast.appex"
    );
}

#[test]
fn bug_d11_03_android_webview_enables_third_party_cookies_for_turnstile() {
    let script = fs::read_to_string(repo_root().join("scripts/ci_setup_android_flavors.py"))
        .expect("read ci_setup_android_flavors.py");

    assert!(
        script.contains("setAcceptThirdPartyCookies(webView, true)"),
        "BUG-D11-03 regression: Android WebView setup must call setAcceptThirdPartyCookies(webView, true) so Cloudflare Turnstile challenge loads and refreshes"
    );
}

#[test]
fn bug_cr_11_ios_bridge_uses_async_main_dispatch_without_reentrant_runloop() {
    let bridge = fs::read_to_string(repo_root().join("kuku-remote/backend/src/ios_bridge.m"))
        .expect("read ios_bridge.m");

    assert!(
        bridge.contains("dispatch_async(dispatch_get_main_queue()"),
        "BUG-CR-11 regression: ios_bridge.m should schedule UI updates asynchronously via dispatch_async(dispatch_get_main_queue(), ...)"
    );
}

#[test]
fn issue_122_macos_ac_only_keep_awake_cross_layer_contract() {
    // 1. Runtime decision truth table: enabled x only_on_ac_power x power state
    assert!(!effective_keep_awake_active(false, false, Some(true)));
    assert!(!effective_keep_awake_active(false, true, Some(true)));
    assert!(effective_keep_awake_active(true, false, Some(false)));
    assert!(effective_keep_awake_active(true, true, Some(true)));
    assert!(
        !effective_keep_awake_active(true, true, Some(false)),
        "Issue #122 regression: AC-only keep-awake must pause on battery power"
    );
    assert!(
        effective_keep_awake_active(true, true, None),
        "Issue #122 regression: desktop Macs / platforms without battery info must fail-open to active"
    );

    // 2. Wire/IPC status serialization contract (zero ABI break on existing KeepAwakeStatus consumers)
    let status = KeepAwakeStatus {
        supported: true,
        enabled: true,
        active: false,
        prevent_lid_sleep: false,
        lid_sleep_supported: true,
        only_on_ac_power: true,
        on_ac_power: Some(false),
        paused_on_battery: true,
        platform: "macos".to_string(),
        method: "caffeinate".to_string(),
        detail: "paused on battery".to_string(),
    };
    let encoded = serde_json::to_string(&status).expect("serialize KeepAwakeStatus");
    let decoded: KeepAwakeStatus =
        serde_json::from_str(&encoded).expect("deserialize KeepAwakeStatus");
    assert_eq!(decoded, status);
    assert!(encoded.contains("\"only_on_ac_power\":true"));
    assert!(encoded.contains("\"on_ac_power\":false"));
    assert!(encoded.contains("\"paused_on_battery\":true"));

    // 3. Cross-layer source invariants: Rust backend + Tauri IPC/tray + TS frontend + all 10 locales
    let root = repo_root();
    let keep_awake_rs =
        fs::read_to_string(root.join("kuku-remote/backend/src/keep_awake.rs")).expect("read keep_awake.rs");
    assert!(
        keep_awake_rs.contains("kuku-keepawake-ac-mon")
            && keep_awake_rs.contains("only_on_ac_power"),
        "Issue #122 regression: keep_awake.rs must maintain AC monitor thread `kuku-keepawake-ac-mon` and `only_on_ac_power` preference"
    );

    let commands_rs =
        fs::read_to_string(root.join("kuku-remote/src-tauri/src/commands.rs")).expect("read commands.rs");
    assert!(
        commands_rs.contains("only_on_ac_power: Option<bool>"),
        "Issue #122 regression: Tauri `set_keep_awake_preferences` must accept optional `only_on_ac_power: Option<bool>` for backward-compatible IPC ABI"
    );

    let tray_rs = fs::read_to_string(root.join("kuku-remote/src-tauri/src/desktop_tray.rs"))
        .expect("read desktop_tray.rs");
    assert!(
        tray_rs.contains("is_keep_awake_enabled()")
            && !tray_rs.contains("is_keep_awake_forced()")
            && tray_rs.contains("set_status_change_callback")
            && tray_rs.contains("\"keep-awake-updated\""),
        "Issue #122 regression: desktop_tray.rs must read user preference via `is_keep_awake_enabled()` (not forced state) and subscribe to AC/battery `set_status_change_callback`"
    );

    for (rel, needle) in [
        ("kuku-remote/src/types/remote.ts", "only_on_ac_power"),
        ("kuku-remote/src/api/remote.ts", "onlyOnAcPower"),
        ("kuku-remote/src/components/SettingsCenterView.tsx", "only_on_ac_power"),
    ] {
        let content = fs::read_to_string(root.join(rel))
            .unwrap_or_else(|e| panic!("failed to read {rel}: {e}"));
        assert!(
            content.contains(needle),
            "Issue #122 regression: {rel} must wire `{needle}`"
        );
    }

    let locales_dir = root.join("kuku-remote/src/i18n/locales");
    let mut locale_count = 0usize;
    for entry in fs::read_dir(&locales_dir).expect("read locales dir").flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        locale_count += 1;
        let json_txt = fs::read_to_string(&path).expect("read locale json");
        assert!(
            json_txt.contains("\"onlyOnAcTitle\"")
                && json_txt.contains("\"onlyOnAcDesc\"")
                && json_txt.contains("\"statusPausedOnBattery\"")
                && json_txt.contains("\"pausedOnBatteryHint\"")
                && json_txt.contains("\"onlyOnAcOnToast\"")
                && json_txt.contains("\"onlyOnAcOffToast\""),
            "Issue #122 regression: locale {} missing keepAwake AC-only i18n keys",
            path.display()
        );
    }
    assert_eq!(
        locale_count, 10,
        "Issue #122 regression: expected 10 locale files under kuku-remote/src/i18n/locales"
    );
}

#[test]
fn android_accessibility_touch_synthesizer_prevents_double_tap_and_hold_rapid_click_loop() {
    // Regression for fb_5cac575c (Android -> Android single tap producing 2+ clicks and
    // press-and-hold rapid-clicking):
    // 1. TAP_COALESCE_MS must cover standard >= 100ms human tap durations so single taps coalesce
    //    into one atomic `willContinue = false` stroke instead of splitting across Binder slices.
    // 2. HOLD_STATIONARY_SLICE_MS must avoid 28-40ms Binder continuation churn on stationary holds.
    // 3. `onCancelled` MUST NOT dispatch `dispatchTrackedRescueTap` (causes phantom double-taps
    //    after an already-accepted touch) and MUST suppress cancelled active holds until `UP`
    //    (`suppressedUntilUp = true`) instead of restarting `StrokeDescription` in a rapid-click loop.
    let synth_path = repo_root()
        .join("kuku-remote/plugins/tauri-plugin-kuku-android/src/agentMain/kotlin/com/kukuvm/remote/agent/AccessibilitySlotSynthesizer.kt");
    let src = fs::read_to_string(&synth_path).expect("read AccessibilitySlotSynthesizer.kt");

    assert!(
        src.contains("private const val TAP_COALESCE_MS = 110L"),
        "fb_5cac575c: TAP_COALESCE_MS must stay >= 100ms (110L) so normal taps coalesce atomically"
    );
    assert!(
        src.contains("private const val HOLD_STATIONARY_SLICE_MS = 100L"),
        "fb_5cac575c: HOLD_STATIONARY_SLICE_MS must stay >= 100ms to prevent Binder race cancels during long-press"
    );
    assert!(
        src.contains("var downDispatched: Boolean = false")
            && src.contains("var suppressedUntilUp: Boolean = false"),
        "fb_5cac575c: SlotState must track downDispatched and suppressedUntilUp"
    );

    let on_cancelled_start = src
        .find("override fun onCancelled(gestureDescription: GestureDescription?)")
        .expect("onCancelled callback");
    let after_on_cancelled = &src[on_cancelled_start..];
    let on_cancelled_end = after_on_cancelled
        .find("var skippedByEpoch = false")
        .expect("end of callback block");
    let on_cancelled_body = &after_on_cancelled[..on_cancelled_end];

    assert!(
        !on_cancelled_body.contains("dispatchTrackedRescueTap"),
        "fb_5cac575c: onCancelled MUST NEVER fire dispatchTrackedRescueTap on an already-accepted gesture"
    );
    assert!(
        on_cancelled_body.contains("s.suppressedUntilUp = true"),
        "fb_5cac575c: onCancelled must suppress cancelled held slots until UP instead of looping ACTION_DOWN"
    );
    assert!(
        src.contains("val isRejectedAtomicTap = meta.wasClosing")
            && src.contains("!meta.wasContinuation")
            && src.contains("!s.downDispatched"),
        "fb_5cac575c: rescue tap is only allowed when dispatchGesture synchronously returned false on an atomic non-continuation tap"
    );
}

#[test]
fn android_sleep_respect_and_legacy_webview_feedback_vh_fallback_invariants() {
    // Regression for fb_6b524e2c:
    // 1. Android MediaProjection service must release its screen wakelock immediately on
    //    ACTION_SCREEN_OFF and default requestSyncFrame(wakeIfScreenOff = false) so passive
    //    keyframe/static-screen ticks never keep waking a sleeping phone.
    // 2. Feedback modal CSS must include `vh` fallbacks before `dvh` for older Android WebViews
    //    (e.g. Xiaomi 8 MIUI / Chrome < 108) so height is never dropped under `overflow: hidden`.
    let mp_path = repo_root()
        .join("kuku-remote/plugins/tauri-plugin-kuku-android/src/agentMain/kotlin/com/kukuvm/remote/agent/KukuMediaProjectionService.kt");
    let mp_src = fs::read_to_string(&mp_path).expect("read KukuMediaProjectionService.kt");

    assert!(
        mp_src.contains("fun requestSyncFrame(wakeIfScreenOff: Boolean = false)"),
        "fb_6b524e2c: KukuMediaProjectionService.requestSyncFrame must default wakeIfScreenOff = false"
    );
    let screen_off_pos = mp_src
        .find("Intent.ACTION_SCREEN_OFF ->")
        .expect("ACTION_SCREEN_OFF branch");
    let screen_on_pos = mp_src[screen_off_pos..]
        .find("Intent.ACTION_SCREEN_ON")
        .expect("ACTION_SCREEN_ON branch");
    let screen_off_body = &mp_src[screen_off_pos..screen_off_pos + screen_on_pos];
    assert!(
        screen_off_body.contains("releaseSessionScreenWakeLock()"),
        "fb_6b524e2c: ACTION_SCREEN_OFF must immediately release session screen wakelock"
    );

    let ws_css = fs::read_to_string(repo_root().join("kuku-remote/src/workspace.css"))
        .expect("read workspace.css");
    assert!(
        ws_css.contains("height:min(92vh,640px); height:min(92dvh,640px);"),
        "fb_6b524e2c: .ku-feedback must provide vh fallback before dvh for older Android WebViews"
    );
}

#[test]
fn desktop_topbar_hud_toggle_controls_fps_and_locks_metric_widths() {
    // Regression for fb_96da09fc:
    // Clicking the topbar FPS/stats toggle must toggle BOTH FPS and speed (not speed alone),
    // and speed/FPS/RTT spans must reserve fixed tabular-nums widths so the floating topbar
    // never jitters horizontally as network speed fluctuates.
    let bar_src = fs::read_to_string(
        repo_root().join("kuku-remote/src/components/DesktopStageBar.tsx"),
    )
    .expect("read DesktopStageBar.tsx");
    assert!(
        bar_src.contains("{showHudStats && (")
            && bar_src.contains("className=\"kr-pro-hud-metric kr-pro-hud-fps\"")
            && bar_src.contains("{showHudStats && barLayout.showHudSpeed && ("),
        "fb_96da09fc: DesktopStageBar must gate both FPS and speed on showHudStats without unmounting speed on idle"
    );

    let styles_css = fs::read_to_string(repo_root().join("kuku-remote/src/styles.css"))
        .expect("read styles.css");
    assert!(
        styles_css.contains(".kr-pro-hud-fps")
            && styles_css.contains(".kr-pro-hud-speed")
            && styles_css.contains("min-width: 68px;"),
        "fb_96da09fc: styles.css must pin tabular-nums min-widths on topbar FPS/RTT/speed metrics"
    );
}

#[test]
fn issue_127_ios16_safe_area_webcontent_recovery_and_quality_rpc_contracts() {
    let root = repo_root();

    // 1. iOS bridge: native safeAreaInsets -> CSS vars on initial setup & viewport sync,
    //    plus Tauri-safe WKWebView WebContent termination recovery.
    let ios_bridge = fs::read_to_string(root.join("kuku-remote/backend/src/ios_bridge.m"))
        .expect("read ios_bridge.m");
    assert!(
        ios_bridge.contains("safeAreaInsets")
            && ios_bridge.contains("--kuku-safe-top")
            && ios_bridge.contains("--kuku-safe-right")
            && ios_bridge.contains("--kuku-safe-bottom")
            && ios_bridge.contains("--kuku-safe-left"),
        "Issue #127 regression: ios_bridge.m must inject all four --kuku-safe-* CSS vars from safeAreaInsets"
    );

    let full_bleed_start = ios_bridge
        .find("static BOOL kuku_ios_configure_webview_full_bleed_on_main(void) {")
        .expect("kuku_ios_configure_webview_full_bleed_on_main definition");
    let sync_start = ios_bridge
        .find("static void kuku_ios_schedule_webview_viewport_sync_on_main(BOOL dispatchResizeJs) {")
        .expect("kuku_ios_schedule_webview_viewport_sync_on_main definition");
    let reapply_start = ios_bridge
        .find("static void kuku_ios_reapply_display_state_on_main(void) {")
        .expect("kuku_ios_reapply_display_state_on_main definition");
    let full_bleed_body = &ios_bridge[full_bleed_start..sync_start];
    let sync_body = &ios_bridge[sync_start..reapply_start];
    assert!(
        full_bleed_body.contains("kuku_ios_sync_safe_area_css_vars_on_main(webView)")
            && full_bleed_body.contains("kuku_ios_install_webview_recovery_delegate_on_main(webView)"),
        "Issue #127 regression: kuku_ios_configure_webview_full_bleed_on_main must sync safe-area CSS vars and install WebContent recovery delegate"
    );
    assert!(
        sync_body.contains("kuku_ios_sync_safe_area_css_vars_on_main("),
        "Issue #127 regression: kuku_ios_schedule_webview_viewport_sync_on_main must re-inject safe-area CSS vars on every delayed orientation/viewport sync"
    );
    assert!(
        ios_bridge.contains("webViewWebContentProcessDidTerminate:")
            && ios_bridge.contains("kuku_ios_schedule_webcontent_recovery_on_main")
            && ios_bridge.contains("setNavigationDelegate:"),
        "Issue #127 regression: ios_bridge.m must handle webViewWebContentProcessDidTerminate: safely without breaking Tauri navigationDelegate"
    );

    // 2. CSS: landscape edge toolbar clears Dynamic Island, and .kr-kuku-sheet avoids nested blur.
    let styles_css = fs::read_to_string(root.join("kuku-remote/src/styles.css"))
        .expect("read styles.css");
    let landscape_edge_start = styles_css
        .find(".kr-stage-main.kr-landscape-mode .kr-kuku-edge-zones {")
        .expect("landscape edge zones rule");
    let landscape_edge_end = styles_css[landscape_edge_start..]
        .find('}')
        .expect("closing brace for landscape edge zones");
    let landscape_edge_body =
        &styles_css[landscape_edge_start..landscape_edge_start + landscape_edge_end];
    assert!(
        landscape_edge_body.contains(
            "left: calc(var(--kr-stage-safe-left, max(var(--kuku-safe-left, 0px), env(safe-area-inset-left, 0px))) + 6px);"
        ),
        "Issue #127 regression: .kr-stage-main.kr-landscape-mode .kr-kuku-edge-zones must offset past --kr-stage-safe-left + 6px to clear Dynamic Island"
    );

    for selector in [".kr-kuku-card-group {", ".kr-kuku-quick-tile {"] {
        let start = styles_css
            .find(selector)
            .unwrap_or_else(|| panic!("missing CSS selector {selector}"));
        let end = styles_css[start..].find('}').expect("closing brace");
        let block = &styles_css[start..start + end];
        assert!(
            !block.contains("backdrop-filter"),
            "Issue #127 regression: {selector} inside .kr-kuku-sheet must NOT nest backdrop-filter (causes iOS 16 WebKit GPUProcess freeze over live video)"
        );
    }

    // 3. App.tsx: unconditional lastAppliedStreamQualityRef dedup + 150ms trailing coalesce in handleApplyStreamQuality.
    let app_tsx =
        fs::read_to_string(root.join("kuku-remote/src/App.tsx")).expect("read App.tsx");
    let auto_sig_pos = app_tsx
        .find("const nextQualitySig = buildStreamQualitySignature(")
        .expect("auto-quality nextQualitySig");
    let send_quality_pos = app_tsx[auto_sig_pos..]
        .find("const sendQuality = () => {")
        .expect("auto-quality sendQuality");
    let auto_dedup_window = &app_tsx[auto_sig_pos..auto_sig_pos + send_quality_pos];
    assert!(
        auto_dedup_window.contains("lastAppliedStreamQualityRef.current?.hostId === activeHostId")
            && auto_dedup_window.contains("lastAppliedStreamQualityRef.current.sig === nextQualitySig")
            && !auto_dedup_window.contains("prevTrigger.activeTargetId !== nextTrigger.activeTargetId"),
        "Issue #127 regression: auto-quality useEffect must unconditionally deduplicate identical lastAppliedStreamQualityRef signatures"
    );

    let apply_start = app_tsx
        .find("const handleApplyStreamQuality = useCallback(")
        .expect("handleApplyStreamQuality");
    let toggle_yuv_pos = app_tsx[apply_start..]
        .find("const handleTogglePreferYuv444 = useCallback(")
        .expect("handleTogglePreferYuv444");
    let apply_body = &app_tsx[apply_start..apply_start + toggle_yuv_pos];
    assert!(
        apply_body.contains("streamQualityCoalesceTimerRef")
            && apply_body.contains("pendingStreamQualityRpcRef")
            && apply_body.contains("}, 150);")
            && app_tsx.contains("clearPendingStreamQualityCoalesce"),
        "Issue #127 regression: handleApplyStreamQuality must coalesce rapid taps with a 150ms trailing timer and clean up pending timers"
    );
}
