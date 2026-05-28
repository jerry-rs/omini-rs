
// ==========================================
// 1. 用户模型 (sys_user)
// ==========================================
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
    pub(crate) status: i8,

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
    pub(crate) user_roles: toasty::HasMany<UserRole>,
}

// ==========================================
// 2. 角色模型 (sys_role)
// ==========================================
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
    pub(crate) status: i8,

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
    pub(crate) user_roles: toasty::HasMany<UserRole>,

    #[has_many]
    pub(crate) role_menus: toasty::HasMany<RoleMenu>,
}

// ==========================================
// 3. 菜单及权限模型 (sys_menu)
// ==========================================
#[derive(Debug, toasty::Model,serde::Serialize)]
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

    /// 前端组件路径（仅C类型需要）
    pub(crate) component: Option<String>,

    /// 权限标识（如：sys:user:add, sys:user:delete）
    #[index]
    pub(crate) perms: Option<String>,

    /// 菜单图标
    pub(crate) icon: Option<String>,

    /// 显示顺序
    pub(crate) sort: i32,

    /// 菜单状态（1:显示, 0:隐藏/禁用）
    pub(crate) status: i8,

    /// 创建时间
    #[serde(skip)]
    pub(crate) created_at: jiff::Timestamp,

    /// 创建人
    #[serde(skip)]
    pub(crate) created_by: Option<String>,

    /// 更新人
    #[serde(skip)]
    pub(crate) updated_by: Option<String>,

    /// 更新时间
    #[serde(skip)]
    pub(crate) updated_at: jiff::Timestamp,

    /// 删除时间
    #[serde(skip)]
    pub(crate) deleted_at: Option<jiff::Timestamp>,

    /// 删除人
    #[serde(skip)]
    pub(crate) deleted_by: Option<String>,

    #[belongs_to(key = parent_id, references = id)]
    #[serde(skip)]
    pub(crate) parent: toasty::BelongsTo<Menu>,

    #[has_many(pair = parent)]
    pub(crate) children: toasty::HasMany<Menu>,

    #[has_many]
    #[serde(skip)]
    pub(crate) role_menus: toasty::HasMany<RoleMenu>,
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

    #[belongs_to(key = user_id, references = id)]
    pub(crate) user: toasty::BelongsTo<User>,

    #[belongs_to(key = role_id, references = id)]
    pub(crate) role: toasty::BelongsTo<Role>,

    #[belongs_to(key = role_id, references = role_id)]
    pub(crate) role_menu: toasty::BelongsTo<RoleMenu>,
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

    #[belongs_to(key = role_id, references = id)]
    pub(crate) role: toasty::BelongsTo<Role>,

    #[belongs_to(key = menu_id, references = id)]
    pub(crate) menu: toasty::BelongsTo<Menu>,
}

// ==========================================
// 6. 字典类型模型 (sys_dict_type)
// ==========================================
#[derive(Debug, toasty::Model)]
pub(crate) struct DictType {

    /// 主键ID
    #[key]
    #[auto]
    pub(crate) id: u64,

    /// 字典名称（如：用户状态）
    pub(crate) dict_name: String,

    /// 字典类型/编码（如：sys_user_status，唯一索引）
    #[unique]
    pub(crate) dict_type: String,

    /// 状态（1:正常, 0:停用）
    pub(crate) status: i8,

    /// 备注信息
    pub(crate) remark: Option<String>,

    /// 创建时间
    pub(crate) created_at: jiff::Timestamp,

    /// 创建人
    pub(crate) created_by: Option<String>,

    /// 更新人
    pub(crate) updated_by: Option<String>,

    /// 更新信息
    pub(crate) updated_at: jiff::Timestamp,

    /// 优化：补充双向关联，允许从 DictType 一键 include 出对应的所有 DictData
    #[has_many]
    pub(crate) dict_data: toasty::HasMany<DictData>,
}

// ==========================================
// 7. 字典数据模型 (sys_dict_data)
// ==========================================
#[derive(Debug, toasty::Model)]
pub(crate) struct DictData {

    /// 主键ID
    #[key]
    #[auto]
    pub(crate) id: u64,

    /// 字典类型（对应类型表的 dict_type）
    #[index]
    pub(crate) dict_type_id: u64,

    /// 字典标签（前端显示的文本，如：正常、停用）
    pub(crate) dict_label: String,

    /// 字典键值（后端存储的值，如：1、0）
    #[index]
    pub(crate) dict_value: String,

    /// 排序号
    pub(crate) dict_sort: i32,

    /// 表格回显样式（如：primary, success, danger）
    pub(crate) list_class: Option<String>,

    /// 是否默认（Y:是, N:否）
    pub(crate) is_default: bool,

    /// 状态（1:正常, 0:停用）
    pub(crate) status: i8,

    /// 备注信息
    pub(crate) remark: Option<String>,

    /// 创建时间
    pub(crate) created_at: jiff::Timestamp,

    /// 创建人
    pub(crate) created_by: Option<String>,

    /// 更新时间
    pub(crate) updated_at: jiff::Timestamp,

    /// 更新人
    pub(crate) updated_by: Option<String>,

    /// 优化：显式声明属于 DictType，方便 toasty 执行 `.include()` 预加载
    #[belongs_to(key = dict_type_id, references = id)]
    pub(crate) dict_type: toasty::BelongsTo<DictType>,
}