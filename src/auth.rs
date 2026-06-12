use async_trait::async_trait;
use std::sync::Arc;
use unftp_core::auth::{AuthenticationError, Authenticator, Credentials, Principal};

/// 简单的内存认证器
///
/// 支持：
/// - 匿名登录（当 `allow_anonymous` 为 true 时）
/// - 指定用户名与密码的认证
#[derive(Debug, Clone)]
pub struct SimpleAuthenticator {
    /// 是否允许匿名访问
    allow_anonymous: bool,
    /// 预设用户名
    username: Option<String>,
    /// 预设密码
    password: Option<String>,
}

impl SimpleAuthenticator {
    /// 创建新的认证器
    pub fn new(allow_anonymous: bool, username: Option<String>, password: Option<String>) -> Self {
        Self {
            allow_anonymous,
            username,
            password,
        }
    }
}

#[async_trait]
impl Authenticator for SimpleAuthenticator {
    async fn authenticate(
        &self,
        username: &str,
        creds: &Credentials,
    ) -> Result<Principal, AuthenticationError> {
        // 允许匿名登录：用户名为空或为 "anonymous"
        if self.allow_anonymous && (username.is_empty() || username.eq_ignore_ascii_case("anonymous"))
        {
            return Ok(Principal {
                username: "anonymous".to_string(),
            });
        }

        // 若设置了用户名和密码，则进行校验
        if let Some(ref expected_user) = self.username {
            if username != expected_user {
                return Err(AuthenticationError::BadUser);
            }
            let provided_password = creds.password.as_deref().unwrap_or("");
            let expected_password = self.password.as_deref().unwrap_or("");
            if provided_password != expected_password {
                return Err(AuthenticationError::BadPassword);
            }
            return Ok(Principal {
                username: username.to_string(),
            });
        }

        // 未设置用户名但禁止匿名时，拒绝登录
        Err(AuthenticationError::BadUser)
    }
}

/// 创建认证器
///
/// 当未提供用户名时，默认允许匿名访问
pub fn create_authenticator(
    allow_anonymous: bool,
    username: Option<String>,
    password: Option<String>,
) -> Arc<dyn Authenticator + Send + Sync> {
    Arc::new(SimpleAuthenticator::new(allow_anonymous, username, password))
}
