package io.github.huangqia123.termuxaiharness;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.PackageManager;
import android.os.Build;
import android.app.PendingIntent;
import android.os.Bundle;
import android.util.Base64;

import org.json.JSONObject;

import rikka.shizuku.Shizuku;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;

/**
 * v1.7.0 设备控制桥。
 *
 * 两条获得 shell 权限的路：
 *   1) root：su -c "命令"
 *   2) Shizuku：借 Termux 的 RUN_COMMAND 去跑 rish -c "命令"
 *      （Shizuku 只给 Termux 授权，App 自己没有 binder，所以必须借道 Termux）
 *
 * 硬拦截：不管走哪条路，危险命令在 Java 层就直接拒绝，前端确认按钮只管"执行/不执行"，
 * 不负责安全，避免提示词注入让模型绕过 UI 确认。
 */
public class DeviceBridge {

    public static final String ACTION_RESULT = "io.github.huangqia123.tah.DEV_RESULT";
    private static final String TERMUX_PKG = "com.termux";
    private static final String RISH = "/data/data/com.termux/files/usr/bin/rish";

    /** 允许的命令前缀（白名单）。注意：只做"起手动作"，后续参数不再校验。 */
    private static final String[] ALLOW = {
            "input", "am ", "cmd ", "dumpsys", "wm ", "pm list", "settings", "screencap",
            "getprop", "ls ", "cat /proc", "cat /sys", "echo", "id", "whoami", "date",
            "df ", "free", "ps ", "pidof", "top -n 1", "uptime", "uname", "svc ",
            "monkey", "uiautomator", "md5sum", "stat ", "du ", "find /sdcard", "list "
    };

    /** 一票否决。 */
    private static final Pattern[] DENY = {
            Pattern.compile("rm\\s+-[rR]", Pattern.CASE_INSENSITIVE),
            Pattern.compile("rm\\s+-f", Pattern.CASE_INSENSITIVE),
            Pattern.compile("mkfs", Pattern.CASE_INSENSITIVE),
            Pattern.compile("dd\\s+", Pattern.CASE_INSENSITIVE),
            Pattern.compile("reboot", Pattern.CASE_INSENSITIVE),
            Pattern.compile("shutdown", Pattern.CASE_INSENSITIVE),
            Pattern.compile("(pm|cmd)\\s+(uninstall|disable|clear)", Pattern.CASE_INSENSITIVE),
            Pattern.compile("factory", Pattern.CASE_INSENSITIVE),
            Pattern.compile("chmod\\s+-R\\s+777", Pattern.CASE_INSENSITIVE),
            Pattern.compile(">\\s*/system", Pattern.CASE_INSENSITIVE),
            Pattern.compile("mksh|shutdown|halt", Pattern.CASE_INSENSITIVE),
            Pattern.compile("(/|\\|\\||&&)?\\s*su\\s+-c\\s+.*\\b(rm|reboot)\\b", Pattern.CASE_INSENSITIVE),
            Pattern.compile("setprop\\s+persist", Pattern.CASE_INSENSITIVE)
    };

    private final Context ctx;
    private volatile BroadcastReceiver resultReceiver;
    private volatile String lastOut = "";
    private volatile String lastErr = "";
    private volatile int lastCode = -1;
    private volatile CountDownLatch latch;

    public DeviceBridge(Context ctx) {
        this.ctx = ctx.getApplicationContext();
    }

    /* ------------------------------------------------------------ 能力探测 */

    public JSONObject status() {
        JSONObject o = new JSONObject();
        try {
            o.put("android", Build.VERSION.RELEASE + " (API " + Build.VERSION.SDK_INT + ")");
            o.put("device", Build.MANUFACTURER + " " + Build.MODEL);
            boolean sz = shizukuReady();
            o.put("root", hasRoot());
            o.put("shizuku", sz);
            o.put("shizukuBinder", shizukuBinder());
            o.put("termux", hasTermux());
            o.put("rish", hasTermux());
            String backend = sz ? "shizuku" : (hasRoot() ? "root" : (hasTermux() ? "shizuku-rish" : "none"));
            o.put("backend", backend);
        } catch (Exception e) {
            // 忽略
        }
        return o;
    }

    private boolean hasTermux() {
        try {
            ctx.getPackageManager().getPackageInfo(TERMUX_PKG, 0);
            return true;
        } catch (PackageManager.NameNotFoundException e) {
            return false;
        }
    }

    private boolean hasRoot() {
        String out = rawExec(new String[]{"su", "-c", "id"}, 2500);
        return out != null && out.contains("uid=0");
    }

    /* ------------------------------------------------------------ 执行命令 */

