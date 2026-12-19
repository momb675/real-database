use axum::{routing::get, Router, Json};
use sqlx::postgres::PgPoolOptions;
use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
struct Booking {
    booking_id: i32,
    booking_number: String,
    booking_date: chrono::NaiveDate,
    status: String,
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

    let app = Router::new()
        .route("/bookings", get(list_bookings))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn list_bookings(
    axum::extract::State(pool): axum::extract::State<sqlx::PgPool>,
) -> Json<Vec<Booking>> {
    let bookings = sqlx::query_as::<_, Booking>(
        "SELECT booking_id, booking_number, booking_date, status FROM restaurant.bookings ORDER BY booking_id"
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    
    Json(bookings)
}