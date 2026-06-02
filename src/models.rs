
// ==========================================
// 1. 用户模型 (sys_user)
// ==========================================

use serde::Serialize;

/// 帐号状态（1:正常, 0:停用, -1:锁定）
#[derive(toasty::Embed, Debug, PartialEq)]
pub(crate) enum UserStatus{
    #[column(variant = -1)]
    Locked = -1,
    #[column(variant = 0)]
    Disabled = 0,
    #[column(variant = 1)]
    Normal = 1
}

#[derive(Debug, toasty::Model)]
pub(crate) struct User {

    /// 主键ID（建议自增或雪花ID）
    #[key]
    #[auto]
    pub(crate) id: u64,

    /// 全局唯一业务UID：对外暴露（API参数、前端路由等）
    /// 推荐格式：UUID v7（自带时间序）或带前缀的短ID（如 "usr_xxxxx"）
    #[unique]
    pub(crate) uid: String,

    // 用户账号
    #[index]
    pub(crate) username: String,

    /// 加密后的密码
    pub(crate) password: String,

    /// 用户昵称
    pub(crate) nickname: Option<String>,

    /// 头像
    pub(crate) avatar: Option<String>,

    /// 电子邮箱
    #[index]
    pub(crate) email: Option<String>,

    /// 手机号码
    #[index]
    pub(crate) phone: Option<String>,

    /// 帐号状态（1:正常, 0:停用, -1:锁定）
    pub(crate) status: UserStatus,

    /// 创建时间
    pub(crate) created_at: jiff::Timestamp,

    /// 创建人
    pub(crate) created_by: Option<String>,

    /// 更新时间
    pub(crate) updated_at: jiff::Timestamp,

    /// 更新人
    pub(crate) updated_by: Option<String>,

    /// 删除时间
    pub(crate) deleted_at: Option<jiff::Timestamp>,

    /// 删除人：优化追加：删除人。存储操作员的唯一 User.uid
    pub(crate) deleted_by: Option<String>,

    /// 登录IP
    pub(crate) login_ip: Option<String>,

    /// 登录时间
    pub(crate) login_at: Option<jiff::Timestamp>,

    #[has_many]
    pub(crate) user_role : toasty::Deferred<Vec<UserRole>>,

    #[has_many(via = user_role.role)]
    pub(crate) role : toasty::Deferred<Vec<Role>>,

    #[has_many(via = user_role.role.menu)]
    pub(crate) menu: toasty::Deferred<Vec<Menu>>
}

// ==========================================
// 2. 角色模型 (sys_role)
// ==========================================


/// 角色状态（1:正常, 0:停用）
#[derive(Debug, toasty::Embed)]
pub(crate) enum RoleStatus{
    #[column(variant = 0)]
    Disabled = 0,
    #[column(variant = 1)]
    Normal = 1,
}

#[derive(Debug, toasty::Model)]
pub(crate) struct Role {
    /// 角色ID
    #[key]
    #[auto]
    pub(crate) id: u64,

    /// 优化：全局唯一角色UID，对外暴露（API 参数如：/api/v1/roles/role_v8x2b9）
    #[unique]
    pub(crate) rid: String,

    /// 角色名称（如：系统管理员）
    #[index]
    pub(crate) role_name: String,

    /// 角色权限字符串（如：ROLE_ADMIN）
    #[index]
    pub(crate) role_code: String,

    /// 显示顺序
    pub(crate) sort: i32,

    /// 角色状态（1:正常, 0:停用）
    pub(crate) status: RoleStatus,

    /// 描述信息
    pub(crate) remark: Option<String>,

    /// 创建时间
    pub(crate) created_at: jiff::Timestamp,

    /// 创建人: 存储创建人的唯一 User.uid，而不是可能重复的 username
    pub(crate) created_by: Option<String>,

    /// 更新时间
    pub(crate) updated_at: jiff::Timestamp,

    /// 更新人
    pub(crate) updated_by: Option<String>,

    // 删除时间
    pub(crate) deleted_at: Option<jiff::Timestamp>,

    /// 删除人：优化追加：删除人。存储操作员的唯一 User.uid
    pub(crate) deleted_by: Option<String>,

