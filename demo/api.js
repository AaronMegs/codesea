const express = require('express');
const cors = require('cors');
const { v4: uuidv4 } = require('uuid');

// API 服务器
class ApiServer {
    constructor(port = 3000) {
        this.app = express();
        this.port = port;
        this.data = new Map();
        this.setupMiddleware();
        this.setupRoutes();
    }
    
    setupMiddleware() {
        this.app.use(cors());
        this.app.use(express.json());
        this.app.use(express.urlencoded({ extended: true }));
    }
    
    setupRoutes() {
        // 健康检查
        this.app.get('/health', (req, res) => {
            res.json({ status: 'OK', timestamp: new Date().toISOString() });
        });
        
        // 获取所有数据
        this.app.get('/api/items', (req, res) => {
            const items = Array.from(this.data.values());
            res.json({ items, count: items.length });
        });
        
        // 创建新项目
        this.app.post('/api/items', (req, res) => {
            const { name, description } = req.body;
            
            if (!name) {
                return res.status(400).json({ error: 'Name is required' });
            }
            
            const id = uuidv4();
            const item = {
                id,
                name,
                description: description || '',
                created: new Date().toISOString()
            };
            
            this.data.set(id, item);
            res.status(201).json(item);
        });
        
        // 获取单个项目
        this.app.get('/api/items/:id', (req, res) => {
            const item = this.data.get(req.params.id);
            if (!item) {
                return res.status(404).json({ error: 'Item not found' });
            }
            res.json(item);
        });
        
        // 搜索功能
        this.app.get('/api/search', (req, res) => {
            const { q } = req.query;
            if (!q) {
                return res.status(400).json({ error: 'Query parameter q is required' });
            }
            
            const results = Array.from(this.data.values())
                .filter(item => 
                    item.name.toLowerCase().includes(q.toLowerCase()) ||
                    item.description.toLowerCase().includes(q.toLowerCase())
                );
                
            res.json({ results, query: q, count: results.length });
        });
    }
    
    start() {
        this.app.listen(this.port, () => {
            console.log(`API Server running on http://localhost:${this.port}`);
        });
    }
}

// 启动服务器
if (require.main === module) {
    const server = new ApiServer();
    server.start();
}

module.exports = ApiServer;
