mod models;
mod error;
mod database;
mod auth;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::models::*;
use crate::error::AppError;
use crate::database::Database;
use crate::auth::{generate_token, UserId, AuthToken, Claims};

// Application state to hold our data
#[derive(Clone)]
struct AppState {
    db: Arc<Database>,
}

// Login request DTO
#[derive(Deserialize)]
struct LoginRequest {
    username: String,
    password: String, // In a real app, this would be hashed
}

// Login response DTO
#[derive(Serialize)]
struct LoginResponse {
    token: String,
    user_id: String,
    username: String,
}

// Login endpoint
async fn login(
    State(state): State<AppState>,
    Json(credentials): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    // In a real app, verify credentials against a database with hashed passwords
    // For this demo, we'll just verify that the user exists
    let user = state.db.get_all_users().await
        .map_err(|e| AppError::InternalServerError(format!("Failed to fetch users: {}", e)))?
        .into_iter()
        .find(|u| u.username == credentials.username);
    
    match user {
        Some(user) => {
            // Generate JWT token
            let token = generate_token(&user.id, &user.username)
                .map_err(|e| AppError::InternalServerError(format!("Failed to generate token: {}", e)))?;
            
            Ok(Json(LoginResponse {
                token,
                user_id: user.id,
                username: user.username,
            }))
        }
        None => Err(AppError::BadRequest("Invalid credentials".to_string())),
    }
}

#[tokio::main]
async fn main() {
    // Initialize in-memory database
    let db = Database::new();
    db.init_db().await.expect("Failed to initialize database");
    
    // Create initial data if needed
    let app_state = AppState {
        db: Arc::new(db),
    };

    let app = Router::new()
        .route("/auth/login", post(login))
        .route("/users", get(get_users).post(create_user))
        .route("/users/:id", get(get_user).put(update_user_balance))
        .route("/chips", get(get_chips).post(create_chip))
        .route("/chips/:id", get(get_chip))
        .route("/transactions", get(get_transactions).post(create_transaction))
        .route("/requests", get(get_requests).post(create_request))
        .route("/requests/:id/approve", post(approve_request))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}

// User endpoints
async fn get_users(State(state): State<AppState>) -> Result<Json<Vec<User>>, AppError> {
    let users = state.db.get_all_users().await
        .map_err(|e| AppError::InternalServerError(format!("Failed to fetch users: {}", e)))?;
    Ok(Json(users))
}

async fn create_user(
    State(state): State<AppState>,
    Json(user): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<User>), AppError> {
    let new_user = User {
        id: Uuid::new_v4().to_string(),
        username: user.username,
        email: user.email,
        balance: user.initial_balance.unwrap_or(0),
        created_at: Utc::now(),
    };
    
    let created_user = state.db.create_user(&new_user).await
        .map_err(|e| AppError::InternalServerError(format!("Failed to create user: {}", e)))?;
    Ok((StatusCode::CREATED, Json(created_user)))
}

async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<User>, AppError> {
    let user = state.db.get_user(&id).await
        .map_err(|e| AppError::InternalServerError(format!("Database error: {}", e)))?;
    
    user.ok_or_else(|| AppError::NotFound(format!("User with id {} not found", id)))
        .map(Json)
}

async fn update_user_balance(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(balance_update): Json<UpdateBalanceRequest>,
) -> Result<Json<User>, AppError> {
    let updated_user = state.db.update_user_balance(&id, balance_update.new_balance).await
        .map_err(|e| AppError::InternalServerError(format!("Failed to update user balance: {}", e)))?;
    Ok(Json(updated_user))
}

// Chip endpoints
async fn get_chips(State(state): State<AppState>) -> Result<Json<Vec<Chip>>, AppError> {
    let chips = state.db.get_all_chips().await
        .map_err(|e| AppError::InternalServerError(format!("Failed to fetch chips: {}", e)))?;
    Ok(Json(chips))
}

async fn create_chip(
    State(state): State<AppState>,
    Json(chip): Json<CreateChipRequest>,
) -> Result<(StatusCode, Json<Chip>), AppError> {
    let new_chip = Chip {
        id: Uuid::new_v4().to_string(),
        denomination: chip.denomination,
        quantity: chip.quantity,
        created_at: Utc::now(),
    };
    
    let created_chip = state.db.create_chip(&new_chip).await
        .map_err(|e| AppError::InternalServerError(format!("Failed to create chip: {}", e)))?;
    Ok((StatusCode::CREATED, Json(created_chip)))
}

