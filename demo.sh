#!/bin/bash

# CodeSea 演示脚本
# 这个脚本展示了如何使用 CodeSea 进行代码搜索

set -e

echo "🔍 CodeSea 演示"
echo "=================="
echo

# 设置环境变量
export OPENSSL_DIR=/opt/homebrew/opt/openssl@3
export OPENSSL_LIB_DIR=/opt/homebrew/opt/openssl@3/lib
export OPENSSL_INCLUDE_DIR=/opt/homebrew/opt/openssl@3/include

# 项目根目录
PROJECT_DIR="/Users/aaronmegs/workspace/rust/codesea-rs"
BINARY="$PROJECT_DIR/target/aarch64-apple-darwin/debug/codesea"

cd "$PROJECT_DIR"

echo "1. 检查项目状态..."
echo "   二进制文件: $BINARY"
echo "   数据库: ./data/codesea.db"
echo "   搜索索引: ./data/search_index"
echo

echo "2. 索引演示仓库..."
echo "   仓库路径: ./demo"
echo "   包含文件: Python, Rust, Go, JavaScript, Markdown"
$BINARY index ./demo
echo "   ✅ 索引完成"
echo

echo "3. 启动 Web 服务器..."
echo "   地址: http://127.0.0.1:8080"
$BINARY server &
SERVER_PID=$!
echo "   ✅ 服务器启动 (PID: $SERVER_PID)"
echo

# 等待服务器启动
sleep 2

echo "4. 测试 API 功能..."

echo "   📊 健康检查:"
curl -s "http://127.0.0.1:8080/health" | jq .
echo

echo "   🔍 搜索 'function':"
curl -s "http://127.0.0.1:8080/search?q=function&search_type=code" | jq '.results | length as $count | "找到 \($count) 个结果"'
echo

echo "   🔍 搜索 'Python':"
curl -s "http://127.0.0.1:8080/search?q=python&search_type=code" | jq '.results | length as $count | "找到 \($count) 个结果"'
echo

echo "   🔍 搜索 'struct':"
curl -s "http://127.0.0.1:8080/search?q=struct&search_type=code" | jq '.results | length as $count | "找到 \($count) 个结果"'
echo

echo "5. 数据库统计..."
echo "   仓库数量: $(sqlite3 ./data/codesea.db 'SELECT COUNT(*) FROM repositories;')"
echo "   文件数量: $(sqlite3 ./data/codesea.db 'SELECT COUNT(*) FROM code_files;')"
echo "   支持语言: $(sqlite3 ./data/codesea.db 'SELECT DISTINCT language FROM code_files;' | tr '\n' ', ' | sed 's/,$//')"
echo

echo "6. Web 界面..."
echo "   🌐 打开浏览器: http://127.0.0.1:8080"
echo "   📄 演示页面: file://$PROJECT_DIR/web/index.html"
echo

echo "✅ 演示完成！"
echo
echo "命令使用说明:"
echo "  - 索引仓库: $BINARY index <path>"
echo "  - 启动服务器: $BINARY server"
echo "  - 搜索代码: $BINARY search <query>"
echo "  - 查看帮助: $BINARY --help"
echo
echo "按 Ctrl+C 停止服务器..."

# 等待用户中断
trap "echo '停止服务器...'; kill $SERVER_PID 2>/dev/null; exit 0" INT
wait $SERVER_PID
