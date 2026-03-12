use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post, put},
    Json, Router,
};
use sqlx::SqlitePool;

use crate::models::{ApiResponse, CreateItem, Item};

pub fn router(db: SqlitePool) -> Router {
    Router::new()
        .route("/", get(list_items))
        .route("/", post(create_item))
        .route("/{id}", get(get_item))
        .route("/{id}", put(update_item))
        .route("/{id}", delete(delete_item))
        .with_state(db)
}

async fn list_items(
    State(db): State<SqlitePool>,
) -> Result<Json<ApiResponse<Vec<Item>>>, (StatusCode, Json<ApiResponse<()>>)> {
    let items = sqlx::query_as::<_, Item>("SELECT * FROM items ORDER BY created_at DESC")
        .fetch_all(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Database error: {}", e))),
            )
        })?;

    Ok(Json(ApiResponse::success(items)))
}

async fn create_item(
    State(db): State<SqlitePool>,
    Json(req): Json<CreateItem>,
) -> Result<Json<ApiResponse<Item>>, (StatusCode, Json<ApiResponse<()>>)> {
    let item = sqlx::query_as::<_, Item>(
        "INSERT INTO items (name) VALUES (?) RETURNING *",
    )
    .bind(&req.name)
    .fetch_one(&db)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        )
    })?;

    Ok(Json(ApiResponse::success(item)))
}

async fn get_item(
    State(db): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<Item>>, (StatusCode, Json<ApiResponse<()>>)> {
    let item = sqlx::query_as::<_, Item>("SELECT * FROM items WHERE id = ?")
        .bind(id)
        .fetch_optional(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Database error: {}", e))),
            )
        })?;

    match item {
        Some(item) => Ok(Json(ApiResponse::success(item))),
        None => Err((
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("Item not found")),
        )),
    }
}

async fn update_item(
    State(db): State<SqlitePool>,
    Path(id): Path<i64>,
    Json(req): Json<CreateItem>,
) -> Result<Json<ApiResponse<Item>>, (StatusCode, Json<ApiResponse<()>>)> {
    let item = sqlx::query_as::<_, Item>(
        "UPDATE items SET name = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *",
    )
    .bind(&req.name)
    .bind(id)
    .fetch_optional(&db)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::error(format!("Database error: {}", e))),
        )
    })?;

    match item {
        Some(item) => Ok(Json(ApiResponse::success(item))),
        None => Err((
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("Item not found")),
        )),
    }
}

async fn delete_item(
    State(db): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<()>>, (StatusCode, Json<ApiResponse<()>>)> {
    let result = sqlx::query("DELETE FROM items WHERE id = ?")
        .bind(id)
        .execute(&db)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiResponse::error(format!("Database error: {}", e))),
            )
        })?;

    if result.rows_affected() == 0 {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ApiResponse::error("Item not found")),
        ));
    }

    Ok(Json(ApiResponse::success(())))
}