async fn get_chip(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Chip>, AppError> {
    let chip = state.db.get_chip(&id).await
        .map_err(|e| AppError::InternalServerError(format!("Database error: {}", e)))?;
    
    chip.ok_or_else(|| AppError::NotFound(format!("Chip with id {} not found", id)))
        .map(Json)
}

// Transaction endpoints
async fn get_transactions(State(state): State<AppState>) -> Result<Json<Vec<Transaction>>, AppError> {
    let transactions = state.db.get_all_transactions().await
        .map_err(|e| AppError::InternalServerError(format!("Failed to fetch transactions: {}", e)))?;
    Ok(Json(transactions))
}

async fn create_transaction(
    State(state): State<AppState>,
    Json(transaction): Json<CreateTransactionRequest>,
) -> Result<(StatusCode, Json<Transaction>), AppError> {
    // Get the chip to get its denomination
    let chip = state.db.get_chip(&transaction.chip_id).await
        .map_err(|e| AppError::InternalServerError(format!("Database error: {}", e)))?
        .ok_or_else(|| AppError::NotFound("Chip not found".to_string()))?;
    let amount = transaction.quantity * chip.denomination;
    
    // Validate that users exist if specified
    if let Some(ref from_user_id) = transaction.from_user_id {
        let from_user = state.db.get_user(from_user_id).await
            .map_err(|e| AppError::InternalServerError(format!("Database error: {}", e)))?;
        if from_user.is_none() {
            return Err(AppError::BadRequest("From user not found".to_string()));
        }
    }
    
    if let Some(ref to_user_id) = transaction.to_user_id {
        let to_user = state.db.get_user(to_user_id).await
            .map_err(|e| AppError::InternalServerError(format!("Database error: {}", e)))?;
        if to_user.is_none() {
            return Err(AppError::BadRequest("To user not found".to_string()));
        }
    }
    
    let new_transaction = Transaction {
        id: Uuid::new_v4().to_string(),
        from_user_id: transaction.from_user_id,
        to_user_id: transaction.to_user_id,
        chip_id: transaction.chip_id,
        quantity: transaction.quantity,
        amount,
        transaction_type: transaction.transaction_type,
        timestamp: Utc::now(),
        notes: transaction.notes,
    };
    
    let created_transaction = state.db.create_transaction(&new_transaction).await
        .map_err(|e| AppError::InternalServerError(format!("Failed to create transaction: {}", e)))?;
    
    // Update user balances if applicable
    if let Some(to_user_id) = &created_transaction.to_user_id {
        let to_user = state.db.get_user(to_user_id).await
            .map_err(|e| AppError::InternalServerError(format!("Database error: {}", e)))?
            .ok_or_else(|| AppError::NotFound("To user not found".to_string()))?;
        
        let new_balance = to_user.balance + created_transaction.amount;
        state.db.update_user_balance(to_user_id, new_balance).await
            .map_err(|e| AppError::InternalServerError(format!("Failed to update user balance: {}", e)))?;
    }
    
    if let Some(from_user_id) = &created_transaction.from_user_id {
        let from_user = state.db.get_user(from_user_id).await
            .map_err(|e| AppError::InternalServerError(format!("Database error: {}", e)))?
            .ok_or_else(|| AppError::NotFound("From user not found".to_string()))?;
            
        if from_user.balance >= created_transaction.amount {
            let new_balance = from_user.balance - created_transaction.amount;
            state.db.update_user_balance(from_user_id, new_balance).await
                .map_err(|e| AppError::InternalServerError(format!("Failed to update user balance: {}", e)))?;
        } else {
            return Err(AppError::BadRequest("Insufficient funds".to_string())); // Insufficient funds
        }
    }
    
    Ok((StatusCode::CREATED, Json(created_transaction)))
}

// Request endpoints
async fn get_requests(State(state): State<AppState>) -> Result<Json<Vec<ChipAllocationRequest>>, AppError> {
    let requests = state.db.get_all_requests().await
        .map_err(|e| AppError::InternalServerError(format!("Failed to fetch requests: {}", e)))?;
    Ok(Json(requests))
}

async fn create_request(
    State(state): State<AppState>,
    Json(request): Json<CreateRequest>,
) -> Result<(StatusCode, Json<ChipAllocationRequest>), AppError> {
    // Validate user exists
    let user = state.db.get_user(&request.user_id).await
        .map_err(|e| AppError::InternalServerError(format!("Database error: {}", e)))?;
    if user.is_none() {
        return Err(AppError::BadRequest("User not found".to_string()));
    }
    
    let new_request = ChipAllocationRequest {
        id: Uuid::new_v4().to_string(),
        user_id: request.user_id,
        requested_chips: request.requested_chips,
        status: RequestStatus::Pending,
        requested_at: Utc::now(),
        processed_at: None,
        processed_by: None,
        notes: request.notes,
    };
    
    let created_request = state.db.create_request(&new_request).await
        .map_err(|e| AppError::InternalServerError(format!("Failed to create request: {}", e)))?;
    Ok((StatusCode::CREATED, Json(created_request)))
}

async fn approve_request(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ChipAllocationRequest>, AppError> {
    // Get the request
    let mut requests = state.db.get_all_requests().await
        .map_err(|e| AppError::InternalServerError(format!("Failed to fetch requests: {}", e)))?;
    
    let request = requests.iter_mut()
        .find(|r| r.id == id)
        .ok_or_else(|| AppError::NotFound("Request not found".to_string()))?;
    
    if request.status != RequestStatus::Pending {
        return Err(AppError::BadRequest("Request is not in pending status".to_string()));
    }
    
    // Update request status to approved
    let updated_request = state.db.update_request_status(&id, RequestStatus::Approved, Some("admin".to_string())).await
        .map_err(|e| AppError::InternalServerError(format!("Failed to update request status: {}", e)))?;
    
    // Process each chip request
    for chip_req in &updated_request.requested_chips {
        // Get the chip to check availability
        let chip = state.db.get_chip(&chip_req.chip_id).await
            .map_err(|e| AppError::InternalServerError(format!("Database error: {}", e)))?
            .ok_or_else(|| AppError::NotFound("Chip not found".to_string()))?;
        
        if chip.quantity < chip_req.quantity {
            return Err(AppError::BadRequest("Not enough chips available".to_string()));
        }
        
        // Update chip quantity
        let updated_chip = Chip {
            id: chip.id,
            denomination: chip.denomination,
            quantity: chip.quantity - chip_req.quantity,
            created_at: chip.created_at,
        };
        
        // TODO: Actually update chip quantity in DB (need to add update method)
        
        // Add to user's balance
        let user = state.db.get_user(&updated_request.user_id).await
            .map_err(|e| AppError::InternalServerError(format!("Database error: {}", e)))?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;
        
        let new_balance = user.balance + chip_req.quantity * chip.denomination;
        state.db.update_user_balance(&updated_request.user_id, new_balance).await
            .map_err(|e| AppError::InternalServerError(format!("Failed to update user balance: {}", e)))?;
        
        // Create a transaction record
        let transaction = Transaction {
            id: Uuid::new_v4().to_string(),
            from_user_id: None,
            to_user_id: Some(updated_request.user_id.clone()),
            chip_id: chip_req.chip_id.clone(),
            quantity: chip_req.quantity,
            amount: chip_req.quantity * chip.denomination,
            transaction_type: TransactionType::Allocation,
            timestamp: Utc::now(),
            notes: Some(format!("Allocation from approved request {}", updated_request.id)),
        };
        
        state.db.create_transaction(&transaction).await
            .map_err(|e| AppError::InternalServerError(format!("Failed to create transaction: {}", e)))?;
    }
    
    Ok(Json(updated_request))
}

// Request DTOs
#[derive(Deserialize)]
struct CreateUserRequest {
    username: String,
    email: String,
    #[serde(default)]
    initial_balance: Option<u64>,
}

#[derive(Deserialize)]
struct UpdateBalanceRequest {
    new_balance: u64,
}

#[derive(Deserialize)]
struct CreateChipRequest {
    denomination: u64,
    quantity: u64,
}

#[derive(Deserialize)]
struct CreateTransactionRequest {
    from_user_id: Option<String>,
    to_user_id: Option<String>,
    chip_id: String,
    quantity: u64,
    transaction_type: TransactionType,
    #[serde(default)]
    notes: Option<String>,
}

#[derive(Deserialize)]
struct CreateRequest {
    user_id: String,
    requested_chips: Vec<ChipRequest>,
    #[serde(default)]
    notes: Option<String>,
}
