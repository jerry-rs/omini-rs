-- ==========================================
-- 建表语句（SQLite）
-- ==========================================

-- 1. 用户表 (sys_user)
-- UserStatus 枚举: Locked=0, Disabled=-1, Normal=1 (注意与常见习惯不同，按代码定义)
CREATE TABLE IF NOT EXISTS sys_user (
                                        id          INTEGER PRIMARY KEY AUTOINCREMENT,
                                        uid         TEXT    NOT NULL UNIQUE,
                                        username    TEXT    NOT NULL UNIQUE,
                                        password    TEXT    NOT NULL,                  -- argon2id 哈希
                                        nickname    TEXT,
                                        avatar      TEXT,
                                        email       TEXT,
                                        phone       TEXT,
                                        status      INTEGER NOT NULL DEFAULT 1,        -- 1:Normal, -1:Disabled, 0:Locked
                                        created_at  TEXT    NOT NULL,                  -- ISO 8601 时间戳
                                        created_by  TEXT,                              -- User.uid
                                        updated_at  TEXT    NOT NULL,
                                        updated_by  TEXT,
                                        deleted_at  TEXT,
                                        deleted_by  TEXT,
                                        login_ip    TEXT,
                                        login_at    TEXT
);

-- 2. 角色表 (sys_role)
CREATE TABLE IF NOT EXISTS sys_role (
                                        id          INTEGER PRIMARY KEY AUTOINCREMENT,
                                        rid         TEXT    NOT NULL UNIQUE,
                                        role_name   TEXT    NOT NULL,
                                        role_code   TEXT    NOT NULL UNIQUE,
                                        sort        INTEGER NOT NULL DEFAULT 0,
                                        status      INTEGER NOT NULL DEFAULT 1,        -- 1:正常, 0:停用
                                        remark      TEXT,
                                        created_at  TEXT    NOT NULL,
                                        created_by  TEXT,
                                        updated_at  TEXT    NOT NULL,
                                        updated_by  TEXT,
                                        deleted_at  TEXT,
                                        deleted_by  TEXT
);

-- 3. 菜单/权限表 (sys_menu)
-- MenuType 枚举: Directory=1, Menu=2, Button=3
CREATE TABLE IF NOT EXISTS sys_menu (
                                        id          INTEGER PRIMARY KEY AUTOINCREMENT,
                                        parent_id   INTEGER,                           -- 顶级为 NULL
                                        menu_name   TEXT    NOT NULL,
                                        menu_type   INTEGER NOT NULL,                  -- 1:目录, 2:菜单, 3:按钮
                                        menu_path   TEXT,
                                        component   TEXT,
                                        perms       TEXT,
                                        icon        TEXT,
                                        sort        INTEGER NOT NULL DEFAULT 0,
                                        status      INTEGER NOT NULL DEFAULT 1,        -- 1:显示, 0:隐藏/禁用
                                        created_at  TEXT    NOT NULL,
                                        created_by  TEXT,
                                        updated_at  TEXT    NOT NULL,
                                        updated_by  TEXT,
                                        deleted_at  TEXT,
                                        deleted_by  TEXT,
                                        FOREIGN KEY (parent_id) REFERENCES sys_menu(id)
    );

-- 4. 用户-角色中间表 (sys_user_role)
CREATE TABLE IF NOT EXISTS sys_user_role (
                                             user_id    INTEGER NOT NULL,
                                             role_id    INTEGER NOT NULL,
                                             created_at TEXT    NOT NULL,
                                             created_by TEXT,
                                             PRIMARY KEY (user_id, role_id),
    FOREIGN KEY (user_id) REFERENCES sys_user(id),
    FOREIGN KEY (role_id) REFERENCES sys_role(id)
    );

-- 5. 角色-菜单中间表 (sys_role_menu)
CREATE TABLE IF NOT EXISTS sys_role_menu (
                                             role_id    INTEGER NOT NULL,
                                             menu_id    INTEGER NOT NULL,
                                             created_at TEXT    NOT NULL,
                                             created_by TEXT,
                                             PRIMARY KEY (role_id, menu_id),
    FOREIGN KEY (role_id) REFERENCES sys_role(id),
    FOREIGN KEY (menu_id) REFERENCES sys_menu(id)
    );

-- 6. 字典类型表 (sys_dict_type)
-- DictTypeStatus 枚举: Normal=1, Disabled=0
CREATE TABLE IF NOT EXISTS sys_dict_type (
                                             id          INTEGER PRIMARY KEY AUTOINCREMENT,
                                             dict_name   TEXT    NOT NULL,
                                             dict_type   TEXT    NOT NULL UNIQUE,
                                             status      INTEGER NOT NULL DEFAULT 1,        -- 1:Normal, 0:Disabled
                                             remark      TEXT,
                                             created_at  TEXT    NOT NULL,
                                             created_by  TEXT,
                                             updated_at  TEXT    NOT NULL,
                                             updated_by  TEXT
);

-- 7. 字典数据表 (sys_dict_data)
CREATE TABLE IF NOT EXISTS sys_dict_data (
                                             id           INTEGER PRIMARY KEY AUTOINCREMENT,
                                             dict_type_id INTEGER NOT NULL,
                                             dict_label   TEXT    NOT NULL,
                                             dict_value   TEXT    NOT NULL,
                                             dict_sort    INTEGER NOT NULL DEFAULT 0,
                                             list_class   TEXT,                             -- 表格回显样式
                                             is_default   INTEGER NOT NULL DEFAULT 0,       -- 0:否, 1:是
                                             status       INTEGER NOT NULL DEFAULT 1,       -- 1:正常, 0:停用
                                             remark       TEXT,
                                             created_at   TEXT    NOT NULL,
                                             created_by   TEXT,
                                             updated_at   TEXT    NOT NULL,
                                             updated_by   TEXT,
                                             FOREIGN KEY (dict_type_id) REFERENCES sys_dict_type(id)
    );

