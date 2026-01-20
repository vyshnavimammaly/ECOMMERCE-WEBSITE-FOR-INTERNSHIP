// src/main.rs
use axum::{
    routing::{get, post},
    Router, Json,
    extract::State,
    http::{StatusCode,Method},
};
use serde::{Serialize, Deserialize};
use std::sync::{Arc, Mutex};
use rusqlite::Connection;
use bcrypt::{hash, verify, DEFAULT_COST};
use jsonwebtoken::{encode, Header, EncodingKey};


use chrono::{Utc, Duration};
use tokio::net::TcpListener;
use tower_http::cors::{CorsLayer, Any};
use serde_json::json;
use axum::extract::Query;
use std::collections::HashMap;
use tower_http::services::ServeDir;
use axum::extract::Multipart;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;
use axum::routing::put;




// ===== Models =====
#[derive(Serialize)]
struct Product {
    id: i32,
    name: String,
    price: i32,
    category: String,
    image: String,
}


#[derive(Deserialize)]
struct RegisterInput {
    username: String,
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct LoginInput {
    email: String,
    password: String,
}



#[derive(Serialize, Deserialize)]
struct Order {
    id: i32,
    email: String,
    items: String,
    total: i32,
    status: String,        
    created_at: String,
}

#[derive(Deserialize, Debug)]
struct OrderInput {
    email: String,
    items: String,
    total: i32,
}
#[derive(Serialize, Deserialize)]
struct Claims {
    email: String,
    is_admin: bool,
    exp: usize,
}




// ===== Handlers =====
#[axum::debug_handler]
async fn root() -> &'static str {
    "Rust backend is running 🚀"
}

use rusqlite::ToSql;

#[axum::debug_handler]
async fn products(
    State(conn): State<Arc<Mutex<Connection>>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Vec<Product>>, StatusCode> {

    let db = conn.lock().unwrap();

    let mut sql =
        "SELECT id, name, price, category, image FROM products WHERE 1=1".to_string();

    let mut sql_params: Vec<Box<dyn ToSql>> = Vec::new();

    // price__gte
    if let Some(val) = params.get("price__gte") {
        sql.push_str(" AND price >= ?");
        sql_params.push(Box::new(val.parse::<i32>().unwrap()));
    }

    // price__lte
    if let Some(val) = params.get("price__lte") {
        sql.push_str(" AND price <= ?");
        sql_params.push(Box::new(val.parse::<i32>().unwrap()));
    }

    // category
    if let Some(val) = params.get("category") {
        sql.push_str(" AND category = ?");
        sql_params.push(Box::new(val.clone()));
    }

    let mut stmt = db
        .prepare(&sql)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let products = stmt
        .query_map(
            rusqlite::params_from_iter(sql_params.iter().map(|p| &**p)),
            |row| {
                Ok(Product {
                    id: row.get::<_, i32>(0)?,
                    name: row.get::<_, String>(1)?,
                    price: row.get::<_, i32>(2)?,
                    category: row.get::<_, String>(3)?,
                    image: row.get::<_, String>(4)?,
                })
            },
        )
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(products))
}


#[axum::debug_handler]
async fn register(
    State(conn): State<Arc<Mutex<Connection>>>,
    Json(payload): Json<RegisterInput>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let hashed_password = hash(&payload.password, DEFAULT_COST)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let db = conn.lock().unwrap();
    db.execute(
        "INSERT INTO users (username, email, password) VALUES (?1, ?2, ?3)",
        (&payload.username, &payload.email, &hashed_password),
    )
    .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    Ok(Json(json!({
        "message": "User registered successfully"
    })))
}

