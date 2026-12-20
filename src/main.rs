use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use askama::Template;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    pool: PgPool,
}

// МОДЕЛИ ДАННЫХ

#[derive(Serialize, sqlx::FromRow)]
struct Booking {
    booking_id: i32,
    booking_number: String,
    booking_date: NaiveDate,
    booking_time: chrono::NaiveTime,
    guest_count: i32,
    status: String,
    guest_id: i32,
    table_id: i32,
    waiter_id: i32,
}

#[derive(Serialize, sqlx::FromRow)]
struct Hall {
    hall_id: i32,
    name: String,
    capacity: i32,
    description: Option<String>,
}

// ШАБЛОНЫ

#[derive(Template)]
#[template(path = "welcome.html")]
struct WelcomeTemplate;

#[derive(Template)]
#[template(path = "admin_login.html")]
struct AdminLoginTemplate {
    error: String,
}

#[derive(Template)]
#[template(path = "admin_menu.html")]
struct AdminMenuTemplate;

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    bookings: Vec<Booking>,
    error: String,
}

#[derive(Template)]
#[template(path = "halls.html")]
struct HallsTemplate {
    halls: Vec<Hall>,
    error: String,
}

#[derive(Template)]
#[template(path = "hall_edit.html")]
struct HallEditTemplate {
    hall: Hall,
    error: String,
}

#[derive(Template)]
#[template(path = "booking_edit.html")]
struct BookingEditTemplate {
    booking: Booking,
    error: String,
}

// ФОРМЫ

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

#[derive(Deserialize)]
struct BookingEditForm {
    booking_number: String,
    booking_date: NaiveDate,
    booking_time: chrono::NaiveTime,
    guest_count: i32,
    guest_id: i32,
    table_id: i32,
    waiter_id: i32,
    status: String,
}

#[derive(Deserialize)]
struct HallForm {
    name: String,
    capacity: i32,
    description: Option<String>,
}

#[derive(Deserialize)]
struct LoginForm {
    password: String,
}

// MAIN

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
        // старт
        .route("/", get(welcome))
        // пользователь
        .route("/user", get(index))
        .route("/bookings", post(create_booking))
        .route("/bookings/{id}/edit", get(booking_edit_form).post(booking_update))
        .route("/bookings/{id}/delete", post(delete_booking))
        // админ
        .route("/admin/login", get(admin_login_form).post(admin_login))
        .route("/admin", get(admin_menu))
        .route("/admin/halls", get(halls_list).post(hall_create))
        .route("/admin/halls/{id}/edit", get(hall_edit_form).post(hall_update))
        .route("/admin/halls/{id}/delete", post(hall_delete))
        // статика
        .nest_service("/static", tower_http::services::ServeDir::new("static"))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

// СТАРТ И ЛОГИН

async fn welcome() -> Html<String> {
    Html(WelcomeTemplate.render().unwrap())
}

async fn admin_login_form() -> Html<String> {
    Html(AdminLoginTemplate { error: String::new() }.render().unwrap())
}

async fn admin_login(Form(form): Form<LoginForm>) -> Response {
    if form.password == "123" {
        Redirect::to("/admin").into_response()
    } else {
        let tpl = AdminLoginTemplate {
            error: "Неверный пароль".into(),
        };
        (StatusCode::UNAUTHORIZED, Html(tpl.render().unwrap())).into_response()
    }
}

async fn admin_menu() -> Html<String> {
    Html(AdminMenuTemplate.render().unwrap())
}

// ПОЛЬЗОВАТЕЛЬ: БРОНИ

async fn index(State(state): State<Arc<AppState>>) -> Html<String> {
    let bookings = sqlx::query_as::<_, Booking>(
        "SELECT booking_id, booking_number, booking_date, booking_time, guest_count, status,
                guest_id, table_id, waiter_id
         FROM restaurant.bookings ORDER BY booking_id",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    let template = IndexTemplate {
        bookings,
        error: String::new(),
    };
    Html(
        template
            .render()
            .unwrap_or_else(|e| format!("Ошибка шаблона: {}", e)),
    )
}

async fn create_booking(
    State(state): State<Arc<AppState>>,
    Form(form): Form<CreateBooking>,
) -> Response {
    let result = sqlx::query(
        "INSERT INTO restaurant.bookings
         (booking_number, booking_date, booking_time, guest_count, guest_id, table_id, waiter_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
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
        Ok(_) => Redirect::to("/user").into_response(),
        Err(e) => {
            let bookings = sqlx::query_as::<_, Booking>(
                "SELECT booking_id, booking_number, booking_date, booking_time, guest_count, status,
                        guest_id, table_id, waiter_id
                 FROM restaurant.bookings ORDER BY booking_id",
            )
            .fetch_all(&state.pool)
            .await
            .unwrap_or_default();

            let template = IndexTemplate {
                bookings,
                error: format!("Ошибка базы данных: {}", e),
            };
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Html(template.render().unwrap()),
            )
                .into_response()
        }
    }
}

