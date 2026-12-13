package io.github.huangqia123.termuxaiharness;

import android.content.Context;
import android.content.pm.ApplicationInfo;

import java.io.BufferedReader;
import java.io.File;
import java.io.InputStreamReader;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/**
 * 把 Termux 版的 adb 客户端塞进 App 里跑起来。
 *
 * 二进制放在 APK 的 lib/arm64-v8a/libadb-bin.so（lib 目录才有执行权限），
 * 依赖的 57 个 .so 也在同一个目录，靠 LD_LIBRARY_PATH 兜住。
 *
 * 有了它就能走 Android 11+ 的「无线调试」：adb pair 拿授权，adb connect 连自己，
 * 然后 adb shell 执行命令——不需要 root，也不依赖 Shizuku。
 */
public class AdbRunner {

    public static class Result {
        public boolean ok;
        public int code;
        public String out = "";
        public String err = "";
    }

    private final Context ctx;

    public AdbRunner(Context c) {
        this.ctx = c;
    }

    private String libDir() {
        ApplicationInfo ai = ctx.getApplicationInfo();
        return ai.nativeLibraryDir;
    }

    public String binPath() {
        return new File(libDir(), "libadb-bin.so").getAbsolutePath();
    }

    public boolean installed() {
        File f = new File(binPath());
        return f.isFile() && f.canExecute();
    }

    private File home() {
        File f = new File(ctx.getFilesDir(), "adbhome");
        // adb 会在这里放 adbkey / adbkey.pub，密钥要稳定，别放 cache
        File dot = new File(f, ".android");
        if (!dot.exists()) dot.mkdirs();
        return f;
    }

    private File tmp() {
        File f = new File(ctx.getCacheDir(), "adbtmp");
        if (!f.exists()) f.mkdirs();
        return f;
    }

    /** 跑一条 adb 命令，超时强制杀进程。 */
    public Result run(int timeoutSec, String... args) {
        Result r = new Result();
        if (!installed()) {
            r.ok = false;
            r.err = "adb 二进制不在：" + binPath();
            return r;
        }
        List<String> cmd = new ArrayList<String>();
        cmd.add(binPath());
        for (String a : args) cmd.add(a);

        ProcessBuilder pb = new ProcessBuilder(cmd);
        Map<String, String> env = pb.environment();
        env.put("HOME", home().getAbsolutePath());
        env.put("TMPDIR", tmp().getAbsolutePath());
        env.put("LD_LIBRARY_PATH", libDir());
        env.put("ANDROID_ADB_SERVER_PORT", "5037");
        env.put("ADB_MDNS", "0");
        pb.directory(home());
        pb.redirectErrorStream(true);

        Process p = null;
        try {
            p = pb.start();
            final StringBuilder sb = new StringBuilder();
            final Process proc = p;
            Thread reader = new Thread(new Runnable() {
                @Override
                public void run() {
                    try {
                        BufferedReader br = new BufferedReader(new InputStreamReader(proc.getInputStream(), "UTF-8"));
                        String line;
                        while ((line = br.readLine()) != null) {
                            synchronized (sb) {
                                if (sb.length() < 20000) sb.append(line).append('\n');
                            }
                        }
                    } catch (Exception ignored) {
                    }
                }
            });
            reader.setDaemon(true);
            reader.start();

            long deadline = System.currentTimeMillis() + timeoutSec * 1000L;
            while (System.currentTimeMillis() < deadline) {
                try {
                    r.code = p.exitValue();
                    break;
                } catch (IllegalThreadStateException still) {
                    try {
                        Thread.sleep(120);
                    } catch (InterruptedException ignored) {
                    }
                }
            }
            if (p.isAlive()) {
                try {
                    p.destroy();
                } catch (Exception ignored) {
                }
                r.ok = false;
                r.err = "超时 " + timeoutSec + "s 没返回，已中断";
            }
            reader.join(1200);
            synchronized (sb) {
                r.out = sb.toString().trim();
            }
            if (r.err.isEmpty()) r.ok = (r.code == 0);
        } catch (Exception e) {
            r.ok = false;
            r.err = String.valueOf(e.getMessage());
            if (p != null) {
                try {
                    p.destroy();
                } catch (Exception ignored) {
                }
            }
        }
        return r;
    }

    public Result version() {
        return run(15, "version");
    }

    public Result pair(String hostPort, String code) {
        return run(40, "pair", hostPort.trim(), code.trim());
    }

    public Result connect(String hostPort) {
        return run(25, "connect", hostPort.trim());
    }

    public Result devices() {
        return run(20, "devices", "-l");
    }

    public Result disconnect(String hostPort) {
        return run(20, "disconnect", hostPort.trim());
    }

    public Result killServer() {
        return run(20, "kill-server");
    }

    /** 在本机执行 shell 命令（走 adb shell，权限是 shell 用户）。 */
    public Result shell(String serial, String command) {
        if (serial == null || serial.isEmpty()) {
            return run(60, "shell", command);
        }
        return run(60, "-s", serial, "shell", command);
    }

    public String keyFingerprint() {
        File pub = new File(new File(home(), ".android"), "adbkey.pub");
        if (!pub.isFile()) return "";
        try {
            BufferedReader br = new BufferedReader(new java.io.FileReader(pub));
            String line = br.readLine();
            br.close();
            return line == null ? "" : line.trim();
        } catch (Exception e) {
            return "";
        }
    }
}