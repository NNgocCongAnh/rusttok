# RustTok

Ultra-lightweight Rust + Android WebView TikTok client (~220 KB APK) built for low-RAM `armeabi-v7a` devices (e.g. Redmi A2+).

## Features
- Native Rust JNI layer (`librusttok.so`) blocking telemetry/ad domains before WebView opens a socket
- Direct `tiktok.com` WebView session & cookie persistence (full login support)
- Automatic video pause + cache trim on background/memory trim
- Built-in GitHub Releases auto-updater (`releases/latest` -> `PackageInstaller`)

## Quick Update Workflow
1. Edit code (e.g. `rust/src/lib.rs` or `android/src/com/n3on/rusttok/MainActivity.java`)
2. Bump `android:versionCode` and `android:versionName` in `android/AndroidManifest.xml`
3. `git push` to `main` — GitHub Actions builds `rusttok.apk` and publishes the release; the app prompts to update on next launch.