#[axum::debug_handler]
async fn login(
    State(conn): State<Arc<Mutex<Connection>>>,
    Json(payload): Json<LoginInput>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let db = conn.lock().unwrap();

    let mut stmt = db
        .prepare("SELECT email, password, is_admin FROM users WHERE email = ?1")
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut rows = stmt
        .query([&payload.email])
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if let Ok(Some(row)) = rows.next() {
        let stored_hash: String = row.get(1).unwrap();

        if verify(&payload.password, &stored_hash).unwrap() {
            let is_admin: i32 = row.get(2).unwrap();

            let claims = Claims {
                email: payload.email.clone(),
                is_admin: is_admin != 0,
                exp: (Utc::now() + Duration::hours(2)).timestamp() as usize,
            };

            let token = encode(
                &Header::default(),
                &claims,
                &EncodingKey::from_secret(b"secretkey"),
            )
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

            return Ok(Json(json!({
                "token": token,
                "email": payload.email,
                "is_admin": claims.is_admin
            })));
        }
    }

    Err((StatusCode::UNAUTHORIZED, "Invalid email or password".into()))
}

async fn save_order(
    State(conn): State<Arc<Mutex<Connection>>>,
    Json(payload): Json<OrderInput>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {

    println!("Received order: {:?}", payload);

    if payload.email.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Email is empty".into()));
    }

    let db = conn.lock().unwrap();

    db.execute(
    "INSERT INTO orders (email, items, total, status, created_at)
     VALUES (?1, ?2, ?3, 'pending', datetime('now'))",
    (&payload.email, &payload.items, &payload.total),
).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;




    Ok(Json(json!({
        "message": "Order placed successfully"
    })))
}



use axum::extract::Path;

#[axum::debug_handler]
async fn get_orders(
    Path(email): Path<String>,
    State(conn): State<Arc<Mutex<Connection>>>,
) -> Result<Json<Vec<Order>>, StatusCode> {
    let db = conn.lock().unwrap();

    let mut stmt = db.prepare(
    "SELECT id, email, items, total, status, created_at
     FROM orders
     WHERE email = ?1
     ORDER BY created_at DESC",
).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

let orders = stmt.query_map([&email], |row| {
    Ok(Order {
        id: row.get(0)?,
        email: row.get(1)?,
        items: row.get(2)?,
        total: row.get(3)?,
        status: row.get(4)?,       // ✅ include status
        created_at: row.get(5)?,
    })
})
.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
.map(|o| o.unwrap())
.collect();



    Ok(Json(orders))
}

fn extract_token(headers: &axum::http::HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|s| s.to_string())
}

fn is_admin(token: &str) -> bool {
    let key = b"secretkey";
    match jsonwebtoken::decode::<Claims>(
        token,
        &jsonwebtoken::DecodingKey::from_secret(key),
        &jsonwebtoken::Validation::default(),
    ) {
        Ok(data) => data.claims.is_admin,
        Err(_) => false,
    }
}


#[axum::debug_handler]
async fn admin_orders(
    State(conn): State<Arc<Mutex<Connection>>>,
    headers: axum::http::HeaderMap,
) -> Result<Json<Vec<Order>>, StatusCode> {

    let token = extract_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    if !is_admin(&token) {
        return Err(StatusCode::FORBIDDEN);
    }

    let db = conn.lock().unwrap();
    let mut stmt = db.prepare(
    "SELECT id, email, items, total, status, created_at FROM orders ORDER BY created_at DESC"
).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
let orders = stmt.query_map([], |row| {
    Ok(Order {
        id: row.get(0)?,
        email: row.get(1)?,
        items: row.get(2)?,
        total: row.get(3)?,
        status: row.get(4)?,       // ✅ add this
        created_at: row.get(5)?,
    })
})
.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
.map(|o| o.unwrap())
.collect();


    Ok(Json(orders))
}



