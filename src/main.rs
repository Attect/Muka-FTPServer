mod auth;
mod cli;
mod server;

use crate::cli::{Args, TlsMode};
use crate::server::run_server;
use clap::Parser;
use tracing::{error, info, warn};

/// 在启动前打印安全警告
///
/// 当配置存在较高风险时提醒用户，避免在公网或生产环境中误用。
fn print_security_warnings(args: &Args) {
    let mut risks = Vec::new();

    // 未启用 TLS
    if matches!(args.tls, TlsMode::None) {
        risks.push("未启用 TLS 加密，控制通道与数据通道均以明文传输");
    }

    // 允许匿名访问
    if args.anonymous && args.username.is_none() {
        risks.push("允许匿名访问，任何知道地址的人都可以连接");
    }

    // 未设置密码或密码为空
    if args.username.is_some() && args.password().as_deref().map(|s| s.is_empty()).unwrap_or(true) {
        risks.push("已指定用户名但未设置密码（或密码为空）");
    }

    if risks.is_empty() {
        return;
    }

    warn!("========================================");
    warn!("【安全警告】当前 FTP 服务器配置存在风险，不建议直接暴露在公网或生产环境：");
    for (i, risk) in risks.iter().enumerate() {
        warn!("  {}. {}", i + 1, risk);
    }
    warn!("建议措施：");
    warn!("  - 使用 --tls explicit --cert <证书> --key <私钥> 启用 FTPS 加密；");
    warn!("  - 使用 --username 与 --password 设置强密码，并关闭匿名访问；");
    warn!("  - 通过防火墙限制可访问的 IP 范围；");
    warn!("  - 考虑使用 --read-only 限制写操作。");
    warn!("========================================");
}

#[tokio::main]
async fn main() {
    // 解析命令行参数
    let args = Args::parse();

    // 初始化日志订阅器
    let filter = tracing_subscriber::EnvFilter::try_new(&args.log_level)
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    info!("Muka FTP 服务器正在启动...");
    info!("版本: {}", env!("CARGO_PKG_VERSION"));
    info!("作者: Attect <attect@muka.app>");
    info!("官网: https://muka.cool/ftp-server");
    info!("仓库: https://github.com/Attect/Muka-FTPServer.git");

    // 打印安全警告
    print_security_warnings(&args);

    // 提醒已弃用的 --password 参数
    if args.password.is_some() {
        warn!("--password 已弃用，密码会以明文形式暴露在命令行与 shell 历史中。请使用 --password-env 配合环境变量。");
    }

    // 启动服务器
    if let Err(e) = run_server(args).await {
        error!("FTP 服务器运行出错: {:#}", e);
        std::process::exit(1);
    }

    info!("Muka FTP 服务器已停止");
}
