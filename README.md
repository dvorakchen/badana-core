# Badana Core

基于 WebAssembly 的插件化 Admin 后端。

插件通过 WASM 运行时动态加载，核心只提供认证、路由和数据库基础设施，业务逻辑全部由插件实现。

## 技术栈

| 组件 | 选型 |
|---|---|
| Web 框架 | Axum 0.8 |
| 异步运行时 | Tokio |
| 日志 / 追踪 | Tracing |
| 数据库 | PostgreSQL + SQLx 0.9 |
| 身份认证 | JWT（httpOnly Cookie） |
| 插件系统 | WebAssembly |

## 快速开始

```bash
# 启动数据库
podman run -d --name postgres \
  -e POSTGRES_USER=adman \
  -e POSTGRES_PASSWORD=password \
  -e POSTGRES_DB=local \
  -p 5432:5432 \
  postgres:17

# 配置
cp .env.example .env   # 按需修改

# 启动
cargo run
```

首次启动自动执行迁移并插入测试用户 `test / test@example.com / password123`。

## 项目结构

```
src/
  main.rs              — 入口
  config.rs            — 配置加载
  db.rs                — 连接池 + 迁移 + 种子数据
  errors.rs            — 错误处理
  routes.rs            — 路由 + CORS
  models/user.rs       — 用户模型
  handlers/auth.rs     — 登录认证
  middleware/auth.rs   — JWT 中间件
```

## 许可证

MIT
