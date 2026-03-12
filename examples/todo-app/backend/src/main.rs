mod db;
mod models;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, put},
    Json, Router,
};
use sqlx::{query, query_as, SqlitePool};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use models::{ApiResponse, CreateTodo, Todo, UpdateTodo};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:./data.db?mode=rwc".to_string());
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string());

    let pool = db::create_pool(&database_url).await.expect("Failed to create pool");
    db::run_migrations(&pool).await.expect("Failed to run migrations");

    let cors = tower_http::cors::CorsLayer::new()
        .allow_origin(tower_http::cors::Any)
        .allow_methods(tower_http::cors::Any)
        .allow_headers(tower_http::cors::Any);

    let app = Router::new()
        .nest("/api/todos", router(pool).layer(cors))
        .fallback_service(
            tower_http::services::ServeDir::new("dist")
                .not_found_service(tower_http::services::ServeFile::new("dist/index.html")),
        );

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .unwrap();

    tracing::info!("Todo app listening on http://0.0.0.0:{}", port);
    axum::serve(listener, app).await.unwrap();
}

fn router(db: SqlitePool) -> Router {
    Router::new()
        .route("/", get(list_todos).post(create_todo))
        .route("/{id}", put(update_todo).delete(delete_todo))
        .with_state(db)
}

async fn list_todos(
    State(db): State<SqlitePool>,
) -> Result<Json<ApiResponse<Vec<Todo>>>, (StatusCode, Json<ApiResponse<()>>)> {
    let todos = query_as::<_, Todo>("SELECT * FROM todos ORDER BY created_at DESC")
        .fetch_all(&db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(e.to_string()))))?;

    Ok(Json(ApiResponse::success(todos)))
}

async fn create_todo(
    State(db): State<SqlitePool>,
    Json(req): Json<CreateTodo>,
) -> Result<Json<ApiResponse<Todo>>, (StatusCode, Json<ApiResponse<()>>)> {
    let todo = query_as::<_, Todo>("INSERT INTO todos (title, completed) VALUES (?, 0) RETURNING *")
        .bind(&req.title)
        .fetch_one(&db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(e.to_string()))))?;

    Ok(Json(ApiResponse::success(todo)))
}

async fn update_todo(
    State(db): State<SqlitePool>,
    Path(id): Path<i64>,
    Json(req): Json<UpdateTodo>,
) -> Result<Json<ApiResponse<Todo>>, (StatusCode, Json<ApiResponse<()>>)> {
    let todo = match (req.title, req.completed) {
        (Some(title), Some(completed)) => {
            query_as::<_, Todo>("UPDATE todos SET title = ?, completed = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *")
                .bind(&title)
                .bind(completed)
                .bind(id)
                .fetch_optional(&db)
                .await
        }
        (Some(title), None) => {
            query_as::<_, Todo>("UPDATE todos SET title = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *")
                .bind(&title)
                .bind(id)
                .fetch_optional(&db)
                .await
        }
        (None, Some(completed)) => {
            query_as::<_, Todo>("UPDATE todos SET completed = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? RETURNING *")
                .bind(completed)
                .bind(id)
                .fetch_optional(&db)
                .await
        }
        (None, None) => return Err((StatusCode::BAD_REQUEST, Json(ApiResponse::error("No fields to update")))),
    }
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(e.to_string()))))?;

    match todo {
        Some(todo) => Ok(Json(ApiResponse::success(todo))),
        None => Err((StatusCode::NOT_FOUND, Json(ApiResponse::error("Todo not found")))),
    }
}

async fn delete_todo(
    State(db): State<SqlitePool>,
    Path(id): Path<i64>,
) -> Result<Json<ApiResponse<()>>, (StatusCode, Json<ApiResponse<()>>)> {
    let result = query("DELETE FROM todos WHERE id = ?")
        .bind(id)
        .execute(&db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(e.to_string()))))?;

    if result.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, Json(ApiResponse::error("Todo not found"))));
    }

    Ok(Json(ApiResponse::success(())))
}
