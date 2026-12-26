package io.github.huangqia123.termuxaiharness;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.content.ClipData;
import android.webkit.JavascriptInterface;
import android.webkit.ValueCallback;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebChromeClient;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;

import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URL;
import java.net.URLEncoder;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class MainActivity extends Activity {

    private static final String UA =
            "Mozilla/5.0 (Linux; Android 13) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Mobile Safari/537.36";
    private static final int MAX_TEXT = 3500;
    private static final String DEFAULT_MIRRORCAST_PKG = "com.huangqia.screencast";

    private WebView web;
    private android.webkit.ValueCallback<Uri[]> filePathCallback;
    private static final int REQ_FILE = 1024;
    private static final int REQ_MODEL = 1025;
    private static final int REQ_MODEL2 = 1031;
    private static final int REQ_MODEL3 = 1032;
    private boolean waitingModel = false;
    private EngineManager engine;
    private DeviceBridge device;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        WebView.setWebContentsDebuggingEnabled(true);

        engine = new EngineManager(this);
        new Thread(new Runnable() {
            @Override
            public void run() {
                if (engine.installIfNeeded()) engine.startIfModel();
            }
        }).start();

        web = new WebView(this);
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setAllowFileAccess(true);
        s.setAllowFileAccessFromFileURLs(true);
        s.setAllowUniversalAccessFromFileURLs(true);
        s.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);
        s.setUserAgentString(UA);
        web.addJavascriptInterface(new Bridge(), "AndroidApi");
        web.setWebViewClient(new WebViewClient());
        web.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onShowFileChooser(WebView view, android.webkit.ValueCallback<Uri[]> cb,
                                             FileChooserParams params) {
                if (filePathCallback != null) {
                    filePathCallback.onReceiveValue(null);
                }
                filePathCallback = cb;
                try {
                    startActivityForResult(params.createIntent(), REQ_FILE);
                } catch (Exception e) {
                    filePathCallback = null;
                    return false;
                }
                return true;
            }
        });
        web.loadUrl("file:///android_asset/index.html");
        setContentView(web);
    }

    private String uriFrom(Intent data) {
        if (data == null) return null;
        Uri u = data.getData();
        if (u != null) return u.toString();
        ClipData c = data.getClipData();
        if (c != null && c.getItemCount() > 0 && c.getItemAt(0).getUri() != null) {
            return c.getItemAt(0).getUri().toString();
        }
        return null;
    }

    private void jsCall(String fn, String jsonArg) {
        if (web == null) return;
        web.evaluateJavascript("window." + fn + "&&window." + fn + "(" + jsonArg + ")", null);
    }

    private void jsProgress(int pct) {
        if (web == null) return;
        web.evaluateJavascript("window.__onModelProgress&&window.__onModelProgress(" + pct + ")", null);
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        if (requestCode == REQ_MODEL3) {
            String us = uriFrom(data);
            if (resultCode == RESULT_OK && us != null) {
                try {
                    getContentResolver().takePersistableUriPermission(
                            Uri.parse(us), Intent.FLAG_GRANT_READ_URI_PERMISSION);
                } catch (Exception ignored) {
                }
                jsCall("__onModelUri", "{\"uri\":\"" + us.replace("\\", "\\\\").replace("\"", "\\\"") + "\"}");
            } else {
                jsCall("__onModelUri", "{\"error\":\"" + (us == null ? "没拿到文件路径（选择器没返回 uri）" : "已取消") + "\"}");
            }
            return;
        }
        if (requestCode == REQ_MODEL) {
            waitingModel = false;
            if (resultCode == RESULT_OK && data != null && data.getData() != null) {
                final Uri uri = data.getData();
                try {
                    getContentResolver().takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION);
                } catch (Exception ignored) {
                }
                new Thread(new Runnable() {
                    @Override
                    public void run() {
                        final String json = engine.importModel(uri);
                        runOnUiThread(new Runnable() {
                            @Override
                            public void run() {
                                jsModelResult(json);
                            }
                        });
                    }
                }).start();
            } else {
                jsModelResult("null");
            }
            return;
        }
        if (requestCode == REQ_FILE) {
            Uri[] results = null;
            if (resultCode == RESULT_OK && data != null) {
                if (data.getData() != null) {
                    results = new Uri[]{data.getData()};
                } else if (data.getClipData() != null) {
                    ClipData clip = data.getClipData();
                    results = new Uri[clip.getItemCount()];
                    for (int i = 0; i < clip.getItemCount(); i++) {
                        results[i] = clip.getItemAt(i).getUri();
                    }
                }
            }
            if (filePathCallback != null) {
                filePathCallback.onReceiveValue(results);
                filePathCallback = null;
            }
            return;
        }
        super.onActivityResult(requestCode, resultCode, data);
    }

    @Override
    public void onBackPressed() {
        if (web != null && web.canGoBack()) {
            web.goBack();
        } else {
            super.onBackPressed();
        }
    }

    @Override
    protected void onDestroy() {
        if (engine != null) engine.stop();
        super.onDestroy();
    }

    private void jsModelResult(String json) {
        if (web != null) {
            web.evaluateJavascript(
                    "window.__onModelPicked&&window.__onModelPicked(" + (json == null ? "null" : json) + ")",
                    null);
        }
    }

    private static String esc(String s) {
        if (s == null) return "";
        return s.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n").replace("\r", "");
    }

    private static String clip(String text) {
        if (text == null) return "";
        String t = text.replace("\r", "").replaceAll("[ \t]+", " ").replaceAll("\n{3,}", "\n\n").trim();
        return t.length() > MAX_TEXT ? t.substring(0, MAX_TEXT) : t;
    }

    public class Bridge {

        /* ---------------- 无线调试（内置 adb 客户端） ---------------- */

        private AdbRunner adbRunner;

        private AdbRunner adb() {
            if (adbRunner == null) adbRunner = new AdbRunner(MainActivity.this);
            return adbRunner;
        }

        private String adbPack(AdbRunner.Result r) {
            JSONObject o = new JSONObject();
            try {
                o.put("ok", r.ok);
                o.put("code", r.code);
                o.put("out", r.out == null ? "" : r.out);
                o.put("err", r.err == null ? "" : r.err);
            } catch (Exception ignored) {
            }
            return o.toString();
        }

        @JavascriptInterface
        public String adbInfo() {
            JSONObject o = new JSONObject();
            try {
                o.put("installed", adb().installed());
                o.put("bin", adb().binPath());
                o.put("libDir", getApplicationInfo().nativeLibraryDir);
                o.put("key", adb().keyFingerprint());
                o.put("ver", adb().installed() ? adb().version().out : "");
            } catch (Exception e) {
                try {
                    o.put("error", String.valueOf(e.getMessage()));
                } catch (Exception ignored) {
                }
            }
            return o.toString();
        }

        @JavascriptInterface
        public String localIp() {
            try {
                java.util.Enumeration<java.net.NetworkInterface> it =
                        java.net.NetworkInterface.getNetworkInterfaces();
                String fallback = "";
                while (it != null && it.hasMoreElements()) {
                    java.net.NetworkInterface ni = it.nextElement();
                    if (!ni.isUp() || ni.isLoopback()) continue;
                    String name = ni.getName() == null ? "" : ni.getName().toLowerCase();
                    if (!name.startsWith("wlan") && !name.startsWith("ap")) continue;
                    java.util.Enumeration<java.net.InetAddress> addrs = ni.getInetAddresses();
                    while (addrs.hasMoreElements()) {
                        java.net.InetAddress a = addrs.nextElement();
                        if (a instanceof java.net.Inet4Address && !a.isLoopbackAddress()) {
                            String ip = a.getHostAddress();
                            if (ip != null && ip.startsWith("192.168.")) return ip;
                            if (ip != null && fallback.isEmpty()) fallback = ip;
                        }
                    }
                }
                return fallback;
            } catch (Exception e) {
                return "";
            }
        }

        @JavascriptInterface
        public String adbDiag() {
            JSONObject o = new JSONObject();
            try {
                AdbRunner r = adb();
                o.put("installed", r.installed());
                o.put("bin", r.binPath());
                o.put("libDir", getApplicationInfo().nativeLibraryDir);
                java.io.File bin = new java.io.File(r.binPath());
                o.put("binSize", bin.isFile() ? bin.length() : -1);
                java.io.File[] libs = new java.io.File(getApplicationInfo().nativeLibraryDir).listFiles();
                o.put("libCount", libs == null ? -1 : libs.length);
                o.put("key", r.keyFingerprint());
                AdbRunner.Result v = r.version();
                o.put("ok", v.ok);
                o.put("code", v.code);
                o.put("raw", ((v.out == null ? "" : v.out) + " " + (v.err == null ? "" : v.err)).trim());
            } catch (Exception e) {
                try {
                    o.put("error", String.valueOf(e.getMessage()));
                } catch (Exception ignored) {
                }
            }
            return o.toString();
        }

        @JavascriptInterface
        public String adbPair(String hostPort, String code) {
            return adbPack(adb().pair(hostPort, code));
        }

        @JavascriptInterface
        public String adbConnect(String hostPort) {
            return adbPack(adb().connect(hostPort));
        }

        @JavascriptInterface
        public String adbDisconnect(String hostPort) {
            return adbPack(adb().disconnect(hostPort));
        }

        @JavascriptInterface
        public String adbDevices() {
            return adbPack(adb().devices());
        }

        @JavascriptInterface
        public String adbKill() {
            return adbPack(adb().killServer());
        }

        @JavascriptInterface
        public String adbShell(String serial, String cmd) {
            return adbPack(adb().shell(serial, cmd));
        }

        @JavascriptInterface
        public void openExternal(String url) {
            try {
                Intent i = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
                i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                startActivity(i);
            } catch (Exception ignored) {
            }
        }

        /* ---------------- 镜屏 (MirrorCast) 联动 ---------------- */

        private String mirrorcastPkg(String pkg) {
            return (pkg == null || pkg.trim().isEmpty()) ? DEFAULT_MIRRORCAST_PKG : pkg.trim();
        }

        @JavascriptInterface
        public String mirrorcastStatus(String pkg) {
            String p = mirrorcastPkg(pkg);
            try {
                android.content.pm.PackageManager pm = getPackageManager();
                android.content.pm.PackageInfo pi = pm.getPackageInfo(p, 0);
                Intent launch = pm.getLaunchIntentForPackage(p);
                JSONObject o = new JSONObject();
                o.put("installed", true);
                o.put("package", p);
                o.put("version", pi.versionName == null ? "" : pi.versionName);
                o.put("launchable", launch != null);
                return o.toString();
            } catch (Exception e) {
                JSONObject o = new JSONObject();
                try {
                    o.put("installed", false);
                    o.put("package", p);
                    o.put("error", "not_installed");
                } catch (Exception ignored) {
                }
                return o.toString();
            }
        }

        /** 打开自家镜屏；autoRemote=true 时附带 auto_remote=true（镜屏 2.12.2+ 支持）。 */
        @JavascriptInterface
        public String openMirrorCast(String pkg, boolean autoRemote) {
            String p = mirrorcastPkg(pkg);
            try {
                Intent launch = getPackageManager().getLaunchIntentForPackage(p);
                if (launch == null) {
                    JSONObject o = new JSONObject();
                    o.put("ok", false);
                    o.put("error", "not_installed");
                    o.put("package", p);
                    return o.toString();
                }
                launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED);
                if (autoRemote) launch.putExtra("auto_remote", true);
                final Intent finalLaunch = launch;
                final String[] err = new String[]{null};
                final CountDownLatch latch = new CountDownLatch(1);
                runOnUiThread(new Runnable() {
                    @Override
                    public void run() {
                        try {
                            startActivity(finalLaunch);
                        } catch (Exception e) {
                            err[0] = String.valueOf(e.getMessage());
                        } finally {
                            latch.countDown();
                        }
                    }
                });
                try {
                    latch.await(2, TimeUnit.SECONDS);
                } catch (InterruptedException ignored) {
                }
                JSONObject o = new JSONObject();
                if (err[0] != null) {
                    o.put("ok", false);
                    o.put("error", err[0]);
                } else {
                    o.put("ok", true);
                    o.put("package", p);
                    o.put("auto_remote", autoRemote);
                }
                return o.toString();
            } catch (Exception e) {
                JSONObject o = new JSONObject();
                try {
                    o.put("ok", false);
                    o.put("error", String.valueOf(e.getMessage()));
                    o.put("package", p);
                } catch (Exception ignored) {
                }
                return o.toString();
            }
        }

        @JavascriptInterface
        public String readUrl(String url) {
            final String[] box = new String[]{"{\"url\":\"" + esc(url) + "\",\"error\":\"页面加载超时\"}"};
            final CountDownLatch latch = new CountDownLatch(1);

            runOnUiThread(new Runnable() {
                @Override
                public void run() {
                    final WebView v = new WebView(MainActivity.this);
                    WebSettings ws = v.getSettings();
                    ws.setJavaScriptEnabled(true);
                    ws.setDomStorageEnabled(true);
                    ws.setUserAgentString(UA);
                    ws.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);

                    v.setWebViewClient(new WebViewClient() {
                        @Override
                        public void onPageFinished(WebView view, String u) {
                            view.evaluateJavascript(
                                    "(function(){try{return JSON.stringify({t:document.title||'',x:(document.body&&(document.body.innerText||document.body.textContent))||''})}catch(e){return '{}'}})()",
                                    new ValueCallback<String>() {
                                        @Override
                                        public void onReceiveValue(String value) {
                                            try {
                                                String inner = new JSONObject("{\"v\":" + value + "}").getString("v");
                                                JSONObject o = new JSONObject(inner);
                                                String text = clip(o.optString("x", ""));
                                                JSONObject out = new JSONObject();
                                                out.put("url", u);
                                                out.put("title", o.optString("t", ""));
                                                out.put("text", text);
                                                out.put("chars", text.length());
                                                box[0] = out.toString();
                                            } catch (Exception e) {
                                                box[0] = "{\"url\":\"" + esc(u) + "\",\"error\":\"解析页面失败\"}";
                                            }
                                            latch.countDown();
                                        }
                                    });
                        }

                        @Override
                        public void onReceivedError(WebView view, WebResourceRequest req, WebResourceError err) {
                            if (req != null && req.isForMainFrame()) {
                                box[0] = "{\"url\":\"" + esc(url) + "\",\"error\":\"" + esc(String.valueOf(err.getDescription())) + "\"}";
                                latch.countDown();
                            }
                        }
                    });

                    try {
                        v.loadUrl(url);
                    } catch (Exception e) {
                        box[0] = "{\"url\":\"" + esc(url) + "\",\"error\":\"打不开这个网址\"}";
                        latch.countDown();
                    }
                }
            });

            try {
                latch.await(28, TimeUnit.SECONDS);
            } catch (InterruptedException ignored) {
            }
            return box[0];
        }

        @JavascriptInterface
        public String webSearch(String query) {
            try {
                String html = http("https://html.duckduckgo.com/html/?q=" + URLEncoder.encode(query, "UTF-8"));
                Pattern linkRe = Pattern.compile("<a[^>]+class=\"result__a\"[^>]+href=\"([^\"]+)\"[^>]*>(.*?)</a>");
                Matcher m = linkRe.matcher(html);
                StringBuilder sb = new StringBuilder("[");
                int n = 0;
                while (m.find() && n < 5) {
                    String href = m.group(1);
                    Matcher uddg = Pattern.compile("uddg=([^&]+)").matcher(href);
                    if (uddg.find()) {
                        try {
                            href = java.net.URLDecoder.decode(uddg.group(1), "UTF-8");
                        } catch (Exception ignored) {
                        }
                    }
                    if (href.startsWith("//")) href = "https:" + href;
                    if (!href.startsWith("http")) continue;
                    String title = m.group(2).replaceAll("<[^>]+>", "");
                    if (n > 0) sb.append(",");
                    sb.append("{\"title\":\"").append(esc(title)).append("\",\"url\":\"").append(esc(href))
                            .append("\",\"snippet\":\"\"}");
                    n++;
                }
                sb.append("]");
                return sb.toString();
            } catch (Exception e) {
                return "[]";
            }
        }

        private String http(String url) throws Exception {
            HttpURLConnection conn = (HttpURLConnection) new URL(url).openConnection();
            conn.setConnectTimeout(8000);
            conn.setReadTimeout(8000);
            conn.setRequestProperty("User-Agent", UA);
            BufferedReader br = new BufferedReader(new InputStreamReader(conn.getInputStream(), "UTF-8"));
            StringBuilder sb = new StringBuilder();
            String line;
            while ((line = br.readLine()) != null) sb.append(line).append("\n");
            br.close();
            return sb.toString();
        }

        @JavascriptInterface
        public String engineStatus() {
            try {
                return engine.statusJson();
            } catch (Exception e) {
                return "{\"installed\":false,\"running\":false,\"port\":8080,\"model\":\"\"}";
            }
        }

        /** v1.7.1 修：只负责选文件，选中后把 uri 回给前端 */
        @JavascriptInterface
        public void pickGguf() {
            runOnUiThread(new Runnable() {
                @Override
                public void run() {
                    Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                    i.addCategory(Intent.CATEGORY_OPENABLE);
                    i.setType("*/*");
                    i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION
                            | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
                    try {
                        startActivityForResult(i, REQ_MODEL3);
                    } catch (Exception e) {
                        jsCall("__onModelUri", "{\"error\":\"打不开系统文件选择器："
                                + String.valueOf(e.getMessage()).replace("\"", "'") + "\"}");
                    }
                }
            });
        }

        /** 拿到 uri 之后才真正开始复制，进度通过 __onModelProgress 推 */
        @JavascriptInterface
        public void importGguf(String uriString) {
            try {
                final Uri uri = Uri.parse(uriString);
                new Thread(new Runnable() {
                    @Override
                    public void run() {
                        final String json = engine.importModel(uri, new EngineManager.Progress() {
                            @Override
                            public void onProgress(int percent) {
                                runOnUiThread(new Runnable() {
                                    @Override
                                    public void run() { jsProgress(percent); }
                                });
                            }
                        });
                        runOnUiThread(new Runnable() {
                            @Override
                            public void run() {
                                jsProgress(100);
                                jsCall("__onModelImported", json);
                            }
                        });
                    }
                }).start();
            } catch (Exception e) {
                jsCall("__onModelImported", "{\"error\":\""
                        + String.valueOf(e.getMessage()).replace("\"", "'") + "\"}");
            }
        }

        /** 旧接口保留 */
        @JavascriptInterface
        public void importModelWithProgress() {
            runOnUiThread(new Runnable() {
                @Override
                public void run() {
                    Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                    i.addCategory(Intent.CATEGORY_OPENABLE);
                    i.setType("*/*");
                    i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION
                            | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
                    try {
                        startActivityForResult(i, REQ_MODEL2);
                    } catch (Exception e) {
                        jsModelResult("{\"error\":\"打不开系统文件选择器\"}");
                    }
                }
            });
        }

        /**
         * WebView 里 fetch 到 http://127.0.0.1 会被 WebView 的网络策略/CORS 拦掉（页面是 file:// origin），
         * 所以 HTTP 统一由 Java 侧发起，结果用 evaluateJavascript 回灌。
         */
        @JavascriptInterface
        public void httpRequest(final String reqId, final String path, final String body) {
            new Thread(new Runnable() {
                @Override
                public void run() {
                    String out;
                    try {
                        HttpURLConnection c = (HttpURLConnection) new URL("http://127.0.0.1:" + EngineManager.PORT + path).openConnection();
                        c.setConnectTimeout(3000);
                        c.setReadTimeout(180000);
                        c.setRequestProperty("Accept", "application/json");
                        if (body != null) {
                            c.setRequestMethod("POST");
                            c.setDoOutput(true);
                            c.setRequestProperty("Content-Type", "application/json");
                            java.io.OutputStream os = c.getOutputStream();
                            os.write(body.getBytes("UTF-8"));
                            os.close();
                        }
                        int code = c.getResponseCode();
                        java.io.InputStream is = code >= 400 ? c.getErrorStream() : c.getInputStream();
                        StringBuilder sb = new StringBuilder();
                        if (is != null) {
                            BufferedReader br = new BufferedReader(new InputStreamReader(is, "UTF-8"));
                            String line;
                            while ((line = br.readLine()) != null) sb.append(line);
                            br.close();
                        }
                        c.disconnect();
                        out = "{\"status\":" + code + ",\"body\":" + JSONObject.quote(sb.toString()) + "}";
                    } catch (Exception e) {
                        out = "{\"error\":" + JSONObject.quote(e.toString()) + "}";
                    }
                    final String r = out;
                    runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            web.evaluateJavascript("window.__onHttpResult(" + JSONObject.quote(reqId) + "," + r + ")", null);
                        }
                    });
                }
            }).start();
        }

        @JavascriptInterface
        public String modelInfo() {
            return engine.modelInfoJson();
        }

        @JavascriptInterface
        public String engineLog() {
            return engine.recentLog();
        }

        @JavascriptInterface
        public void engineStartOptions(int ctxSize, int ngl, int threads) {
            new Thread(new Runnable() {
                @Override
                public void run() {
                    engine.stop();
                    try { Thread.sleep(600); } catch (InterruptedException ignored) { }
                    engine.startWithOptions(ctxSize, ngl, threads);
                }
            }).start();
        }

        @JavascriptInterface
        public void pickModel() {
            waitingModel = true;
            runOnUiThread(new Runnable() {
                @Override
                public void run() {
                    Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                    i.addCategory(Intent.CATEGORY_OPENABLE);
                    i.setType("*/*");
                    i.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION
                            | Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION);
                    try {
                        startActivityForResult(i, REQ_MODEL);
                    } catch (Exception e) {
                        waitingModel = false;
                        jsModelResult("{\"error\":\"打不开系统文件选择器\"}");
                    }
                }
            });
        }

        @JavascriptInterface
        public void engineStart() {
            new Thread(new Runnable() {
                @Override
                public void run() {
                    engine.startIfModel();
                }
            }).start();
        }

        /* ------------------------------------------------ v1.7.0 设备控制 */

        private DeviceBridge dev() {
            if (device == null) device = new DeviceBridge(MainActivity.this);
            return device;
        }

        @JavascriptInterface
        public String deviceStatus() {
            try {
                return dev().status().toString();
            } catch (Exception e) {
                return "{\"backend\":\"none\",\"error\":\"" + esc(e.getMessage()) + "\"}";
            }
        }

        @JavascriptInterface
        public String deviceExec(String cmd) {
            try {
                return dev().exec(cmd).toString();
            } catch (Exception e) {
                return "{\"error\":\"" + esc(e.getMessage()) + "\",\"code\":-1}";
            }
        }

        @JavascriptInterface
        public void deviceRequestShizuku(int code) {
            DeviceBridge.requestShizukuPermission(code);
        }

        @JavascriptInterface
        public String deviceShot() {
            try {
                return dev().shot();
            } catch (Exception e) {
                return "";
            }
        }
    }
}
