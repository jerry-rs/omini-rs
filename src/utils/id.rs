use uuid::Uuid;

/// 业务前缀枚举
pub enum IdPrefix {
    User,
    Role,
    JTI
}

impl IdPrefix {
    fn as_str(&self) -> &'_ str {
        match self {
            IdPrefix::User => "usr_",
            IdPrefix::Role => "role_",
            IdPrefix::JTI => "jti_"
        }
    }
}

/// 生成带有时间序的 UUID v7 字符串
pub fn generate_uuid_v7_with_prefix(prefix: IdPrefix) -> String {
    // 1. 生成原生的 UUID v7（自带当前系统时间戳）
    let uuid_v7 = Uuid::now_v7();
    // 2. 将其转换为没有连字符（-）的纯文本 32 位 Hex 字符串
    let hex_str = uuid_v7.simple().to_string();
    // 3. 拼接业务前缀返回（例如: usr_018fbe4313f870a28f89e49c7bf5d55e）
    format!("{}{}", prefix.as_str(), hex_str)
}