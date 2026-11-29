use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jlong, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use std::sync::atomic::{AtomicI64, Ordering};

static BLOCKED_COUNT: AtomicI64 = AtomicI64::new(0);

/// Telemetry, ad, and analytics hosts/paths to drop before WebView opens a socket.
/// Auth, login, captcha, and video CDN domains are intentionally preserved.
const BLOCKED_PATTERNS: &[&str] = &[
    "://mon.tiktokv.com",
    "://mon-va.tiktokv.com",
    "://mon-sg.tiktokv.com",
    "://mon-useast2a.tiktokv.com",
    "://log.tiktokv.com",
    "://log-va.tiktokv.com",
    "://log-sg.tiktokv.com",
    "://mcs.tiktokv.com",
    "://mcs-sg.tiktokv.com",
    "://mcs-va.tiktokv.com",
    "://analytics.tiktok.com",
    "://analytics-sg.tiktok.com",
    "://ads.tiktok.com",
    "://business-api.tiktok.com",
    "byteoversea.com/service/2/app_log",
    "tiktokv.com/service/2/app_log",
    "doubleclick.net",
    "googlesyndication.com",
    "google-analytics.com",
    "googletagmanager.com",
    "facebook.com/tr",
    "connect.facebook.net",
];

fn is_blocked(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    BLOCKED_PATTERNS.iter().any(|p| lower.contains(p))
}

#[no_mangle]
pub extern "system" fn Java_com_n3on_rusttok_RustBridge_shouldBlockUrl(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jboolean {
    let Ok(url_str) = env.get_string(&url) else {
        return JNI_FALSE;
    };
    let s: String = url_str.into();
    if is_blocked(&s) {
        BLOCKED_COUNT.fetch_add(1, Ordering::Relaxed);
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[no_mangle]
pub extern "system" fn Java_com_n3on_rusttok_RustBridge_getBlockedCount(
    _env: JNIEnv,
    _class: JClass,
) -> jlong {
    BLOCKED_COUNT.load(Ordering::Relaxed)
}

#[no_mangle]
pub extern "system" fn Java_com_n3on_rusttok_RustBridge_getUserAgent(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let ua = "Mozilla/5.0 (Linux; Android 13; 23028RNCAG) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";
    env.new_string(ua)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3on_rusttok_RustBridge_getUpdateApiUrl(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let url = "https://api.github.com/repos/NNgocCongAnh/rusttok/releases/latest";
    env.new_string(url)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3on_rusttok_RustBridge_getInjectJs(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let js = r#"(function(){
        if (window.__rusttokInjected) return;
        window.__rusttokInjected = true;
        const hideOpenApp = () => {
            document.querySelectorAll('[class*="BottomOpenApp"],[class*="DivOpenApp"],[data-e2e="bottom-open-app"],[id*="open-app"]').forEach(el => {
                el.style.display = 'none';
            });
        };
        const obs = new MutationObserver(hideOpenApp);
        if (document.body) obs.observe(document.body, { childList: true, subtree: true });
        hideOpenApp();
        document.addEventListener('visibilitychange', () => {
            if (document.hidden) {
                document.querySelectorAll('video').forEach(v => { try { v.pause(); } catch(e){} });
            }
        });
    })();"#;
    env.new_string(js)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}
