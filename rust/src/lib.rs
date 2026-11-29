use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jlong, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use std::sync::atomic::{AtomicI64, Ordering};

static BLOCKED_COUNT: AtomicI64 = AtomicI64::new(0);

const HOME_URL: &str = "https://www.tiktok.com/foryou";
const UPDATE_API_URL: &str = "https://api.github.com/repos/NNgocCongAnh/rusttok/releases/latest";
const MOBILE_USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 13; 23028RNCAG) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";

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
];

fn is_blocked(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    BLOCKED_PATTERNS.iter().any(|p| lower.contains(p))
}

fn is_allowed_navigation(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

fn parse_version_tuple(v: &str) -> Vec<u32> {
    v.trim()
        .trim_start_matches('v')
        .split('.')
        .map(|part| {
            let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse::<u32>().unwrap_or(0)
        })
        .collect()
}

fn is_newer_version(remote: &str, local: &str) -> bool {
    let r = parse_version_tuple(remote);
    let l = parse_version_tuple(local);
    let len = r.len().max(l.len());
    for i in 0..len {
        let rv = *r.get(i).unwrap_or(&0);
        let lv = *l.get(i).unwrap_or(&0);
        if rv != lv {
            return rv > lv;
        }
    }
    false
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{}\"", key);
    let idx = json.find(&pattern)?;
    let rest = &json[idx + pattern.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    if !after_colon.starts_with('"') {
        return None;
    }
    let content = &after_colon[1..];
    let end = content.find('"')?;
    Some(content[..end].to_string())
}

fn extract_apk_url(json: &str) -> Option<String> {
    let mut search_from = 0;
    while let Some(pos) = json[search_from..].find("\"browser_download_url\"") {
        let abs = search_from + pos;
        if let Some(url) = extract_json_string(&json[abs..], "browser_download_url") {
            if url.ends_with("rusttok.apk") {
                return Some(url);
            }
        }
        search_from = abs + 22;
    }
    None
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
pub extern "system" fn Java_com_n3on_rusttok_RustBridge_isAllowedNavigation(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
) -> jboolean {
    let Ok(url_str) = env.get_string(&url) else {
        return JNI_FALSE;
    };
    let s: String = url_str.into();
    if is_allowed_navigation(&s) {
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
pub extern "system" fn Java_com_n3on_rusttok_RustBridge_getHomeUrl(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    env.new_string(HOME_URL)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3on_rusttok_RustBridge_getUserAgent(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    env.new_string(MOBILE_USER_AGENT)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3on_rusttok_RustBridge_getUpdateApiUrl(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    env.new_string(UPDATE_API_URL)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_n3on_rusttok_RustBridge_parseUpdatePayload(
    mut env: JNIEnv,
    _class: JClass,
    json_str: JString,
    current_version: JString,
) -> jstring {
    let Ok(json_j) = env.get_string(&json_str) else {
        return std::ptr::null_mut();
    };
    let Ok(ver_j) = env.get_string(&current_version) else {
        return std::ptr::null_mut();
    };
    let json: String = json_j.into();
    let local_ver: String = ver_j.into();

    let result = (|| -> Option<String> {
        let tag = extract_json_string(&json, "tag_name")?;
        let clean_tag = tag.trim_start_matches('v');
        if !is_newer_version(clean_tag, &local_ver) {
            return None;
        }
        let apk_url = extract_apk_url(&json)?;
        Some(format!("{}|{}", clean_tag, apk_url))
    })()
    .unwrap_or_default();

    env.new_string(result)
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
        const cleanDom = () => {
            // 1. Hide "Open in TikTok App" banners
            document.querySelectorAll('[class*="BottomOpenApp"],[class*="DivOpenApp"],[data-e2e="bottom-open-app"],[id*="open-app"]').forEach(el => {
                el.style.display = 'none';
            });
            // 2. Hide Shop & LIVE nav clutter while preserving Profile, Repost, Story, Comments
            document.querySelectorAll('[data-e2e="nav-live"],[data-e2e="nav-shop"],a[href^="/live"],a[href*="/shop"]').forEach(el => {
                el.style.display = 'none';
            });
            // 3. Hide Sponsored / Ad feed cards and pause their videos
            document.querySelectorAll('[data-e2e="ad-badge"],[class*="AdBadge"],[class*="Sponsored"]').forEach(badge => {
                const card = badge.closest('[data-e2e="recommend-list-item-container"],article,div[class*="DivItemContainer"]');
                if (card && card.style.display !== 'none') {
                    card.querySelectorAll('video').forEach(v => { try { v.pause(); } catch(e){} });
                    card.style.display = 'none';
                }
            });
        };
        const obs = new MutationObserver(cleanDom);
        if (document.body) obs.observe(document.body, { childList: true, subtree: true });
        cleanDom();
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
