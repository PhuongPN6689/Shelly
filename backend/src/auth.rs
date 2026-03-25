use axum::{
    extract::{State, Json},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use crate::AppState;
use bcrypt::{hash, verify, DEFAULT_COST};
use jsonwebtoken::{encode, Header, EncodingKey};
use uuid::Uuid;
use sqlx::Row;

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub public_key: Option<String>,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user_id: Uuid,
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> impl IntoResponse {
    let password_hash = hash(&payload.password, DEFAULT_COST).unwrap();
    
    let result = sqlx::query(
        "INSERT INTO users (username, password_hash, public_key) VALUES ($1, $2, $3) RETURNING id"
    )
    .bind(&payload.username)
    .bind(&password_hash)
    .bind(&payload.public_key)
    .fetch_one(&state.db)
    .await;

    match result {
        Ok(record) => {
            let id: Uuid = record.get("id");
            (StatusCode::CREATED, Json(id)).into_response()
        }
        Err(_) => (StatusCode::CONFLICT, "User already exists").into_response(),
    }
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> impl IntoResponse {
    let user = sqlx::query(
        "SELECT id, password_hash FROM users WHERE username = $1"
    )
    .bind(&payload.username)
    .fetch_optional(&state.db)
    .await
    .unwrap();

    if let Some(record) = user {
        let user_id: Uuid = record.get("id");
        let user_password_hash: String = record.get("password_hash");
        
        if verify(&payload.password, &user_password_hash).unwrap() {
            let token = encode(
                &Header::default(),
                &Claims { sub: user_id, exp: 10000000000 }, // Placeholder exp
                &EncodingKey::from_secret("secret".as_ref()),
            ).unwrap();
            
            return (StatusCode::OK, Json(AuthResponse { token, user_id })).into_response();
        }
    }

    (StatusCode::UNAUTHORIZED, "Invalid credentials").into_response()
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    exp: usize,
}
