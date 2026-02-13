use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::models::{User, Chip, Transaction, ChipAllocationRequest, TransactionType, RequestStatus};
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct Database {
    users: Arc<RwLock<HashMap<String, User>>>,
    chips: Arc<RwLock<HashMap<String, Chip>>>,
    transactions: Arc<RwLock<Vec<Transaction>>>,
    requests: Arc<RwLock<HashMap<String, ChipAllocationRequest>>>,
}

impl Database {
    pub fn new() -> Self {
        Self {
            users: Arc::new(RwLock::new(HashMap::new())),
            chips: Arc::new(RwLock::new(HashMap::new())),
            transactions: Arc::new(RwLock::new(Vec::new())),
            requests: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn init_db(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Initialize with some default data
        let initial_users = vec![
            User {
                id: "1".to_string(),
                username: "admin".to_string(),
                email: "admin@example.com".to_string(),
                balance: 10000,
                created_at: Utc::now(),
            },
            User {
                id: "2".to_string(),
                username: "player1".to_string(),
                email: "player1@example.com".to_string(),
                balance: 1000,
                created_at: Utc::now(),
            },
        ];
        
        for user in initial_users {
            self.users.write().await.insert(user.id.clone(), user);
        }
        
        let initial_chips = vec![
            Chip {
                id: "1".to_string(),
                denomination: 1,
                quantity: 5000,
                created_at: Utc::now(),
            },
            Chip {
                id: "2".to_string(),
                denomination: 5,
                quantity: 2000,
                created_at: Utc::now(),
            },
            Chip {
                id: "3".to_string(),
                denomination: 25,
                quantity: 1000,
                created_at: Utc::now(),
            },
            Chip {
                id: "4".to_string(),
                denomination: 100,
                quantity: 500,
                created_at: Utc::now(),
            },
        ];
        
        for chip in initial_chips {
            self.chips.write().await.insert(chip.id.clone(), chip);
        }

        Ok(())
    }

    // User operations
    pub async fn create_user(&self, user: &User) -> Result<User, Box<dyn std::error::Error>> {
        self.users.write().await.insert(user.id.clone(), user.clone());
        Ok(user.clone())
    }

    pub async fn get_user(&self, id: &str) -> Result<Option<User>, Box<dyn std::error::Error>> {
        let users = self.users.read().await;
        Ok(users.get(id).cloned())
    }

    pub async fn get_all_users(&self) -> Result<Vec<User>, Box<dyn std::error::Error>> {
        let users = self.users.read().await;
        Ok(users.values().cloned().collect())
    }

    pub async fn update_user_balance(&self, id: &str, new_balance: u64) -> Result<User, Box<dyn std::error::Error>> {
        let mut users = self.users.write().await;
        if let Some(user) = users.get_mut(id) {
            user.balance = new_balance;
            Ok(user.clone())
        } else {
            Err("User not found".into())
        }
    }

    // Chip operations
    pub async fn create_chip(&self, chip: &Chip) -> Result<Chip, Box<dyn std::error::Error>> {
        self.chips.write().await.insert(chip.id.clone(), chip.clone());
        Ok(chip.clone())
    }

    pub async fn get_chip(&self, id: &str) -> Result<Option<Chip>, Box<dyn std::error::Error>> {
        let chips = self.chips.read().await;
        Ok(chips.get(id).cloned())
    }

    pub async fn get_all_chips(&self) -> Result<Vec<Chip>, Box<dyn std::error::Error>> {
        let chips = self.chips.read().await;
        Ok(chips.values().cloned().collect())
    }

    pub async fn update_chip_quantity(&self, id: &str, new_quantity: u64) -> Result<Chip, Box<dyn std::error::Error>> {
        let mut chips = self.chips.write().await;
        if let Some(chip) = chips.get_mut(id) {
            chip.quantity = new_quantity;
            Ok(chip.clone())
        } else {
            Err("Chip not found".into())
        }
    }

    // Transaction operations
    pub async fn create_transaction(&self, transaction: &Transaction) -> Result<Transaction, Box<dyn std::error::Error>> {
        self.transactions.write().await.push(transaction.clone());
        Ok(transaction.clone())
    }

    pub async fn get_all_transactions(&self) -> Result<Vec<Transaction>, Box<dyn std::error::Error>> {
        let transactions = self.transactions.read().await;
        Ok(transactions.clone())
    }

    // Request operations
    pub async fn create_request(&self, request: &ChipAllocationRequest) -> Result<ChipAllocationRequest, Box<dyn std::error::Error>> {
        self.requests.write().await.insert(request.id.clone(), request.clone());
        Ok(request.clone())
    }

    pub async fn get_all_requests(&self) -> Result<Vec<ChipAllocationRequest>, Box<dyn std::error::Error>> {
        let requests = self.requests.read().await;
        Ok(requests.values().cloned().collect())
    }

    pub async fn update_request_status(&self, id: &str, status: RequestStatus, processed_by: Option<String>) -> Result<ChipAllocationRequest, Box<dyn std::error::Error>> {
        let mut requests = self.requests.write().await;
        if let Some(request) = requests.get_mut(id) {
            request.status = status;
            request.processed_at = Some(Utc::now());
            request.processed_by = processed_by;
            Ok(request.clone())
        } else {
            Err("Request not found".into())
        }
    }
}