//! Rewards system API endpoints
//!
//! Provides endpoints for the rewards system:
//! - List all rewards statistics
//! - Get rewards for a specific user
//! - Get user progress
//! - Get top users

use axum::{
    extract::{Path, State},
    handler::Handler,
    http::StatusCode,
    middleware,
    routing::get,
    Json, Router,
};
use serde::Deserialize;

use crate::core::error::{AppError, ErrorContext};
use crate::core::state::ApiContext;
use crate::network::api::common::HttpAppError;
use crate::network::auth::{auth_middleware, RequireWriteAll};
use crate::rewards::{Reward, RewardLevel, RewardType, UserProgress};
use crate::services::rewards_service::{RewardsService, TOP_USERS_DEFAULT_LIMIT};
use std::collections::HashMap;

/// Create rewards system routes
pub fn create_rewards_routes() -> Router<ApiContext> {
    Router::new()
        .route(
            "/rewards",
            get(rewards_handler)
                .post(create_reward_handler.layer(middleware::from_fn(auth_middleware))),
        )
        .route("/rewards/{user_id}", get(user_rewards_handler))
        .route("/rewards/progress/{user_id}", get(user_progress_handler))
        .route("/rewards/statistics", get(rewards_statistics_handler))
        .route("/rewards/top", get(top_users_handler))
}

/// UIX-8.4 request body for `POST /rewards` (maps 1:1 to the engine call).
#[derive(Deserialize)]
struct CreateRewardRequest {
    user_id: String,
    reward_type: RewardType,
    level: RewardLevel,
    base_amount: f64,
    description: String,
    #[serde(default)]
    metadata: HashMap<String, String>,
}

async fn create_reward_handler(
    _auth: RequireWriteAll,
    State(ctx): State<ApiContext>,
    Json(body): Json<CreateRewardRequest>,
) -> Result<(StatusCode, Json<Reward>), HttpAppError> {
    if body.user_id.trim().is_empty() {
        return Err(HttpAppError::new(AppError::ValidationError(
            "user_id is required".into(),
        )));
    }
    if !body.base_amount.is_finite() || body.base_amount < 0.0 {
        return Err(HttpAppError::new(AppError::ValidationError(
            "base_amount must be a finite non-negative number".into(),
        )));
    }
    let reward = RewardsService::create_reward(
        &ctx,
        body.user_id.trim().to_string(),
        body.reward_type,
        body.level,
        body.base_amount,
        body.description,
        body.metadata,
    )
    .await;
    Ok((StatusCode::CREATED, Json(reward)))
}

async fn rewards_handler(
    State(ctx): State<ApiContext>,
) -> Result<Json<HashMap<String, f64>>, HttpAppError> {
    Ok(Json(RewardsService::reward_statistics(&ctx).await))
}

async fn user_rewards_handler(
    State(ctx): State<ApiContext>,
    Path(user_id): Path<String>,
) -> Result<Json<Vec<Reward>>, HttpAppError> {
    Ok(Json(RewardsService::user_rewards(&ctx, &user_id).await))
}

async fn user_progress_handler(
    State(ctx): State<ApiContext>,
    Path(user_id): Path<String>,
) -> Result<Json<UserProgress>, HttpAppError> {
    match RewardsService::user_progress(&ctx, &user_id).await {
        Some(progress) => Ok(Json(progress)),
        None => Err(
            HttpAppError::new(AppError::ApiNotFound("User not found".to_string())).with_context(
                ErrorContext::new("user_progress").with_resource("user_id", &user_id),
            ),
        ),
    }
}

async fn rewards_statistics_handler(
    State(ctx): State<ApiContext>,
) -> Result<Json<HashMap<String, f64>>, HttpAppError> {
    Ok(Json(RewardsService::reward_statistics(&ctx).await))
}

async fn top_users_handler(
    State(ctx): State<ApiContext>,
) -> Result<Json<Vec<(String, f64)>>, HttpAppError> {
    Ok(Json(
        RewardsService::top_users(&ctx, TOP_USERS_DEFAULT_LIMIT).await,
    ))
}
