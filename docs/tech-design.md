# VideoHub Backend Rust 重构技术方案

## 1. 项目概述

### 1.1 目标
将现有 Python FastAPI 后端重构为 Rust 实现，保持前端 API 完全兼容。

### 1.2 核心要求
- **API 兼容性**：所有端点、请求/响应格式与现有 Python 版本完全一致
- **功能等价**：支持所有现有功能（上传、流式传输、转码、缩略图生成）
- **性能优化**：利用 Rust 的零成本抽象提升性能

---

## 2. 技术栈选型

### 2.1 核心框架

| 组件 | 选择 | 版本 | 说明 |
|------|------|------|------|
| Web 框架 | **Axum** | 0.7.x | 基于 Tokio/Hyper，生态成熟，支持 Tower 中间件 |
| 运行时 | **Tokio** | 1.x | 异步运行时，多线程调度 |
| 序列化 | **serde** | 1.x | JSON 序列化/反序列化 |
| 配置管理 | **config** | 0.14 | 多源配置（环境变量、文件） |
| 日志/追踪 | **tracing** | 0.1 | 结构化日志和分布式追踪 |

### 2.2 数据持久化

| 组件 | 选择 | 说明 |
|------|------|------|
| 数据库驱动 | **sqlx** | 异步 SQLite，编译时查询检查 |
| 迁移工具 | **sqlx-cli** | 数据库迁移管理 |

### 2.3 文件处理

| 组件 | 选择 | 说明 |
|------|------|------|
| Multipart 解析 | **multer** | 文件上传处理（Axum 集成） |
| 文件系统 | **tokio::fs** | 异步文件操作 |
| 临时文件 | **tempfile** | 临时文件/目录管理 |

### 2.4 媒体处理

| 组件 | 选择 | 说明 |
|------|------|------|
| FFmpeg 调用 | **tokio::process** | 异步命令行调用 |

**决策理由**：
1. FFmpeg API 绑定复杂且版本依赖严格
2. Python 版本也是通过命令行调用
3. 命令行方式更稳定、可控

### 2.5 错误处理

| 模式 | 选择 |
|------|------|
| 错误类型 | 自定义 `AppError` enum |
| 传播方式 | `thiserror` 派生宏 |
| HTTP 映射 | `IntoResponse` 实现 |

---

## 3. 项目架构设计

### 3.1 目录结构

```
/home/zxx/video-site-rust/
├── Cargo.toml              # 工作区配置
├── Cargo.lock
├── .env                    # 环境变量
├── .env.example            # 环境变量模板
├── migrations/             # 数据库迁移文件
│   ├── 001_init.sql
│   └── 002_add_indexes.sql
├── src/
│   ├── main.rs             # 入口
│   ├── lib.rs              # 库根
│   ├── config.rs           # 配置管理
│   ├── error.rs            # 错误定义
│   ├── app_state.rs        # 应用状态
│   ├── db/
│   │   ├── mod.rs          # 数据库模块
│   │   ├── connection.rs   # 连接池
│   │   ├── models.rs       # 数据模型
│   │   └── queries.rs      # 查询方法
│   ├── routes/
│   │   ├── mod.rs          # 路由聚合
│   │   ├── health.rs       # 健康检查
│   │   └── videos.rs       # 视频相关路由
│   ├── handlers/
│   │   ├── mod.rs
│   │   └── videos.rs       # 请求处理器
│   ├── services/
│   │   ├── mod.rs
│   │   ├── video.rs        # 视频业务逻辑
│   │   ├── upload.rs       # 上传处理
│   │   ├── stream.rs       # 流式传输
│   │   └── ffmpeg.rs       # FFmpeg 操作
│   ├── models/
│   │   ├── mod.rs
│   │   ├── video.rs         # 视频领域模型
│   │   ├── request.rs       # 请求 DTO
│   │   └── response.rs      # 响应 DTO
│   ├── utils/
│   │   ├── mod.rs
│   │   ├── validation.rs   # 验证工具
│   │   ├── fs.rs           # 文件系统工具
│   │   └── range.rs        # HTTP Range 解析
│   └── middleware/
│       ├── mod.rs
│       ├── cors.rs         # CORS 中间件
│       └── logging.rs      # 日志中间件
├── tests/                  # 测试
│   ├── integration/
│   └── unit/
└── docs/
    └── api.md              # API 文档
```

### 3.2 核心模块说明

#### 3.2.1 配置管理 (`config.rs`)

配置优先级（高到低）：
1. 环境变量（`VIDEOHUB__SERVER__PORT=8080`）
2. `.env` 文件
3. `config.yaml` 文件
4. 默认值

#### 3.2.2 错误处理 (`error.rs`)

统一错误类型 `AppError`，自动映射到 HTTP 响应。

#### 3.2.3 数据库模型 (`db/models.rs`)

使用 `sqlx::FromRow` 派生宏，与 SQLite 表结构对应。

#### 3.2.4 视频流服务 (`services/stream.rs`)

支持 HTTP Range 请求，1MB 分块异步读取。

---

## 4. API 端点映射

### 4.1 端点列表