-- ==========================================
-- 初始数据
-- ==========================================

-- 管理员用户 (status: 1 = Normal)
-- 密码请替换为真实 argon2id 哈希，示例为占位符
INSERT INTO sys_user (uid, username, password, nickname, status, created_at, updated_at)
VALUES ('usr_admin_001', 'admin', '$argon2id$v=19$m=65536,t=3,p=4$<salt>$<hash>', '系统管理员', 1,
        '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00');

-- 超级管理员角色 (status: 1)
INSERT INTO sys_role (rid, role_name, role_code, sort, status, created_at, updated_at)
VALUES ('role_admin_001', '超级管理员', 'ROLE_ADMIN', 1, 1,
        '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00');

-- 用户-角色关联
INSERT INTO sys_user_role (user_id, role_id, created_at)
SELECT u.id, r.id, '2026-05-28T10:00:00+08:00'
FROM sys_user u, sys_role r
WHERE u.uid = 'usr_admin_001' AND r.rid = 'role_admin_001';

-- 菜单数据（menu_type: 1=目录, 2=菜单, 3=按钮）
INSERT INTO sys_menu (id, parent_id, menu_name, menu_type, menu_path, component, perms, icon, sort, status, created_at, updated_at)
VALUES
    (1, NULL, '系统管理', 1, '/system', NULL, NULL, 'system', 1, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
    (2, 1,    '用户管理', 2, '/system/user', 'system/user/index', NULL, 'user', 2, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
    (3, 1,    '角色管理', 2, '/system/role', 'system/role/index', NULL, 'role', 3, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
    (4, 1,    '菜单管理', 2, '/system/menu', 'system/menu/index', NULL, 'menu', 4, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
-- 用户管理按钮
    (5, 2,    '新增用户', 3, NULL, NULL, 'sys:user:add', NULL, 10, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
    (6, 2,    '修改用户', 3, NULL, NULL, 'sys:user:edit', NULL, 11, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
    (7, 2,    '删除用户', 3, NULL, NULL, 'sys:user:delete', NULL, 12, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
-- 角色管理按钮
    (8, 3,    '新增角色', 3, NULL, NULL, 'sys:role:add', NULL, 10, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
    (9, 3,    '修改角色', 3, NULL, NULL, 'sys:role:edit', NULL, 11, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
    (10, 3,   '删除角色', 3, NULL, NULL, 'sys:role:delete', NULL, 12, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
-- 菜单管理按钮
    (11, 4,   '新增菜单', 3, NULL, NULL, 'sys:menu:add', NULL, 10, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
    (12, 4,   '修改菜单', 3, NULL, NULL, 'sys:menu:edit', NULL, 11, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'),
    (13, 4,   '删除菜单', 3, NULL, NULL, 'sys:menu:delete', NULL, 12, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00');

-- 为超级管理员角色分配所有菜单
INSERT INTO sys_role_menu (role_id, menu_id, created_at)
SELECT r.id, m.id, '2026-05-28T10:00:00+08:00'
FROM sys_role r, sys_menu m
WHERE r.rid = 'role_admin_001' AND m.deleted_at IS NULL;

-- 字典类型：用户状态 (status: 1 = Normal)
INSERT INTO sys_dict_type (dict_name, dict_type, status, created_at, updated_at)
VALUES ('用户状态', 'sys_user_status', 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00');

-- 字典数据：用户状态（枚举值：Normal=1, Disabled=-1, Locked=0）
-- 注意：这里按 Rust 枚举定义存储，与常见顺序不同，如有需要可调整
INSERT INTO sys_dict_data (dict_type_id, dict_label, dict_value, dict_sort, list_class, is_default, status, created_at, updated_at)
SELECT dt.id, '正常', '1', 1, 'success', 1, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'
FROM sys_dict_type dt WHERE dt.dict_type = 'sys_user_status'
UNION ALL
SELECT dt.id, '停用', '-1', 2, 'info', 0, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'
FROM sys_dict_type dt WHERE dt.dict_type = 'sys_user_status'
UNION ALL
SELECT dt.id, '锁定', '0', 3, 'danger', 0, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'
FROM sys_dict_type dt WHERE dt.dict_type = 'sys_user_status';

-- 字典类型：通用状态
INSERT INTO sys_dict_type (dict_name, dict_type, status, created_at, updated_at)
VALUES ('通用状态', 'sys_common_status', 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00');

INSERT INTO sys_dict_data (dict_type_id, dict_label, dict_value, dict_sort, list_class, is_default, status, created_at, updated_at)
SELECT dt.id, '正常', '1', 1, 'success', 1, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'
FROM sys_dict_type dt WHERE dt.dict_type = 'sys_common_status'
UNION ALL
SELECT dt.id, '停用', '0', 2, 'info', 0, 1, '2026-05-28T10:00:00+08:00', '2026-05-28T10:00:00+08:00'
FROM sys_dict_type dt WHERE dt.dict_type = 'sys_common_status';