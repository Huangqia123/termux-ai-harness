package io.github.huangqia123.termuxaiharness;

import android.content.BroadcastReceiver;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.ServiceConnection;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Bundle;
import android.os.IBinder;
import android.util.Base64;

import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;

import rikka.shizuku.Shizuku;

/**
 * v1.7.0 设备控制桥。
 *
 * 三条通道，优先级从高到低：
 *   1) Shizuku：本 App 声明了 ShizukuProvider，会直接出现在 Shizuku 管理器里。
 *      授权后通过 Shizuku.bindUserService 拉起 ShellService，
 *      那个 Service 天然以 shell 身份运行，在里面 Runtime.exec 就是 shell 权限。
 *   2) root：su -c
 *   3) Termux：借 RUN_COMMAND 跑 rish（前两条都没有时的兜底）
 *
 * 安全：白名单 + 黑名单，判定在 Java 层，不依赖前端确认框，提示词注入绕不过去。
 */
public class DeviceBridge {

    public static final String ACTION_RESULT = "io.github.huangqia123.tah.DEV_RESULT";
    private static final String TERMUX_PKG = "com.termux";
    private static final String RISH = "/data/data/com.termux/files/usr/bin/rish";

    private static final String[] ALLOW = {
            "input", "am ", "cmd ", "dumpsys", "wm ", "pm list", "settings", "screencap",
            "getprop", "ls ", "cat /proc", "cat /sys", "echo", "id", "whoami", "date",
            "df ", "free", "ps ", "pidof", "top -n 1", "uptime", "uname", "svc ",
            "monkey", "uiautomator", "md5sum", "stat ", "du ", "find /sdcard", "list "
    };

    private static final Pattern[] DENY = {
            Pattern.compile("rm\\s+-[rR]", Pattern.CASE_INSENSITIVE),
            Pattern.compile("rm\\s+-f", Pattern.CASE_INSENSITIVE),
            Pattern.compile("mkfs", Pattern.CASE_INSENSITIVE),
            Pattern.compile("\\bdd\\s+", Pattern.CASE_INSENSITIVE),
            Pattern.compile("reboot", Pattern.CASE_INSENSITIVE),
            Pattern.compile("shutdown", Pattern.CASE_INSENSITIVE),
            Pattern.compile("(pm|cmd)\\s+(uninstall|disable|clear)", Pattern.CASE_INSENSITIVE),
            Pattern.compile("factory", Pattern.CASE_INSENSITIVE),
            Pattern.compile("chmod\\s+-R\\s+777", Pattern.CASE_INSENSITIVE),
            Pattern.compile(">\\s*/system", Pattern.CASE_INSENSITIVE),
            Pattern.compile("setprop\\s+persist", Pattern.CASE_INSENSITIVE)
    };

    private final Context ctx;

    /* Shizuku user service：全进程一份 */
    private static volatile IRemoteShell remoteShell;
    private static volatile String shellError;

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
            boolean granted = shizukuGranted();
            o.put("android", Build.VERSION.RELEASE + " (API " + Build.VERSION.SDK_INT + ")");
            o.put("device", Build.MANUFACTURER + " " + Build.MODEL);
            o.put("root", hasRoot());
            o.put("shizukuBinder", shizukuBinder());
            o.put("shizuku", granted);
            o.put("shizukuService", remoteShell != null);
            o.put("termux", hasTermux());
            String backend = granted ? "shizuku" : (hasRoot() ? "root" : (hasTermux() ? "shizuku-rish" : "none"));
            o.put("backend", backend);
            if (shellError != null) o.put("shizukuError", shellError);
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
        if (trim.isEmpty()) return err(o, "命令为空");

        String verdict = guard(trim);
        if (verdict != null) return err(o, "拒绝执行：" + verdict);

        long t0 = System.currentTimeMillis();

