# Rust Todo 应用

一个功能完善的 Todo 应用，使用 Rust 技术栈构建。

## 技术栈

- **后端框架**: Axum 0.7
- **数据库**: SQLx + SQLite
- **模板引擎**: Askama（编译时类型安全）
- **前端样式**: Tailwind CSS (CDN)
- **序列化**: Serde
- **异步运行时**: Tokio

## 功能特性

✅ **基础 CRUD**
- 创建、查看、更新、删除待办事项

✅ **状态管理**
- 标记完成/未完成状态
- 一键切换完成状态

✅ **扩展功能**
- 三级优先级（低、中、高）
- 截止日期设置
- 分类标签
- 逾期提醒
- 分类筛选
- 统计面板

## 项目结构

```
rust-todo/
├── src/
│   ├── main.rs           # 主程序入口
│   ├── db/
│   │   ├── mod.rs        # 数据库初始化
│   │   └── operations.rs # CRUD 操作
│   ├── handlers/
│   │   └── mod.rs        # HTTP 请求处理器
│   └── models/
│       ├── mod.rs
│       └── todo.rs       # 数据模型
├── templates/            # Askama 模板
│   ├── base.html         # 基础布局
│   ├── index.html        # 主页
│   └── edit.html         # 编辑页
├── migrations/           # 数据库迁移
│   └── 001_create_todos_table.sql
└── Cargo.toml
```

## 快速开始

### 1. 安装依赖

确保已安装 Rust（1.70+）:

```bash
rustc --version
```

### 2. 构建项目

```bash
cargo build --release
```

### 3. 运行应用

```bash
cargo run
```

服务器将在 `http://127.0.0.1:3000` 启动。

### 4. 访问应用

在浏览器中打开 http://127.0.0.1:3000

## 环境变量

可以通过环境变量自定义配置：

```bash
# 数据库路径（默认: sqlite:todos.db）
DATABASE_URL=sqlite:./data/todos.db cargo run

# 日志级别
RUST_LOG=debug cargo run
```

## API 端点

| 方法 | 路径 | 描述 |
|------|------|------|
| GET | `/` | 主页（任务列表） |
| POST | `/todos` | 创建新任务 |
| GET | `/todos/:id/edit` | 编辑页面 |
| POST | `/todos/:id` | 更新任务 |
| POST | `/todos/:id/toggle` | 切换完成状态 |
| DELETE | `/todos/:id` | 删除任务 |

## 数据库结构

```sql
CREATE TABLE todos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    description TEXT,
    completed BOOLEAN NOT NULL DEFAULT 0,
    priority INTEGER NOT NULL DEFAULT 0,
    category TEXT,
    due_date TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
```

## 开发说明

### 热重载

安装 `cargo-watch` 实现热重载：

```bash
cargo install cargo-watch
cargo watch -x run
```

### 运行测试

```bash
cargo test
```

### 代码格式化

```bash
cargo fmt
```

### 代码检查

```bash
cargo clippy
```

## 特色功能

1. **编译时类型安全**: Askama 模板在编译时检查，避免运行时错误
2. **零成本抽象**: 使用 Rust 的性能优势
3. **响应式设计**: Tailwind CSS 提供现代化的 UI
4. **智能排序**: 未完成任务按优先级排序，已完成任务排在后面
5. **实时状态更新**: 使用 JavaScript fetch API 进行无刷新更新

## 许可证

MIT License
