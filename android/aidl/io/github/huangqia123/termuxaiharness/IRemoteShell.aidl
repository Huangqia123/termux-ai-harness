package io.github.huangqia123.termuxaiharness;

interface IRemoteShell {
    /** 以 Shizuku 给的 shell 身份执行一条命令，返回 stdout+stderr。 */
    String exec(String cmd);
}
