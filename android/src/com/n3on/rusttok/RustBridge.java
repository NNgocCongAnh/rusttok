package com.n3on.rusttok;

public final class RustBridge {
    static { System.loadLibrary("rusttok"); }
    public static native boolean shouldBlockUrl(String url);
    public static native boolean isAllowedNavigation(String url);
    public static native long getBlockedCount();
    public static native String getHomeUrl();
    public static native String getUserAgent();
    public static native String getUpdateApiUrl();
    public static native String parseUpdatePayload(String json, String currentVersion);
    public static native String getInjectJs();
}
