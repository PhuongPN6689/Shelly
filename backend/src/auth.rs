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
    
    let result = sqlx::query!(
        "INSERT INTO users (username, password_hash, public_key) VALUES ($1, $2, $3) RETURNING id",
        payload.username,
        password_hash,
        payload.public_key
    )
    .fetch_one(&state.db)
    .await;

    match result {
        Ok(record) => (StatusCode::CREATED, Json(record.id)).into_response(),
        Err(_) => (StatusCode::CONFLICT, "User already exists").into_response(),
    }
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> impl IntoResponse {
    let user = sqlx::query!(
        "SELECT id, password_hash FROM users WHERE username = $1",
        payload.username
    )
    .fetch_optional(&state.db)
    .await
    .unwrap();

    if let Some(user) = user {
        if verify(&payload.password, &user.password_hash).unwrap() {
            let token = encode(
                &Header::default(),
                &Claims { sub: user.id, exp: 10000000000 }, // Placeholder exp
                &EncodingKey::from_secret("secret".as_ref()),
            ).unwrap();
            
            return (StatusCode::OK, Json(AuthResponse { token, user_id: user.id })).into_response();
        }
    }

    (StatusCode::UNAUTHORIZED, "Invalid credentials").into_response()
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    exp: usize,
}