async fn booking_edit_form(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Html<String> {
    let booking = sqlx::query_as::<_, Booking>(
        "SELECT booking_id, booking_number, booking_date, booking_time, guest_count, status,
                guest_id, table_id, waiter_id
         FROM restaurant.bookings WHERE booking_id = $1",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await
    .unwrap();

    Html(
        BookingEditTemplate {
            booking,
            error: String::new(),
        }
        .render()
        .unwrap(),
    )
}

async fn booking_update(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
    Form(form): Form<BookingEditForm>,
) -> Response {
    let result = sqlx::query(
        "UPDATE restaurant.bookings
         SET booking_number = $1,
             booking_date = $2,
             booking_time = $3,
             guest_count = $4,
             guest_id = $5,
             table_id = $6,
             waiter_id = $7,
             status = $8
         WHERE booking_id = $9",
    )
    .bind(&form.booking_number)
    .bind(form.booking_date)
    .bind(form.booking_time)
    .bind(form.guest_count)
    .bind(form.guest_id)
    .bind(form.table_id)
    .bind(form.waiter_id)
    .bind(&form.status)
    .bind(id)
    .execute(&state.pool)
    .await;

    match result {
        Ok(_) => Redirect::to("/user").into_response(),
        Err(e) => {
            let booking = sqlx::query_as::<_, Booking>(
                "SELECT booking_id, booking_number, booking_date, booking_time, guest_count, status,
                        guest_id, table_id, waiter_id
                 FROM restaurant.bookings WHERE booking_id = $1",
            )
            .bind(id)
            .fetch_one(&state.pool)
            .await
            .unwrap();

            let template = BookingEditTemplate {
                booking,
                error: format!("Ошибка базы данных: {}", e),
            };
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Html(template.render().unwrap()),
            )
                .into_response()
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
        Ok(_) => Redirect::to("/user").into_response(),
        Err(e) => {
            let bookings = sqlx::query_as::<_, Booking>(
                "SELECT booking_id, booking_number, booking_date, booking_time, guest_count, status,
                        guest_id, table_id, waiter_id
                 FROM restaurant.bookings ORDER BY booking_id",
            )
            .fetch_all(&state.pool)
            .await
            .unwrap_or_default();

            let template = IndexTemplate {
                bookings,
                error: format!("Ошибка удаления: {}", e),
            };
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Html(template.render().unwrap()),
            )
                .into_response()
        }
    }
}

// АДМИН: ЗАЛЫ

async fn halls_list(State(state): State<Arc<AppState>>) -> Html<String> {
    let halls = sqlx::query_as::<_, Hall>(
        "SELECT hall_id, name, capacity, description
         FROM restaurant.halls ORDER BY hall_id",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap_or_default();

    Html(
        HallsTemplate {
            halls,
            error: String::new(),
        }
        .render()
        .unwrap(),
    )
}

async fn hall_create(
    State(state): State<Arc<AppState>>,
    Form(form): Form<HallForm>,
) -> Response {
    let result = sqlx::query(
        "INSERT INTO restaurant.halls (name, capacity, description)
         VALUES ($1, $2, $3)",
    )
    .bind(&form.name)
    .bind(form.capacity)
    .bind(&form.description)
    .execute(&state.pool)
    .await;

    match result {
        Ok(_) => Redirect::to("/admin/halls").into_response(),
        Err(e) => {
            let halls = sqlx::query_as::<_, Hall>(
                "SELECT hall_id, name, capacity, description
                 FROM restaurant.halls ORDER BY hall_id",
            )
            .fetch_all(&state.pool)
            .await
            .unwrap_or_default();

            let template = HallsTemplate {
                halls,
                error: format!("Ошибка базы данных: {}", e),
            };
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Html(template.render().unwrap()),
            )
                .into_response()
        }
    }
}

async fn hall_edit_form(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Html<String> {
    let hall = sqlx::query_as::<_, Hall>(
        "SELECT hall_id, name, capacity, description
         FROM restaurant.halls WHERE hall_id = $1",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await
    .unwrap();

    Html(
        HallEditTemplate {
            hall,
            error: String::new(),
        }
        .render()
        .unwrap(),
    )
}

async fn hall_update(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
    Form(form): Form<HallForm>,
) -> Response {
    let result = sqlx::query(
        "UPDATE restaurant.halls
         SET name = $1, capacity = $2, description = $3
         WHERE hall_id = $4",
    )
    .bind(&form.name)
    .bind(form.capacity)
    .bind(&form.description)
    .bind(id)
    .execute(&state.pool)
    .await;

    match result {
        Ok(_) => Redirect::to("/admin/halls").into_response(),
        Err(e) => {
            let hall = sqlx::query_as::<_, Hall>(
                "SELECT hall_id, name, capacity, description
                 FROM restaurant.halls WHERE hall_id = $1",
            )
            .bind(id)
            .fetch_one(&state.pool)
            .await
            .unwrap();

            let template = HallEditTemplate {
                hall,
                error: format!("Ошибка базы данных: {}", e),
            };
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Html(template.render().unwrap()),
            )
                .into_response()
        }
    }
}

async fn hall_delete(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
) -> Response {
    let result = sqlx::query("DELETE FROM restaurant.halls WHERE hall_id = $1")
        .bind(id)
        .execute(&state.pool)
        .await;

    match result {
        Ok(_) => Redirect::to("/admin/halls").into_response(),
        Err(e) => {
            let halls = sqlx::query_as::<_, Hall>(
                "SELECT hall_id, name, capacity, description
                 FROM restaurant.halls ORDER BY hall_id",
            )
            .fetch_all(&state.pool)
            .await
            .unwrap_or_default();

            let template = HallsTemplate {
                halls,
                error: format!("Ошибка удаления: {}", e),
            };
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                Html(template.render().unwrap()),
            )
                .into_response()
        }
    }
}