    #[has_many]
    pub(crate) user_role: toasty::Deferred<Vec<UserRole>>,

    #[has_many]
    pub(crate) role_menu : toasty::Deferred<Vec<RoleMenu>>,

    #[has_many(via = role_menu.menu)]
    pub(crate) menu: toasty::Deferred<Vec<Menu>>,
}

// ==========================================
// 3. 菜单及权限模型 (sys_menu)
// ==========================================
#[derive(Debug, toasty::Model,Serialize)]
pub(crate) struct Menu {

    /// 菜单/权限ID
    #[key]
    #[auto]
    pub(crate) id: u64,

    /// 父菜单ID（顶级菜单为0）
    #[index]
    pub(crate) parent_id: Option<u64>,

    /// 菜单/权限名称
    pub(crate) menu_name: String,

    /// 类型（M:目录, C:菜单, F:按钮/权限点）
    pub(crate) menu_type: String,

    /// 路由地址（如：/user，仅C/M类型需要）
    pub(crate) menu_path: Option<String>,

    /// 菜单图标
    pub(crate) men_icon: Option<String>,

    /// 前端组件路径（仅C类型需要）
    pub(crate) component: Option<String>,

    /// 权限标识（如：sys:user:add, sys:user:delete）
    #[index]
    pub(crate) perms: Option<String>,

    /// 显示顺序
    pub(crate) sort: i32,

    /// 菜单状态（1:显示, 0:隐藏/禁用）
    pub(crate) status: i8,

    /// 创建时间
    pub(crate) created_at: jiff::Timestamp,

    /// 创建人
    pub(crate) created_by: Option<String>,

    /// 更新人
    pub(crate) updated_by: Option<String>,

    /// 更新时间
    pub(crate) updated_at: jiff::Timestamp,

    /// 删除时间
    pub(crate) deleted_at: Option<jiff::Timestamp>,

    /// 删除人
    pub(crate) deleted_by: Option<String>,

    #[belongs_to(key = parent_id, references = id)]
    pub(crate) parent: toasty::Deferred<Menu>,

    #[has_many(via = parent)]
    pub(crate) child: toasty::Deferred<Vec<Menu>>,

}

// ==========================================
// 4. 用户-角色中间表 (sys_user_role)
// ==========================================
#[derive(Debug, toasty::Model)]
pub(crate) struct UserRole {

    /// 用户ID（联合主键1，外键）
    #[key]
    #[index]
    pub(crate) user_id: u64,

    /// 角色ID（联合主键2，外键）
    #[key]
    #[index] // 优化：为右侧字段加索引，大幅提升通过角色反查用户的性能
    pub(crate) role_id: u64,

    /// 创建时间
    pub(crate) created_at: jiff::Timestamp,

    /// 创建人
    pub(crate) created_by: Option<String>,

    /// 更新人
    pub(crate) updated_by: Option<String>,

    /// 更新信息
    pub(crate) updated_at: jiff::Timestamp,

    #[belongs_to(key=user_id, references = id)]
    pub(crate) user:toasty::Deferred<User>,

    #[belongs_to(key=role_id, references = id)]
    pub(crate) role:toasty::Deferred<Role>
}

// ==========================================
// 5. 角色-菜单中间表 (sys_role_menu)
// ==========================================
#[derive(Debug, toasty::Model)]
pub(crate) struct RoleMenu {

    /// 角色ID（联合主键1，外键）
    #[key]
    #[index]
    pub(crate) role_id: u64,

    /// 菜单/权限ID（联合主键2，外键）
    #[key]
    #[index] // 优化：为右侧字段加索引，大幅提升通过菜单反查角色的性能
    pub(crate) menu_id: u64,

    /// 创建时间
    pub(crate) created_at: jiff::Timestamp,

    /// 创建人
    pub(crate) created_by: Option<String>,

    /// 更新人
    pub(crate) updated_by: Option<String>,

    /// 更新信息
    pub(crate) updated_at: jiff::Timestamp,

    #[belongs_to(key=role_id, references = id)]
    pub(crate) role:toasty::Deferred<Role>,

    #[belongs_to(key=menu_id, references = id)]
    pub(crate) menu:toasty::Deferred<Menu>

}