#[axum::debug_handler]
async fn admin_add_product(
    State(conn): State<Arc<Mutex<Connection>>>,
    headers: axum::http::HeaderMap,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>, StatusCode> {

    let token = extract_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    if !is_admin(&token) {
        return Err(StatusCode::FORBIDDEN);
    }

    // ✅ ensure folder exists
    std::fs::create_dir_all("uploads").ok();

    let mut name = String::new();
    let mut category = String::new();
    let mut price: i32 = 0;
    let mut image_path = String::new();

    while let Some(field) = multipart.next_field().await.map_err(|_| StatusCode::BAD_REQUEST)? {
    let field_name = field.name().unwrap_or("").to_string(); // clone as String

    if field_name == "image" {
        let filename = format!("{}.png", Uuid::new_v4());
        let path = format!("uploads/{}", filename);

        let data = field.bytes().await.map_err(|_| StatusCode::BAD_REQUEST)?;
        let mut file = File::create(&path).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        file.write_all(&data).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        image_path = format!("uploads/{}", filename);

    } else {
        let value = field.text().await.map_err(|_| StatusCode::BAD_REQUEST)?; // now safe
        match field_name.as_str() {
            "name" => name = value,
            "category" => category = value,
            "price" => price = value.parse().map_err(|_| StatusCode::BAD_REQUEST)?,
            _ => {}
        }
    }
}


    let db = conn.lock().unwrap();
    db.execute(
        "INSERT INTO products (name, price, category, image)
         VALUES (?1, ?2, ?3, ?4)",
        (&name, &price, &category, &image_path),
    ).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({ "message": "Product added successfully" })))
}


#[axum::debug_handler]
async fn admin_delete_product(
    Path(id): Path<i32>,
    State(conn): State<Arc<Mutex<Connection>>>,
    headers: axum::http::HeaderMap,
) -> Result<Json<serde_json::Value>, StatusCode> {

    let token = extract_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    if !is_admin(&token) {
        return Err(StatusCode::FORBIDDEN);
    }

    let db = conn.lock().unwrap();
    db.execute("DELETE FROM products WHERE id = ?", [id])
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(json!({ "message": "Product deleted" })))
}



#[derive(Deserialize)]
struct StatusUpdate {
    status: String,
}

async fn update_order_status(
    Path(id): Path<i64>,
    State(db): State<Arc<Mutex<Connection>>>,
    headers: axum::http::HeaderMap,
    Json(payload): Json<StatusUpdate>,
) -> Result<(), StatusCode> {

    let token = extract_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    if !is_admin(&token) {
        return Err(StatusCode::FORBIDDEN);
    }

    let conn = db.lock().unwrap();
    conn.execute(
        "UPDATE orders SET status = ? WHERE id = ?",
        (&payload.status, id),
    ).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(())
}
#[axum::debug_handler]
async fn admin_update_product(
    Path(id): Path<i32>,
    State(conn): State<Arc<Mutex<Connection>>>,
    headers: axum::http::HeaderMap,
    mut multipart: Multipart,
)-> Result<Json<serde_json::Value>, StatusCode> {

    // 🔐 Admin check
    let token = extract_token(&headers).ok_or(StatusCode::UNAUTHORIZED)?;
    if !is_admin(&token) {
        return Err(StatusCode::FORBIDDEN);
    }

    let mut name = None;
    let mut category = None;
    let mut price = None;
    let mut image_path = None;

    while let Some(field) = multipart.next_field().await.unwrap() {
        let field_name = field.name().unwrap().to_string();

        if field_name == "image" {
            let filename = format!("{}.png", Uuid::new_v4());
            let path = format!("uploads/{}", filename);

            let data = field.bytes().await.unwrap();
            let mut file = File::create(&path).await.unwrap();
            file.write_all(&data).await.unwrap();

            image_path = Some(path);
        } else {
            let value = field.text().await.unwrap();
            match field_name.as_str() {
                "name" => name = Some(value),
                "category" => category = Some(value),
                "price" => price = Some(value.parse::<i32>().unwrap()),
                _ => {}
            }
        }
    }

    let db = conn.lock().unwrap();

    if let Some(img) = image_path {
        db.execute(
            "UPDATE products SET name=?, price=?, category=?, image=? WHERE id=?",
            (
                name.unwrap(),
                price.unwrap(),
                category.unwrap(),
                img,
                id
            ),
        ).unwrap();
    } else {
        db.execute(
            "UPDATE products SET name=?, price=?, category=? WHERE id=?",
            (
                name.unwrap(),
                price.unwrap(),
                category.unwrap(),
                id
            ),
        ).unwrap();
    }

    Ok(Json(json!({ "message": "Product updated" })))
}





