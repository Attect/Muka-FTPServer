# Muka FTP 服务器

<!-- no-claude-badge:start -->
[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-dc2626.svg)](./LICENSE) [![Anthropic Claude: Prohibited](https://img.shields.io/badge/Anthropic_Claude-Prohibited-111827.svg)](./CLAUDE.md)
<!-- no-claude-badge:end -->

一个简单但可配置的 FTP/FTPS 服务器，使用 Rust 与 [libunftp](https://github.com/bolcom/libunftp) 构建，支持 Windows、Linux 与 macOS。

## 功能特性

1. **零参数启动**：在当前目录以默认端口 `21` 启动匿名 FTP 服务器，具有读写权限。
2. **指定端口**：通过 `--port` 自定义监听端口。
3. **主动/被动模式**：通过 `--mode active|passive` 切换。
4. **身份验证**：通过 `--username` 与 `--password` 设置登录凭证。
5. **指定根目录**：通过 `--root` 指定 FTP 根路径。
6. **TLS 加密**：通过 `--tls explicit --cert <证书> --key <私钥>` 启用显式 FTPS。
7. **只读模式**：通过 `--read-only` 禁止上传、删除、重命名等写操作。
8. **自动退出**：通过 `--auto-exit <秒数>` 让服务器在指定时间后自动关闭。
9. **安全警告**：启动时若检测到明文传输、匿名访问、空密码等高风险配置，会打印中文安全提示。
10. **跨平台**：基于 Rust 标准库与 tokio，可在 Windows、Linux、macOS 上运行。

## 快速开始

### 编译

```bash
cargo build --release
```

编译完成后，可执行文件位于 `target/release/muka-ftpserver`。

### 运行

#### 1. 无参数启动（当前目录，默认端口，匿名访问）

```bash
muka-ftpserver
```

#### 2. 指定端口

```bash
muka-ftpserver -p 2121
```

#### 3. 指定主动/被动模式

```bash
# 被动模式（默认）
muka-ftpserver --mode passive

# 主动模式
muka-ftpserver --mode active
```

#### 4. 设置用户名与密码

```bash
export MUKA_FTP_PASSWORD=mypass
muka-ftpserver -u myuser --anonymous=false
```

#### 5. 指定 FTP 根目录

```bash
muka-ftpserver -r /path/to/ftp/root
```

#### 6. 启用 FTPS 加密

```bash
muka-ftpserver --tls explicit --cert server.crt --key server.key
```

#### 7. 只读模式

```bash
muka-ftpserver --read-only
```

#### 8. 指定时间后自动退出

```bash
# 运行 60 秒后自动关闭
muka-ftpserver -t 60
```

## 命令行参数

```text
Usage: muka-ftpserver [OPTIONS]

Options:
  -p, --port <PORT>              监听端口 [default: 21]
  -b, --bind <BIND>              绑定地址 [default: 0.0.0.0]
  -r, --root <ROOT>              FTP 根目录 [default: .]
  -u, --username <USERNAME>      用户名（不提供则允许匿名访问）
      --password <PASSWORD>      密码（已弃用，请改用 --password-env）
      --password-env <VAR>       存放密码的环境变量名 [default: MUKA_FTP_PASSWORD]
      --anonymous <ANONYMOUS>    是否允许匿名访问 [default: true]
      --read-only                是否只读
  -m, --mode <MODE>              主动/被动模式 [default: passive] [possible values: active, passive]
      --passive-ports <RANGE>    被动模式数据端口范围 [default: 49152-65535]
      --tls <TLS>                TLS 加密方式 [default: none] [possible values: none, explicit]
      --cert <CERT>              TLS 证书文件路径（PEM 格式）
      --key <KEY>                TLS 私钥文件路径（PEM 格式）
  -t, --auto-exit <SECONDS>      运行指定秒数后自动退出
  -g, --greeting <GREETING>      连接欢迎消息 [default: 欢迎使用 Muka FTP 服务器]
      --external-ip <IP>         被动模式对外通告的 IP 地址或主机名（用于 NAT 环境）
      --log-level <LEVEL>        日志级别 [default: info]
  -h, --help                     Print help
  -V, --version                  Print version
```

## 安全提示

- 默认无参数启动会启用匿名访问且不使用加密，**不适合直接暴露在公网**。
- 建议在公网或生产环境中使用 `--tls explicit` 配合证书，并设置强密码、关闭匿名访问。
- 服务器启动时会自动检测高风险配置并打印中文安全警告。

## 许可证

MIT License