    public JSONObject exec(String cmd) {
        JSONObject o = new JSONObject();
        String trim = (cmd == null ? "" : cmd).trim();
        if (trim.isEmpty()) {
            return err(o, "命令为空");
        }
        String verdict = guard(trim);
        if (verdict != null) {
            return err(o, "拒绝执行：" + verdict);
        }

        long t0 = System.currentTimeMillis();

        if (shizukuReady()) {
            String out = shizukuExec(trim, 12000);
            try {
                if (out == null) return err(o, "Shizuku 通道执行超时");
                o.put("backend", "shizuku");
                o.put("out", out);
                o.put("code", 0);
                o.put("ms", System.currentTimeMillis() - t0);
                return o;
            } catch (Exception e) { return err(o, e.getMessage()); }
        }

        if (hasRoot()) {
            String out = rawExec(new String[]{"su", "-c", trim}, 12000);
            if (out == null) return err(o, "root 执行超时或失败");
            try {
                o.put("backend", "root");
                o.put("out", out);
                o.put("code", 0);
                o.put("ms", System.currentTimeMillis() - t0);
                return o;
            } catch (Exception e) { return err(o, e.getMessage()); }
        }

        if (hasTermux()) {
            String out = execViaRish(trim, 15000);
            try {
                if (out == null) return err(o, "Shizuku 通道没回结果：确认 Termux 已装、Shizuku 里已授权 Termux、并在 ~/.termux/termux.properties 里打开 allow-external-apps=true");
                o.put("backend", "shizuku");
                o.put("out", out);
                o.put("code", lastCode);
                o.put("ms", System.currentTimeMillis() - t0);
                return o;
            } catch (Exception e) { return err(o, e.getMessage()); }
        }

        return err(o, "没有可用权限：手机未 root，也没装 Termux（Shizuku 需要 Termux 作为执行载体）");
    }

    /* ------------------------------------------------------- Shizuku 通道 */

    public static boolean shizukuBinder() {
        try { return Shizuku.pingBinder(); } catch (Throwable t) { return false; }
    }

    public static boolean shizukuReady() {
        try {
            return Shizuku.pingBinder() && Shizuku.checkSelfPermission() == PackageManager.PERMISSION_GRANTED;
        } catch (Throwable t) { return false; }
    }

    public static void requestShizukuPermission(int code) {
        try { Shizuku.requestPermission(code); } catch (Throwable t) { /* 交给前端提示 */ }
    }

    /** 用 Shizuku 的 shell 身份跑命令，读干净 stdout+stderr。 */
    private String shizukuExec(String cmd, int timeoutMs) {
        Process p = null;
        try {
            p = Shizuku.newProcess(new String[]{"sh", "-c", cmd}, null, null);
            final Process proc = p;
            final ByteArrayOutputStream bos = new ByteArrayOutputStream();
            final Thread t = new Thread(new Runnable() {
                public void run() {
                    try {
                        InputStream in = proc.getInputStream();
                        byte[] buf = new byte[4096];
                        int n;
                        while ((n = in.read(buf)) > 0) bos.write(buf, 0, n);
                    } catch (Exception ignored) { }
                }
            });
            t.start();
            if (!p.waitFor(timeoutMs, TimeUnit.MILLISECONDS)) {
                try { p.destroy(); } catch (Exception ignored) { }
                return null;
            }
            t.join(1000);
            return new String(bos.toByteArray(), "UTF-8");
        } catch (Throwable e) {
            return null;
        } finally {
            if (p != null) try { p.destroy(); } catch (Exception ignored) { }
        }
    }

    /** 截图：Shizuku 通道直接把 screencap 的 PNG 从 stdout 读回来；万不得已退回 root。 */
    public String shot() {
        if (shizukuReady()) {
            byte[] bytes = shizukuBytes(new String[]{"sh", "-c", "screencap -p"}, 10000);
            if (bytes != null && bytes.length > 100) {
                return Base64.encodeToString(bytes, Base64.NO_WRAP);
            }
        }
        if (!hasRoot()) return "";
        String tmp = "/data/local/tmp/tah_shot.png";
        rawExec(new String[]{"su", "-c", "screencap -p " + tmp}, 8000);
        byte[] bytes = rawExecBytes(new String[]{"su", "-c", "cat " + tmp}, 8000);
        if (bytes == null || bytes.length == 0) return "";
        rawExec(new String[]{"su", "-c", "rm -f " + tmp}, 3000);
        return Base64.encodeToString(bytes, Base64.NO_WRAP);
    }

    /* ------------------------------------------------------------ 内部实现 */

    private String guard(String cmd) {
        for (Pattern p : DENY) {
            if (p.matcher(cmd).find()) return "命中危险命令规则 " + p.pattern();
        }
        boolean ok = false;
        for (String a : ALLOW) {
            if (cmd.equals(a.trim()) || cmd.startsWith(a)) { ok = true; break; }
        }
        if (!ok) return "不在白名单里（可用：input / am / dumpsys / wm / settings / screencap / getprop / ls / cat /proc …）";
        return null;
    }