// ===== Main =====
// ===== Main =====
#[tokio::main]
async fn main() {
    let conn = Arc::new(Mutex::new(
        Connection::open("users.db").expect("DB open failed"),
    ));

    {
        let db = conn.lock().unwrap();

        // ✅ apply busy timeout ON THE SAME CONNECTION
        db.busy_timeout(std::time::Duration::from_secs(5)).unwrap();

        // USERS TABLE
        db.execute(
    "CREATE TABLE IF NOT EXISTS users (
        id INTEGER PRIMARY KEY,
        username TEXT NOT NULL,
        email TEXT NOT NULL UNIQUE,
        password TEXT NOT NULL,
        is_admin INTEGER DEFAULT 0
    )",
    [],
).unwrap();



// ----- CREATE DEFAULT ADMIN IF NOT EXISTS -----
let admin_email = "admin@gmail.com";

// check if admin exists
let exists: i32 = db
    .query_row(
        "SELECT COUNT(*) FROM users WHERE email = ?1",
        [admin_email],
        |row| row.get(0),
    )
    .unwrap();

if exists == 0 {
    let admin_password = hash("admin123", DEFAULT_COST).unwrap();

    db.execute(
        "INSERT INTO users (username, email, password, is_admin)
         VALUES (?1, ?2, ?3, 1)",
        ("Admin", admin_email, admin_password),
    )
    .unwrap();

    println!("✅ Default admin created: admin@gmail.com / admin123");
}



        // ORDERS TABLE
        db.execute(
    "CREATE TABLE IF NOT EXISTS orders (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        email TEXT NOT NULL,
        items TEXT NOT NULL,
        total INTEGER NOT NULL,
        status TEXT DEFAULT 'pending',
        created_at TEXT NOT NULL
    )",
    [],
).unwrap();
db.execute(
    "ALTER TABLE orders ADD COLUMN status TEXT DEFAULT 'pending';",
    [],
).ok(); 



        // PRODUCTS TABLE
        db.execute(
            "CREATE TABLE IF NOT EXISTS products (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                price INTEGER NOT NULL,
                category TEXT NOT NULL,
                image TEXT NOT NULL
            )",
            [],
        ).unwrap();

        // Insert sample products if empty
        let count: i32 = db
            .query_row("SELECT COUNT(*) FROM products", [], |row| row.get(0))
            .unwrap();

        if count == 0 {
            db.execute(
                "INSERT INTO products (name, price, category, image) VALUES
                ('Money Plant',150,'indoor','/images/money.jpg'),
                ('Snake Plant',200,'indoor','/images/snake.jpg'),
                ('Rose Plant',100,'flowering','/images/rose.jpg'),
                ('Palm Plant',250,'outdoor','/images/palm.jpg'),
                ('Plant Seeds', 50, 'seeds_pots', '/images/seed.jpg'),
                ('Clay Pot', 120, 'seeds_pots', '/images/pot.jpg');",
                [],
            ).unwrap();
        }
    }

    println!("SQLite database ready!");



    // ===== CORS Layer =====
   use axum::http::header::{CONTENT_TYPE, AUTHORIZATION};

let cors = CorsLayer::new()
    .allow_origin(Any)
    .allow_methods([
    Method::GET,
    Method::POST,
    Method::PUT,
    Method::DELETE,
    Method::OPTIONS
])


    .allow_headers([CONTENT_TYPE, AUTHORIZATION]);


    // ===== Router =====
    let app = Router::new()
    .route("/", get(root))
    .nest_service("/images", ServeDir::new("images"))
    .route("/products", get(products))
    .route("/register", post(register))
    .route("/login", post(login))
    .route("/orders", post(save_order))
    .route("/orders/:email", get(get_orders))
    .route("/admin/orders", get(admin_orders))
.route("/admin/products", post(admin_add_product))
.route("/admin/products/:id", axum::routing::delete(admin_delete_product))
.route("/admin/products/:id", put(admin_update_product))



.route("/admin/orders/:id/status", post(update_order_status))
.nest_service("/uploads", ServeDir::new("uploads"))



    .with_state(conn)
    .layer(cors);


    // ===== Start server =====
    let listener = TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to bind to port 3000");

    println!("Server running at http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .unwrap();
}