| 端点 | 方法 | 说明 |
|------|------|------|
| `/api/health` | GET | 健康检查 |
| `/api/videos` | GET | 视频列表（分页） |
| `/api/videos` | POST | 上传视频（整体） |
| `/api/videos/{id}` | GET | 视频详情 |
| `/api/videos/{id}` | DELETE | 删除视频 |
| `/api/videos/{id}/stream` | GET | 流式播放 |
| `/api/videos/{id}/download` | GET | 下载视频 |
| `/api/videos/{id}/thumbnail` | GET | 获取缩略图 |
| `/api/videos/upload/chunk` | POST | 分片上传 |
| `/api/videos/upload/merge` | POST | 合并分片 |

### 4.2 请求/响应格式

保持与 Python 版本完全一致，确保前端无需修改。

---

## 5. 数据库设计

### 5.1 表结构

使用与 Python 版本相同的 SQLite 表结构：

```sql
CREATE TABLE IF NOT EXISTS videos (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    title         TEXT    NOT NULL,
    filename      TEXT    NOT NULL,
    storage_path  TEXT    NOT NULL,
    playback_path TEXT    DEFAULT NULL,
    thumbnail_path TEXT   DEFAULT NULL,
    mime_type     TEXT    NOT NULL,
    file_size     INTEGER NOT NULL,
    duration      REAL    DEFAULT 0,
    resolution    TEXT    DEFAULT '',
    sample_aspect_ratio TEXT DEFAULT '',
    display_aspect_ratio TEXT DEFAULT '',
    rotation      INTEGER DEFAULT 0,
    display_width INTEGER DEFAULT 0,
    display_height INTEGER DEFAULT 0,
    final_display_aspect_ratio TEXT DEFAULT '',
    codec         TEXT    DEFAULT '',
    created_at    TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_videos_created_at ON videos(created_at DESC);
```

### 5.2 迁移策略

使用 `sqlx-cli` 管理数据库迁移，与 Python 版本的数据库文件兼容。

---

## 6. 媒体处理

### 6.1 FFmpeg 集成

通过 `tokio::process` 异步调用 FFmpeg 命令行工具：

- **视频元信息探测**：`ffprobe -print_format json`
- **缩略图生成**：`ffmpeg -vf scale=320:-1`
- **播放副本生成**：根据元数据决定是否转码

### 6.2 元数据处理

解析 ffprobe 输出的 JSON，提取：
- 时长、分辨率、编码格式
- SAR/DAR（采样/显示宽高比）
- 旋转角度
- 计算最终显示尺寸

---

## 7. 性能优化策略

### 7.1 异步 I/O

- 使用 `tokio::fs` 进行异步文件操作
- 流式读取/写入，避免加载大文件到内存

### 7.2 流式传输优化

- HTTP Range 请求支持
- 1MB 分块异步读取
- 零拷贝传输（尽可能）

### 7.3 数据库优化

- 使用连接池（`sqlx::Pool`）
- 编译时查询检查（`query_as!` 宏）
- 适当索引（`idx_videos_created_at`）

---

## 8. 安全考虑

### 8.1 输入验证

- 文件类型白名单（MIME + 扩展名）
- 文件名清理（防止路径遍历）
- 文件大小限制

### 8.2 资源限制

- 上传/转码超时控制
- 内存使用限制（流式处理）
- 磁盘空间监控

### 8.3 CORS 配置

- 开发模式：允许所有来源
- 生产模式：配置特定白名单

---

## 9. 部署与运维

### 9.1 构建配置

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

### 9.2 运行方式

```bash
# 开发模式
cargo run

# 生产模式
./target/release/video-site-rust

# 指定配置文件
./video-site-rust --config config.yaml
```

### 9.3 静态文件服务

- 生产模式：从 `frontend/dist` 提供静态文件
- SPA 回退：非 `/api` 路径返回 `index.html`

---

## 10. 风险与缓解

### 10.1 技术风险

| 风险 | 影响 | 缓解措施 |
|------|------|----------|
| sqlx 编译时检查限制 | 中 | 使用 `query_as` 动态查询作为备选 |
| FFmpeg 命令行不稳定 | 中 | 完善的错误处理和重试机制 |
| 大文件上传内存占用 | 高 | 强制使用流式处理，限制文件大小 |

### 10.2 进度风险

| 风险 | 缓解措施 |
|------|----------|
| 功能复杂度高 | 分阶段交付，核心功能优先 |
| 测试覆盖不足 | 强制单元测试 + 集成测试 |
| 文档不完善 | 代码即文档 + 自动化文档生成 |

---

## 11. 附录

### 11.1 术语表

| 术语 | 说明 |
|------|------|
| ADR | Architecture Decision Record，架构决策记录 |
| CRUD | Create, Read, Update, Delete，增删改查 |
| FFI | Foreign Function Interface，外部函数接口 |
| ORM | Object-Relational Mapping，对象关系映射 |
| SAR | Sample Aspect Ratio，采样宽高比 |
| SPA | Single Page Application，单页应用 |
| SQLx | Rust 异步 SQL 库 |
| TLS | Transport Layer Security，传输层安全 |

### 11.2 参考资料

- [Axum 文档](https://docs.rs/axum)
- [sqlx 文档](https://docs.rs/sqlx)
- [Tokio 文档](https://docs.rs/tokio)
- [FFmpeg 文档](https://ffmpeg.org/documentation.html)

---

*文档版本: 1.0*
*最后更新: 2026-03-15*
