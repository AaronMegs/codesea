# 🔍 CodeSea

一个使用 Rust 实现的类似 GitHub 的代码搜索引擎

## 功能特性

- 🔍 **代码搜索**: 在代码内容中进行全文搜索
- 📁 **仓库搜索**: 按名称和描述搜索代码仓库
- 📄 **文件搜索**: 按文件名搜索文件
- 🌐 **RESTful API**: 提供完整的 HTTP API 接口
- ⚡ **高性能**: 基于 Rust 构建，使用 Tantivy 搜索引擎
- 💾 **数据持久化**: 支持 SQLite 和 PostgreSQL 数据库
- 🔧 **可配置**: 灵活的配置选项

## 快速开始

### 安装

确保您已安装 Rust (1.70+):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

克隆项目：

```bash
# CNB
git clone https://cnb.cool/aodoo/codesea.git
cd codesea

# Github
git clone https://github.com/aaronmegs/codesea.git
cd codesea
```

### 构建

```bash
cargo build --release
```

### 配置

复制示例配置文件并根据需要修改：

```bash
cp config.toml.example config.toml
```

### 使用

#### 1. 索引代码仓库

```bash
# 索引本地代码仓库
cargo run -- index /path/to/your/repository --name "my-project"

# 索引当前项目
cargo run -- index . --name "codesea"
```

#### 2. 启动 Web 服务器

```bash
cargo run -- server --port 8080 --host 127.0.0.1
```

#### 3. 搜索代码

使用命令行搜索：

```bash
# 搜索代码
cargo run -- search "function main" --type code --limit 10

# 搜索仓库
cargo run -- search "rust search" --type repo --limit 5

# 搜索文件
cargo run -- search "main.rs" --type file --limit 10
```

使用 HTTP API：

```bash
# 代码搜索
curl "http://localhost:8080/search?q=function%20main&type=code&limit=10"

# 仓库搜索
curl "http://localhost:8080/search?q=rust&type=repository&limit=5"

# 文件搜索
curl "http://localhost:8080/search?q=main.rs&type=file&limit=10"
```

## API 文档

### 搜索端点

**GET** `/search`

查询参数：
- `q` (必需): 搜索查询字符串
- `type` (可选): 搜索类型 (`code`, `repository`, `file`)，默认为 `code`
- `language` (可选): 过滤特定编程语言
- `repository` (可选): 过滤特定仓库
- `limit` (可选): 返回结果数量限制，默认为 10，最大为 100
- `offset` (可选): 分页偏移量

响应示例：

```json
{
  "query": "function main",
  "search_type": "code",
  "total_count": 42,
  "results": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "repository_name": "my-project",
      "file_path": "src/main.rs",
      "content_snippet": "fn main() {",
      "line_number": 10,
      "score": 0.95,
      "language": "Rust"
    }
  ]
}
```

### 健康检查

**GET** `/health`

返回服务状态信息。

## 支持的编程语言

- Rust
- Python
- JavaScript/TypeScript
- Java
- C/C++
- Go
- Ruby
- PHP
- Swift
- Kotlin
- 以及更多...

## 架构

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Web Client    │────│   HTTP API      │────│   Search Engine │
└─────────────────┘    └─────────────────┘    └─────────────────┘
                              │                       │
                              │                       │
                       ┌─────────────────┐    ┌─────────────────┐
                       │    Database     │    │   File Indexer  │
                       └─────────────────┘    └─────────────────┘
```

### 核心组件

- **HTTP API**: 基于 Axum 的 Web 服务器
- **搜索引擎**: 使用 Tantivy 全文搜索
- **数据库**: SQLx + SQLite/PostgreSQL
- **索引器**: 文件系统遍历和内容索引
- **语言检测**: 基于文件扩展名的智能语言识别

## 开发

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

### 开发服务器

```bash
# 以开发模式运行，启用热重载
cargo watch -x "run -- server"
```

## 贡献

欢迎贡献代码！请遵循以下步骤：

1. Fork 项目
2. 创建功能分支 (`git checkout -b feature/amazing-feature`)
3. 提交更改 (`git commit -m 'Add some amazing feature'`)
4. 推送到分支 (`git push origin feature/amazing-feature`)
5. 创建 Pull Request

## 许可证

本项目采用 MIT 许可证 - 查看 [LICENSE](LICENSE) 文件了解详情。

## 相关项目

- [GitHub Search API](https://docs.github.com/en/rest/search)
- [Tantivy](https://github.com/quickwit-oss/tantivy) - Rust 全文搜索引擎
- [ripgrep](https://github.com/BurntSushi/ripgrep) - 快速文本搜索工具

## 待办事项

- [ ] 支持更多 Git 托管服务 API 集成
- [ ] 添加语法高亮支持
- [ ] 实现增量索引更新
- [ ] 添加 Web UI 界面
- [ ] 支持 Docker 部署
- [ ] 添加搜索历史和用户偏好设置
- [ ] 实现搜索结果排序优化
- [ ] 添加集群支持