        if (shizukuGranted()) {
            ensureUserService(ctx);
            if (remoteShell != null) {
                try {
                    String out = remoteShell.exec(trim);
                    o.put("backend", "shizuku");
                    o.put("out", out);
                    o.put("code", 0);
                    o.put("ms", System.currentTimeMillis() - t0);
                    return o;
                } catch (Throwable e) {
                    shellError = String.valueOf(e);
                }
            }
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
                if (out == null) return err(o, "Shizuku 服务没连上：" + (shellError == null ? "确认已授权，不行就重开本应用" : shellError));
                o.put("backend", "shizuku-rish");
                o.put("out", out);
                o.put("code", lastCode);
                o.put("ms", System.currentTimeMillis() - t0);
                return o;
            } catch (Exception e) { return err(o, e.getMessage()); }
        }

        return err(o, "没有可用权限：在 Shizuku 里给本应用授权，或给手机 root");
    }

    /** 截图：只在 root 通道做（Shizuku 走 binder 事务，几 MB 的图会爆 TransactionTooLarge）。 */
    public String shot() {
        if (!hasRoot()) return "";
        String tmp = "/data/local/tmp/tah_shot.png";
        rawExec(new String[]{"su", "-c", "screencap -p " + tmp}, 8000);
        byte[] bytes = rawExecBytes(new String[]{"su", "-c", "cat " + tmp}, 8000);
        if (bytes == null || bytes.length == 0) return "";
        rawExec(new String[]{"su", "-c", "rm -f " + tmp}, 3000);
        return Base64.encodeToString(bytes, Base64.NO_WRAP);
    }

    /* ------------------------------------------------------- Shizuku 通道 */

    public static boolean shizukuBinder() {
        try { return Shizuku.pingBinder(); } catch (Throwable t) { return false; }
    }

    public static boolean shizukuGranted() {
        try {
            return Shizuku.pingBinder() && Shizuku.checkSelfPermission() == PackageManager.PERMISSION_GRANTED;
        } catch (Throwable t) { return false; }
    }

    public static void requestShizukuPermission(int code) {
        try { Shizuku.requestPermission(code); } catch (Throwable t) { /* 前端会提示 */ }
    }

    /** 绑定 ShellService（幂等）。失败不抛，原因写进 shellError。 */
    public static void ensureUserService(Context ctx) {
        if (remoteShell != null) return;
        if (!shizukuGranted()) return;

        synchronized (DeviceBridge.class) {
            if (remoteShell != null) return;
            shellError = null;
            final CountDownLatch cd = new CountDownLatch(1);

            ServiceConnection conn = new ServiceConnection() {
                @Override
                public void onServiceConnected(ComponentName name, IBinder binder) {
                    remoteShell = IRemoteShell.Stub.asInterface(binder);
                    cd.countDown();
                }

                @Override
                public void onServiceDisconnected(ComponentName name) {
                    remoteShell = null;
                }
            };

            try {
                Shizuku.UserServiceArgs args = new Shizuku.UserServiceArgs(
                        new ComponentName(ctx.getPackageName(), ShellService.class.getName()))
                        .daemon(false)
                        .processNameSuffix("shell")
                        .debuggable(false)
                        .version(1);
                Shizuku.bindUserService(args, conn);
            } catch (Throwable t) {
                shellError = String.valueOf(t);
                return;
            }

            try {
                if (!cd.await(15, TimeUnit.SECONDS) && shellError == null) {
                    shellError = "绑定超时：Shizuku 可能没启动，或授权被撤销";
                }
            } catch (InterruptedException e) {
                shellError = "绑定被中断";
            }
        }
    }

    /* ------------------------------------------------------------ 内部实现 */

    private String guard(String cmd) {
        for (Pattern p : DENY) {
            if (p.matcher(cmd).find()) return "命中危险命令规则 " + p.pattern();
        }
        for (String a : ALLOW) {
            if (cmd.equals(a.trim()) || cmd.startsWith(a)) return null;
        }
        return "不在白名单里（可用：input / am / dumpsys / wm / settings / screencap / getprop / ls / cat /proc …）";
    }

    private JSONObject err(JSONObject o, String msg) {
        try {
            o.put("error", msg);
            o.put("code", -1);
        } catch (Exception e) { /* ignore */ }
        return o;
    }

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
            t.setDaemon(true);
            t.start();
            if (!waitForProcess(p, timeoutMs)) {
                p.destroy();
                return null;
            }
            t.join(1000);
            return new String(bos.toByteArray(), "UTF-8");
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return null;
        } catch (Exception e) {
            return null;
        } finally {
            if (p != null) try { p.destroy(); } catch (Exception ignored) { }
        }
    }

    private byte[] rawExecBytes(String[] argv, int timeoutMs) {
        Process p = null;
        Thread reader = null;
        final ByteArrayOutputStream bos = new ByteArrayOutputStream();
        try {
            p = Runtime.getRuntime().exec(argv);
            final InputStream in = p.getInputStream();
            reader = new Thread(new Runnable() {
                public void run() {
                    try {
                        byte[] buf = new byte[8192];
                        int n;
                        while ((n = in.read(buf)) > 0) bos.write(buf, 0, n);
                    } catch (Exception ignored) { }
                }
            });
            reader.setDaemon(true);
            reader.start();
            if (!waitForProcess(p, timeoutMs)) {
                p.destroy();
                return null;
            }
            reader.join(1000);
            return bos.toByteArray();
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return null;
        } catch (Exception e) {
            return null;
        } finally {
            if (p != null) try { p.destroy(); } catch (Exception ignored) { }
        }
    }

    private boolean waitForProcess(Process p, int timeoutMs) throws InterruptedException {
        long deadline = System.currentTimeMillis() + timeoutMs;
        while (System.currentTimeMillis() < deadline) {
            try {
                p.exitValue();
                return true;
            } catch (IllegalThreadStateException running) {
                Thread.sleep(Math.min(50L, Math.max(0L, deadline - System.currentTimeMillis())));
            }
        }
        try {
            p.exitValue();
            return true;
        } catch (IllegalThreadStateException running) {
            return false;
        }
    }

    /** Termux 兜底通道：RUN_COMMAND 跑 rish，结果经广播回传。 */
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

        android.app.PendingIntent pi = android.app.PendingIntent.getBroadcast(
                ctx, 0,
                new Intent(ACTION_RESULT).setPackage(ctx.getPackageName()),
                android.app.PendingIntent.FLAG_UPDATE_CURRENT | android.app.PendingIntent.FLAG_MUTABLE);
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
