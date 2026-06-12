use crate::auth::create_authenticator;
use crate::cli::{Args, Mode, TlsMode};
use async_trait::async_trait;
use libunftp::options::{ActivePassiveMode, PassiveHost, Shutdown};
use libunftp::ServerBuilder;
use std::fmt::{self, Formatter};
use std::net::Ipv4Addr;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::signal;
use tokio::time::sleep;
use tracing::{info, warn};
use unftp_core::auth::{Principal, UserDetail, UserDetailError, UserDetailProvider};
use unftp_sbe_fs::{Filesystem, Meta};
use unftp_sbe_restrict::{RestrictingVfs, UserWithPermissions, VfsOperations};

/// 用于缓存 libunftp 要求的 `'static` 问候语，避免重复泄漏内存。
static GREETING_CACHE: OnceLock<&'static str> = OnceLock::new();

/// 自定义 FTP 用户详情，用于权限控制
#[derive(Debug)]
struct FtpUser {
    /// 用户名
    username: String,
    /// 该用户被允许的 VFS 操作
    permissions: VfsOperations,
}

impl UserDetail for FtpUser {
    fn account_enabled(&self) -> bool {
        true
    }
}

impl fmt::Display for FtpUser {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "FtpUser({})", self.username)
    }
}

impl UserWithPermissions for FtpUser {
    fn permissions(&self) -> VfsOperations {
        self.permissions
    }
}

/// 用户详情提供者：根据认证结果构造带权限的 FtpUser
#[derive(Debug, Clone)]
struct FtpUserDetailProvider {
    /// 是否为只读模式
    read_only: bool,
}

#[async_trait]
impl UserDetailProvider for FtpUserDetailProvider {
    type User = FtpUser;

    async fn provide_user_detail(&self, principal: &Principal) -> Result<FtpUser, UserDetailError> {
        let permissions = if self.read_only {
            // 只读：仅允许下载与列表
            VfsOperations::GET | VfsOperations::LIST
        } else {
            // 读写：允许全部操作
            VfsOperations::all()
        };

        Ok(FtpUser {
            username: principal.username.clone(),
            permissions,
        })
    }
}

/// 启动 FTP 服务器
///
/// 负责根据命令行参数组装 libunftp Server，配置认证、TLS、主动/被动模式、
/// 被动端口范围、外部 IP、自动退出等选项。
pub async fn run_server(args: Args) -> anyhow::Result<()> {
    // 检查根目录是否存在且为目录
    if !args.root.exists() {
        anyhow::bail!("FTP 根目录不存在: {}", args.root.display());
    }
    if !args.root.is_dir() {
        anyhow::bail!("FTP 根路径不是目录: {}", args.root.display());
    }

    let root = args.root.clone();
    let read_only = args.read_only;

    // 构建带权限控制的文件系统后端
    let user_detail_provider = Arc::new(FtpUserDetailProvider { read_only });
    let authenticator = create_authenticator(
        args.anonymous,
        args.username.clone(),
        args.password(),
    );

    let mut server_builder =
        ServerBuilder::with_user_detail_provider(
            Box::new(move || {
                let fs = Filesystem::new(root.clone()).expect("创建文件系统后端失败");
                RestrictingVfs::<Filesystem, FtpUser, Meta>::new(fs)
            }),
            user_detail_provider,
        )
        .authenticator(authenticator)
        .greeting(GREETING_CACHE.get_or_init(|| Box::leak(args.greeting.clone().into_boxed_str())))
        .passive_ports(args.passive_port_range()?)
        .active_passive_mode(match args.mode {
            Mode::Active => ActivePassiveMode::ActiveOnly,
            Mode::Passive => ActivePassiveMode::PassiveOnly,
        });

    // 若用户提供了证书/私钥却未显式启用 TLS，给出警告避免配置被静默忽略
    if matches!(args.tls, TlsMode::None) && (args.cert.is_some() || args.key.is_some()) {
        warn!("检测到提供了 --cert/--key，但未启用 TLS（--tls explicit）。证书与私钥参数将被忽略。");
    }

    // 配置 TLS
    match args.tls {
        TlsMode::None => {}
        TlsMode::Explicit => {
            let cert = args
                .cert
                .clone()
                .ok_or_else(|| anyhow::anyhow!("使用 --tls explicit 时必须提供 --cert"))?;
            let key = args
                .key
                .clone()
                .ok_or_else(|| anyhow::anyhow!("使用 --tls explicit 时必须提供 --key"))?;
            server_builder = server_builder.ftps(cert, key);
        }
    }

    // 配置被动模式对外通告的 IP（NAT 环境）
    if let Some(ref external_ip) = args.external_ip {
        if let Ok(ip) = external_ip.parse::<Ipv4Addr>() {
            server_builder = server_builder.passive_host(PassiveHost::Ip(ip));
        } else {
            server_builder = server_builder.passive_host(PassiveHost::Dns(external_ip.clone()));
        }
    }

    // 构建关闭指示器：响应 Ctrl+C 或 --auto-exit 定时器
    let auto_exit = args.auto_exit;
    let shutdown = async move {
        let mut from_ctrl_c = false;

        if let Some(seconds) = auto_exit {
            tokio::select! {
                _ = signal::ctrl_c() => {
                    from_ctrl_c = true;
                }
                _ = sleep(Duration::from_secs(seconds)) => {}
            }
        } else {
            let _ = signal::ctrl_c().await;
            from_ctrl_c = true;
        }

        if from_ctrl_c {
            warn!("接收到 Ctrl+C 信号，正在优雅关闭 FTP 服务器...");
        } else {
            warn!("到达 --auto-exit 指定时间，正在优雅关闭 FTP 服务器...");
        }

        Shutdown::new().grace_period(Duration::from_secs(5))
    };

    let server = server_builder.shutdown_indicator(shutdown).build()?;

    // 打印启动信息
    info!("Muka FTP 服务器已启动");
    info!("监听地址: {}", args.listen_addr());
    info!(
        "根目录: {}",
        args.root
            .canonicalize()
            .unwrap_or_else(|_| args.root.clone())
            .display()
    );
    info!(
        "认证模式: {}",
        if args.username.is_some() {
            "用户名/密码"
        } else if args.anonymous {
            "匿名访问"
        } else {
            "无可用认证方式（将无法登录）"
        }
    );
    info!(
        "读写权限: {}",
        if args.read_only { "只读" } else { "读写" }
    );
    info!(
        "传输模式: {}",
        match args.mode {
            Mode::Active => "主动模式",
            Mode::Passive => "被动模式",
        }
    );
    info!(
        "加密方式: {}",
        match args.tls {
            TlsMode::None => "明文（无加密）",
            TlsMode::Explicit => "显式 FTPS",
        }
    );

    // 启动服务器
    server.listen(args.listen_addr()).await?;
    Ok(())
}
