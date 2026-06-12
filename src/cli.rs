use clap::{Parser, ValueEnum};
use std::path::PathBuf;

/// FTP/FTPS 服务器运行模式
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Mode {
    /// 主动模式：服务器主动连接客户端的数据端口
    Active,
    /// 被动模式：客户端连接服务器的数据端口（默认，推荐）
    Passive,
}

/// TLS 加密方式
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum TlsMode {
    /// 明文传输，不启用加密
    None,
    /// 显式 FTPS：先建立明文控制连接，再通过 AUTH TLS 升级
    Explicit,
}

/// Muka FTP 服务器命令行参数
///
/// 作者：Attect <attect@muka.app>
/// 官网：https://muka.cool/ftp-server
/// 仓库：https://github.com/Attect/Muka-FTPServer.git
#[derive(Debug, Parser)]
#[command(
    name = "muka-ftpserver",
    version,
    about = "Muka FTP 服务器 - 简单易用的 FTP/FTPS 服务器",
    long_about = "Muka FTP 服务器\n作者：Attect <attect@muka.app>\n官网：https://muka.cool/ftp-server\n仓库：https://github.com/Attect/Muka-FTPServer.git"
)]
pub struct Args {
    /// 监听端口
    #[arg(short, long, default_value = "21")]
    pub port: u16,

    /// 绑定地址
    #[arg(short, long, default_value = "0.0.0.0")]
    pub bind: String,

    /// FTP 根目录
    #[arg(short, long, default_value = ".")]
    pub root: PathBuf,

    /// 用户名（不提供则允许匿名访问）
    #[arg(short, long)]
    pub username: Option<String>,

    /// 密码（已弃用，请改用 --password-env 从环境变量读取）
    #[arg(long, hide = true)]
    pub password: Option<String>,

    /// 存放密码的环境变量名
    #[arg(long, default_value = "MUKA_FTP_PASSWORD")]
    pub password_env: String,

    /// 是否允许匿名访问（true/false、yes/no、1/0 均可）
    #[arg(
        long,
        default_value_t = true,
        action = clap::ArgAction::Set,
        value_parser = clap::builder::BoolishValueParser::new()
    )]
    pub anonymous: bool,

    /// 是否只读（禁止上传、删除、重命名、创建目录等写操作）
    #[arg(long, default_value = "false")]
    pub read_only: bool,

    /// 主动/被动模式
    #[arg(short, long, value_enum, default_value = "passive")]
    pub mode: Mode,

    /// 被动模式数据端口范围，格式：起始-结束
    #[arg(long, default_value = "49152-65535")]
    pub passive_ports: String,

    /// TLS 加密方式
    #[arg(long, value_enum, default_value = "none")]
    pub tls: TlsMode,

    /// TLS 证书文件路径（PEM 格式）
    #[arg(long)]
    pub cert: Option<PathBuf>,

    /// TLS 私钥文件路径（PEM 格式）
    #[arg(long)]
    pub key: Option<PathBuf>,

    /// 运行指定秒数后自动退出
    #[arg(short = 't', long)]
    pub auto_exit: Option<u64>,

    /// 连接欢迎消息
    #[arg(short, long, default_value = "欢迎使用 Muka FTP 服务器")]
    pub greeting: String,

    /// 被动模式对外通告的 IP 地址或主机名（用于 NAT 环境）
    #[arg(long)]
    pub external_ip: Option<String>,

    /// 日志级别：trace/debug/info/warn/error
    #[arg(long, default_value = "info")]
    pub log_level: String,
}

impl Args {
    /// 获取监听地址字符串，例如 "0.0.0.0:21"
    pub fn listen_addr(&self) -> String {
        format!("{}:{}", self.bind, self.port)
    }

    /// 获取实际使用的密码。
    ///
    /// 为兼容旧版本，若仍通过 `--password` 传入则优先使用；
    /// 否则从 `--password-env` 指定的环境变量读取。
    pub fn password(&self) -> Option<String> {
        self.password
            .clone()
            .or_else(|| std::env::var(&self.password_env).ok())
    }

    /// 解析被动模式端口范围
    pub fn passive_port_range(&self) -> anyhow::Result<std::ops::RangeInclusive<u16>> {
        let parts: Vec<&str> = self.passive_ports.split('-').collect();
        if parts.len() != 2 {
            anyhow::bail!("--passive-ports 格式错误，应为：起始-结束，例如 49152-65535");
        }
        let start: u16 = parts[0]
            .trim()
            .parse()
            .map_err(|_| anyhow::anyhow!("被动端口起始值必须是有效的 u16 整数"))?;
        let end: u16 = parts[1]
            .trim()
            .parse()
            .map_err(|_| anyhow::anyhow!("被动端口结束值必须是有效的 u16 整数"))?;
        if start > end {
            anyhow::bail!("被动端口起始值不能大于结束值");
        }
        Ok(start..=end)
    }
}
