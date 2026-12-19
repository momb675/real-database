use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use askama::Template;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};   // <-- добавили Serialize
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    pool: PgPool,
}

#[derive(Serialize, sqlx::FromRow)]
struct Booking {
    booking_id: i32,
    booking_number: String,
    booking_date: NaiveDate,
    booking_time: chrono::NaiveTime,
    guest_count: i32,
    status: String,
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    bookings: Vec<Booking>,
    error: String,  
}

#[derive(Deserialize)]
struct CreateBooking {
    booking_number: String,
    booking_date: NaiveDate,
    booking_time: chrono::NaiveTime,
    guest_count: i32,
    guest_id: i32,
    table_id: i32,
    waiter_id: i32,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    let state = Arc::new(AppState { pool });

    let app = Router::new()
        .route("/", get(index))
        .route("/bookings", post(create_booking))
        .route("/bookings/:id/delete", post(delete_booking))
        .nest_service("/static", tower_http::services::ServeDir::new("static"))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn index(State(state): State<Arc<AppState>>) -> Html<String> {
    let bookings = sqlx::query_as::<_, Booking>(
        "SELECT booking_id, booking_number, booking_date, booking_time, guest_count, status 
         FROM restaurant.bookings ORDER BY booking_id"
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let template = IndexTemplate { bookings, error: String::new() }; // <-- String
    Html(template.render().unwrap_or_else(|e| format!("Ошибка шаблона: {}", e)))
}

async fn create_booking(
    State(state): State<Arc<AppState>>,
    Form(form): Form<CreateBooking>,
) -> Response {
    let result = sqlx::query(
        "INSERT INTO restaurant.bookings 
         (booking_number, booking_date, booking_time, guest_count, guest_id, table_id, waiter_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)"
    )
    .bind(&form.booking_number)
    .bind(form.booking_date)
    .bind(form.booking_time)
    .bind(form.guest_count)
    .bind(form.guest_id)
    .bind(form.table_id)
    .bind(form.waiter_id)
    .execute(&state.pool)
    .await;

    match result {
        Ok(_) => Redirect::to("/").into_response(),
        Err(e) => {
            let bookings = sqlx::query_as::<_, Booking>(
                "SELECT booking_id, booking_number, booking_date, booking_time, guest_count, status 
                 FROM restaurant.bookings ORDER BY booking_id"
            )
            .fetch_all(&state.pool)
            .await
            .unwrap_or_default();

            let template = IndexTemplate {
                bookings,
                error: format!("Ошибка базы данных: {}", e), // <-- String
            };
            (StatusCode::UNPROCESSABLE_ENTITY, Html(template.render().unwrap())).into_response()
        }
    }
}

async fn delete_booking(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Response {
    let result = sqlx::query("DELETE FROM restaurant.bookings WHERE booking_id = $1")
        .bind(id)
        .execute(&state.pool)
        .await;

    match result {
        Ok(_) => Redirect::to("/").into_response(),
        Err(e) => {
            let bookings = sqlx::query_as::<_, Booking>(
                "SELECT booking_id, booking_number, booking_date, booking_time, guest_count, status 
                 FROM restaurant.bookings ORDER BY booking_id"
            )
            .fetch_all(&state.pool)
            .await
            .unwrap_or_default();

            let template = IndexTemplate {
                bookings,
                error: format!("Ошибка удаления: {}", e), // <-- String
            };
            (StatusCode::UNPROCESSABLE_ENTITY, Html(template.render().unwrap())).into_response()
        }
    }
}