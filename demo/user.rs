use std::collections::HashMap;
use std::fmt;

/// User 用户结构体
#[derive(Debug, Clone)]
pub struct User {
    pub id: u32,
    pub name: String,
    pub email: String,
    pub age: u8,
}

impl User {
    /// 创建新用户
    pub fn new(id: u32, name: String, email: String, age: u8) -> Self {
        Self { id, name, email, age }
    }
    
    /// 获取用户信息
    pub fn info(&self) -> String {
        format!("User: {} ({}) - {}", self.name, self.email, self.age)
    }
}

impl fmt::Display for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}({})", self.name, self.id)
    }
}

/// UserManager 用户管理器
pub struct UserManager {
    users: HashMap<u32, User>,
    next_id: u32,
}

impl UserManager {
    pub fn new() -> Self {
        Self {
            users: HashMap::new(),
            next_id: 1,
        }
    }
    
    pub fn add_user(&mut self, name: String, email: String, age: u8) -> u32 {
        let id = self.next_id;
        let user = User::new(id, name, email, age);
        self.users.insert(id, user);
        self.next_id += 1;
        id
    }
    
    pub fn get_user(&self, id: u32) -> Option<&User> {
        self.users.get(&id)
    }
    
    pub fn search_by_name(&self, name: &str) -> Vec<&User> {
        self.users
            .values()
            .filter(|user| user.name.contains(name))
            .collect()
    }
}

fn main() {
    let mut manager = UserManager::new();
    
    // 添加用户
    let id1 = manager.add_user("Alice".to_string(), "alice@example.com".to_string(), 25);
    let id2 = manager.add_user("Bob".to_string(), "bob@example.com".to_string(), 30);
    
    // 查找用户
    if let Some(user) = manager.get_user(id1) {
        println!("Found: {}", user.info());
    }
    
    // 按名称搜索
    let results = manager.search_by_name("Alice");
    for user in results {
        println!("Search result: {}", user);
    }
}
