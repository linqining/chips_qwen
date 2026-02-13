use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    pub balance: u64, // Current chip balance
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chip {
    pub id: String,
    pub denomination: u64, // Chip value
    pub quantity: u64,     // Number of chips of this denomination
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub from_user_id: Option<String>, // None if it's a chip creation transaction
    pub to_user_id: Option<String>,   // None if it's a chip destruction transaction
    pub chip_id: String,
    pub quantity: u64,
    pub amount: u64, // Total value (quantity * denomination)
    pub transaction_type: TransactionType,
    pub timestamp: DateTime<Utc>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TransactionType {
    Allocation,      // Allocating chips to user
    Distribution,    // Distributing chips between users
    Request,         // Requesting chips from admin
    Return,          // Returning chips to admin
    Adjustment,      // Administrative adjustment
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChipAllocationRequest {
    pub id: String,
    pub user_id: String,
    pub requested_chips: Vec<ChipRequest>,
    pub status: RequestStatus,
    pub requested_at: DateTime<Utc>,
    pub processed_at: Option<DateTime<Utc>>,
    pub processed_by: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChipRequest {
    pub chip_id: String,
    pub quantity: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RequestStatus {
    Pending,
    Approved,
    Rejected,
    Processed,
}