    private JSONObject err(JSONObject o, String msg) {
        try {
            o.put("error", msg);
            o.put("code", -1);
        } catch (Exception e) { /* ignore */ }
        return o;
    }

    /** 跑一次进程，合并 stdout+stderr，2 秒超时。 */
    private String rawExec(String[] argv, int timeoutMs) {
        Process p = null;
        try {
            final Process proc = Runtime.getRuntime().exec(argv);
            p = proc;
            final ByteArrayOutputStream bos = new ByteArrayOutputStream();
            final Thread t = new Thread(new Runnable() {
                public void run() {
                    try {
                        InputStream in = proc.getInputStream();
                        byte[] buf = new byte[4096];
                        int n;
                        while ((n = in.read(buf)) > 0) bos.write(buf, 0, n);
                    } catch (Exception ignored) { }
                }
            });
            t.start();
            if (!p.waitFor(timeoutMs, TimeUnit.MILLISECONDS)) {
                p.destroy();
                return null;
            }
            t.join(1000);
            return new String(bos.toByteArray(), "UTF-8");
        } catch (Exception e) {
            return null;
        } finally {
            if (p != null) try { p.destroy(); } catch (Exception ignored) { }
        }
    }

    private byte[] rawExecBytes(String[] argv, int timeoutMs) {
        Process p = null;
        try {
            p = Runtime.getRuntime().exec(argv);
            ByteArrayOutputStream bos = new ByteArrayOutputStream();
            InputStream in = p.getInputStream();
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) > 0) bos.write(buf, 0, n);
            p.waitFor(timeoutMs, TimeUnit.MILLISECONDS);
            return bos.toByteArray();
        } catch (Exception e) {
            return null;
        } finally {
            if (p != null) try { p.destroy(); } catch (Exception ignored) { }
        }
    }

    private byte[] shizukuBytes(String[] argv, int timeoutMs) {
        Process p = null;
        try {
            p = Shizuku.newProcess(argv, null, null);
            ByteArrayOutputStream bos = new ByteArrayOutputStream();
            InputStream in = p.getInputStream();
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) > 0) bos.write(buf, 0, n);
            p.waitFor(timeoutMs, TimeUnit.MILLISECONDS);
            return bos.toByteArray();
        } catch (Throwable e) {
            return null;
        } finally {
            if (p != null) try { p.destroy(); } catch (Exception ignored) { }
        }
    }

    /** 通过 Termux RUN_COMMAND 跑 rish，结果经广播回传。 */
    private String execViaRish(String cmd, int timeoutMs) {
        lastCode = -1;
        lastOut = "";
        lastErr = "";
        latch = new CountDownLatch(1);

        if (resultReceiver == null) {
            resultReceiver = new BroadcastReceiver() {
                @Override
                public void onReceive(Context c, Intent intent) {
                    try {
                        Bundle b = intent.getBundleExtra("result");
                        if (b != null) {
                            lastOut = b.getString("stdout", "");
                            lastErr = b.getString("stderr", "");
                            lastCode = b.getInt("exitCode", -1);
                        }
                    } catch (Exception ignored) { }
                    if (latch != null) latch.countDown();
                }
            };
            IntentFilter f = new IntentFilter(ACTION_RESULT);
            if (Build.VERSION.SDK_INT >= 33) {
                ctx.registerReceiver(resultReceiver, f, Context.RECEIVER_NOT_EXPORTED);
            } else {
                ctx.registerReceiver(resultReceiver, f);
            }
        }

        Intent i = new Intent("com.termux.RUN_COMMAND");
        i.setClassName(TERMUX_PKG, "com.termux.app.RunCommandService");
        i.putExtra("com.termux.RUN_COMMAND_PATH", "/data/data/com.termux/files/usr/bin/bash");
        i.putExtra("com.termux.RUN_COMMAND_ARGUMENTS", new String[]{"-l", "-c", RISH + " -c " + shellQuote(cmd)});
        i.putExtra("com.termux.RUN_COMMAND_WORKDIR", "/data/data/com.termux/files/home");
        i.putExtra("com.termux.RUN_COMMAND_BACKGROUND", false);

        PendingIntent pi = PendingIntent.getBroadcast(
                ctx, 0,
                new Intent(ACTION_RESULT).setPackage(ctx.getPackageName()),
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_MUTABLE);
        i.putExtra("com.termux.RUN_COMMAND_PENDING_INTENT", pi);

        try {
            ctx.startService(i);
        } catch (Exception e) {
            return null;
        }
        try {
            if (!latch.await(timeoutMs, TimeUnit.MILLISECONDS)) return null;
        } catch (InterruptedException e) {
            return null;
        }
        String all = lastOut == null ? "" : lastOut;
        if (lastErr != null && lastErr.length() > 0) all += (all.isEmpty() ? "" : "\n") + lastErr;
        return all;
    }

    private static String shellQuote(String s) {
        return "'" + s.replace("'", "'\\''") + "'";
    }
}
