package com.n3on.rusttok;

import android.app.*;
import android.content.*;
import android.content.pm.*;
import android.graphics.Color;
import android.net.Uri;
import android.os.*;
import android.view.*;
import android.webkit.*;
import android.widget.Toast;
import java.io.*;
import java.net.HttpURLConnection;
import java.net.URL;

public class MainActivity extends Activity {
    private static final int FILE_REQ = 1001;
    private static final String ACTION_INSTALL = "com.n3on.rusttok.INSTALL_COMPLETE";
    private WebView webView;
    private ValueCallback<Uri[]> fileCb;

    private final BroadcastReceiver installRx = new BroadcastReceiver() {
        @Override public void onReceive(Context ctx, Intent i) {
            int st = i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
            if (st == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                Intent c = i.getParcelableExtra(Intent.EXTRA_INTENT);
                if (c != null) { c.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK); startActivity(c); }
            } else if (st == PackageInstaller.STATUS_SUCCESS) {
                Toast.makeText(ctx, "Cap nhat RustTok thanh cong", Toast.LENGTH_SHORT).show();
            } else if (st != PackageInstaller.STATUS_FAILURE_ABORTED) {
                Toast.makeText(ctx, "Loi cap nhat: " + st, Toast.LENGTH_LONG).show();
            }
        }
    };

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        if (Build.VERSION.SDK_INT >= 33) {
            registerReceiver(installRx, new IntentFilter(ACTION_INSTALL), Context.RECEIVER_NOT_EXPORTED);
        } else {
            registerReceiver(installRx, new IntentFilter(ACTION_INSTALL));
        }

        webView = new WebView(this);
        webView.setBackgroundColor(Color.BLACK);
        setContentView(webView);
        CookieManager.getInstance().setAcceptCookie(true);
        CookieManager.getInstance().setAcceptThirdPartyCookies(webView, true);
        setupSettings(webView.getSettings());

        webView.setWebViewClient(new WebViewClient() {
            @Override public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest r) {
                Uri u = r.getUrl();
                if (u != null && RustBridge.shouldBlockUrl(u.toString())) {
                    return new WebResourceResponse("text/plain", "utf-8", new ByteArrayInputStream(new byte[0]));
                }
                return super.shouldInterceptRequest(v, r);
            }
            @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest r) {
                Uri u = r.getUrl();
                return u != null && !RustBridge.isAllowedNavigation(u.toString());
            }
            @Override public void onPageFinished(WebView v, String url) {
                CookieManager.getInstance().flush();
                v.evaluateJavascript(RustBridge.getInjectJs(), null);
            }
        });

        webView.setWebChromeClient(new WebChromeClient() {
            @Override public boolean onCreateWindow(WebView v, boolean d, boolean g, Message msg) {
                WebView pop = new WebView(MainActivity.this);
                pop.setBackgroundColor(Color.BLACK);
                CookieManager.getInstance().setAcceptThirdPartyCookies(pop, true);
                setupSettings(pop.getSettings());
                Dialog dlg = new Dialog(MainActivity.this, android.R.style.Theme_Black_NoTitleBar_Fullscreen);
                dlg.setContentView(pop, new ViewGroup.LayoutParams(-1, -1));
                pop.setWebViewClient(new WebViewClient() {
                    @Override public boolean shouldOverrideUrlLoading(WebView w, WebResourceRequest r) {
                        Uri u = r.getUrl();
                        if (u == null) return false;
                        String s = u.toString();
                        if (!RustBridge.isAllowedNavigation(s)) return true;
                        if (s.startsWith("https://www.tiktok.com/") && (s.contains("code=") || s.contains("/foryou"))) {
                            CookieManager.getInstance().flush();
                            if (dlg.isShowing()) dlg.dismiss();
                            webView.loadUrl(s);
                            return true;
                        }
                        return false;
                    }
                    @Override public void onPageFinished(WebView w, String url) {
                        CookieManager.getInstance().flush();
                    }
                });
                pop.setWebChromeClient(new WebChromeClient() {
                    @Override public void onCloseWindow(WebView w) {
                        CookieManager.getInstance().flush();
                        if (dlg.isShowing()) dlg.dismiss();
                        w.destroy();
                        webView.postDelayed(() -> {
                            String cur = webView.getUrl();
                            if (cur != null && cur.contains("/login")) webView.reload();
                        }, 500);
                    }
                });
                dlg.setOnDismissListener(x -> pop.destroy());
                dlg.show();
                ((WebView.WebViewTransport) msg.obj).setWebView(pop);
                msg.sendToTarget();
                return true;
            }
            @Override public boolean onShowFileChooser(WebView v, ValueCallback<Uri[]> cb, FileChooserParams p) {
                if (fileCb != null) fileCb.onReceiveValue(null);
                fileCb = cb;
                try { startActivityForResult(p.createIntent(), FILE_REQ); return true; }
                catch (Exception e) { fileCb = null; return false; }
            }
        });

        webView.loadUrl(RustBridge.getHomeUrl());
        checkUpdatesAsync();
    }

    private void setupSettings(WebSettings s) {
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setDatabaseEnabled(true);
        s.setMediaPlaybackRequiresUserGesture(false);
        s.setUseWideViewPort(true);
        s.setLoadWithOverviewMode(true);
        s.setSupportMultipleWindows(true);
        s.setJavaScriptCanOpenWindowsAutomatically(true);
        s.setMixedContentMode(WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE);
        s.setUserAgentString(RustBridge.getUserAgent());
    }

    private void checkUpdatesAsync() {
        new Thread(() -> {
            try {
                HttpURLConnection c = (HttpURLConnection) new URL(RustBridge.getUpdateApiUrl()).openConnection();
                c.setRequestProperty("Accept", "application/vnd.github+json");
                c.setRequestProperty("User-Agent", "RustTok-Updater");
                c.setConnectTimeout(6000); c.setReadTimeout(6000);
                if (c.getResponseCode() != 200) return;
                StringBuilder sb = new StringBuilder();
                try (BufferedReader br = new BufferedReader(new InputStreamReader(c.getInputStream()))) {
                    String l; while ((l = br.readLine()) != null) sb.append(l);
                }
                String cur = getPackageManager().getPackageInfo(getPackageName(), 0).versionName;
                String parsed = RustBridge.parseUpdatePayload(sb.toString(), cur != null ? cur : "0.0.0");
                if (parsed == null || !parsed.contains("|")) return;
                String[] parts = parsed.split("\\|", 2);
                runOnUiThread(() -> {
                    if (!isFinishing()) new AlertDialog.Builder(this)
                        .setTitle("Cap nhat RustTok")
                        .setMessage("Co ban moi v" + parts[0] + " (hien tai v" + cur + "). Cai dat ngay?")
                        .setPositiveButton("Cap nhat", (d, w) -> downloadAndInstall(parts[1]))
                        .setNegativeButton("De sau", null).show();
                });
            } catch (Exception ignored) {}
        }).start();
    }

    private void downloadAndInstall(String apkUrl) {
        Toast.makeText(this, "Dang tai ban cap nhat...", Toast.LENGTH_SHORT).show();
        new Thread(() -> {
            try {
                HttpURLConnection c = (HttpURLConnection) new URL(apkUrl).openConnection();
                c.setInstanceFollowRedirects(true);
                c.setConnectTimeout(10000); c.setReadTimeout(30000);
                if (c.getResponseCode() != 200) return;
                PackageInstaller inst = getPackageManager().getPackageInstaller();
                int sid = inst.createSession(new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL));
                try (PackageInstaller.Session sess = inst.openSession(sid)) {
                    try (InputStream in = c.getInputStream(); OutputStream out = sess.openWrite("rusttok.apk", 0, -1)) {
                        byte[] buf = new byte[16384]; int n;
                        while ((n = in.read(buf)) != -1) out.write(buf, 0, n);
                        sess.fsync(out);
                    }
                    Intent i = new Intent(ACTION_INSTALL).setPackage(getPackageName());
                    int fl = Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_MUTABLE : PendingIntent.FLAG_UPDATE_CURRENT;
                    sess.commit(PendingIntent.getBroadcast(this, sid, i, fl).getIntentSender());
                }
            } catch (Exception e) {
                runOnUiThread(() -> Toast.makeText(this, "Loi tai cap nhat: " + e.getMessage(), Toast.LENGTH_LONG).show());
            }
        }).start();
    }

    @Override protected void onActivityResult(int req, int res, Intent d) {
        if (req == FILE_REQ && fileCb != null) { fileCb.onReceiveValue(WebChromeClient.FileChooserParams.parseResult(res, d)); fileCb = null; return; }
        super.onActivityResult(req, res, d);
    }
    @Override protected void onResume() { super.onResume(); if (webView != null) { webView.onResume(); webView.resumeTimers(); } }
    @Override protected void onPause() { CookieManager.getInstance().flush(); if (webView != null) { webView.onPause(); webView.pauseTimers(); } super.onPause(); }
    @Override public void onTrimMemory(int l) { super.onTrimMemory(l); if (l >= TRIM_MEMORY_UI_HIDDEN && webView != null) webView.clearCache(false); }
    @Override public boolean onKeyDown(int k, KeyEvent e) { if (k == KeyEvent.KEYCODE_BACK && webView != null && webView.canGoBack()) { webView.goBack(); return true; } return super.onKeyDown(k, e); }
    @Override protected void onDestroy() { try { unregisterReceiver(installRx); } catch (Exception ignored) {} if (webView != null) webView.destroy(); super.onDestroy(); }
}
